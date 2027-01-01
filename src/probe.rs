//! Real network probes: TCP connect, TLS handshake (with SNI) and an HTTPS request/response
//! validation. This is what separates an actually-usable ("clean" / "white") IP from one that
//! merely answers pings or has an open port.

use std::net::{IpAddr, SocketAddr};
use std::sync::Arc;
use std::time::Duration;

use serde::Serialize;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpStream;
use tokio::time::{timeout, Instant};

use rustls::pki_types::ServerName;
use rustls::{ClientConfig, RootCertStore};
use tokio_rustls::TlsConnector;

/// Maximum number of response bytes we are willing to read per probe.
const MAX_RESPONSE_BYTES: usize = 64 * 1024;

#[derive(Clone, Copy, Debug, PartialEq, Eq, clap::ValueEnum)]
pub enum Mode {
    /// Only check whether the TCP port accepts a connection.
    Tcp,
    /// TCP connect + TLS handshake with the configured SNI.
    Tls,
    /// TCP + TLS + HTTP(S) request with response validation.
    Http,
}

impl Mode {
    pub fn as_str(self) -> &'static str {
        match self {
            Mode::Tcp => "tcp",
            Mode::Tls => "tls",
            Mode::Http => "http",
        }
    }
}

/// Everything a probe needs; shared via `Arc` between concurrent probes.
pub struct ProbeConfig {
    pub mode: Mode,
    pub host: String,
    pub path: String,
    pub expect: Option<String>,
    pub timeout: Duration,
    /// Send a WebSocket upgrade handshake and accept HTTP 101 as success.
    pub websocket: bool,
    server_name: ServerName<'static>,
    connector: TlsConnector,
}

impl ProbeConfig {
    pub fn new(
        mode: Mode,
        sni: &str,
        host: String,
        path: String,
        expect: Option<String>,
        timeout: Duration,
    ) -> anyhow::Result<Self> {
        let server_name = ServerName::try_from(sni)
            .map_err(|_| {
                anyhow::anyhow!(
                    "invalid SNI / domain name '{}' (must be a DNS hostname such as www.example.com, not an IP)",
                    sni
                )
            })?
            .to_owned();

        let mut roots = RootCertStore::empty();
        roots.extend(webpki_roots::TLS_SERVER_ROOTS.iter().cloned());
        // `ring`'s default provider is flagged deprecated upstream only because it lacks
        // post-quantum key exchange; it is still the right (and smallest) choice here.
        #[allow(deprecated)]
        let provider = Arc::new(rustls::crypto::ring::default_provider());
        let client = ClientConfig::builder_with_provider(provider)
            .with_safe_default_protocol_versions()
            .map_err(|e| anyhow::anyhow!("cannot build TLS configuration: {}", e))?
            .with_root_certificates(roots)
            .with_no_client_auth();
        let connector = TlsConnector::from(Arc::new(client));

        Ok(Self {
            mode,
            host,
            path,
            expect,
            timeout,
            websocket: false,
            server_name,
            connector,
        })
    }

    /// Enable the WebSocket upgrade handshake (for `ws` / `httpupgrade` proxy configs).
    pub fn with_websocket(mut self, websocket: bool) -> Self {
        self.websocket = websocket;
        self
    }

    /// Whether an HTTP status counts as success for this probe.
    pub fn accepts_status(&self, status: u16) -> bool {
        is_ok_status(status) || (self.websocket && status == 101)
    }
}

/// Result of probing one `ip:port`.
#[derive(Debug, Clone, Serialize)]
pub struct Record {
    pub ip: String,
    pub port: u16,
    pub ok: bool,
    /// End-to-end time from before the TCP connect until the probe finished (successful probes).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub latency_ms: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tcp_ms: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tls_ms: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub http_ms: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<u16>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub server: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub colo: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,
}

impl Record {
    fn new(ip: IpAddr, port: u16) -> Self {
        Self {
            ip: ip.to_string(),
            port,
            ok: false,
            latency_ms: None,
            tcp_ms: None,
            tls_ms: None,
            http_ms: None,
            status: None,
            server: None,
            colo: None,
            error: None,
        }
    }

    /// `ip:port` (IPv6 addresses are wrapped in brackets).
    pub fn addr(&self) -> String {
        host_port(&self.ip, self.port)
    }

    /// Coarse failure category used for the summary counters.
    pub fn fail_stage(&self) -> &'static str {
        match self.error.as_deref() {
            Some(e) if e.starts_with("tcp:") => "tcp",
            Some(e) if e.starts_with("tls:") => "tls",
            Some(e) if e.starts_with("http:") => "http",
            Some(e) if e.starts_with("status:") => "status",
            Some(e) if e.starts_with("expect:") => "expect",
            _ => "other",
        }
    }
}

pub fn host_port(ip: &str, port: u16) -> String {
    if ip.contains(':') {
        format!("[{}]:{}", ip, port)
    } else {
        format!("{}:{}", ip, port)
    }
}

/// Probe one target. Never returns an error: failures are recorded in [`Record::error`].
pub async fn probe(ip: IpAddr, port: u16, cfg: Arc<ProbeConfig>) -> Record {
    let start = Instant::now();
    let mut rec = Record::new(ip, port);
    let addr = SocketAddr::new(ip, port);

    // --- Stage 1: TCP connect -------------------------------------------------------------
    let t0 = Instant::now();
    let tcp = match timeout(cfg.timeout, TcpStream::connect(addr)).await {
        Err(_) => {
            rec.error = Some("tcp: connect timeout".to_string());
            return finish(rec, start);
        }
        Ok(Err(e)) => {
            rec.error = Some(format!("tcp: {}", short_err(&e)));
            return finish(rec, start);
        }
        Ok(Ok(stream)) => stream,
    };
    rec.tcp_ms = Some(round2(t0.elapsed()));
    if cfg.mode == Mode::Tcp {
        rec.ok = true;
        return finish(rec, start);
    }
    let _ = tcp.set_nodelay(true);

    // --- Stage 2: TLS handshake (SNI = cfg.server_name, certificate + hostname verified) --
    let t0 = Instant::now();
    let mut stream = match timeout(
        cfg.timeout,
        cfg.connector.connect(cfg.server_name.clone(), tcp),
    )
    .await
    {
        Err(_) => {
            rec.error = Some("tls: handshake timeout".to_string());
            return finish(rec, start);
        }
        Ok(Err(e)) => {
            rec.error = Some(format!("tls: {}", short_err(&e)));
            return finish(rec, start);
        }
        Ok(Ok(stream)) => stream,
    };
    rec.tls_ms = Some(round2(t0.elapsed()));
    if cfg.mode == Mode::Tls {
        rec.ok = true;
        return finish(rec, start);
    }

    // --- Stage 3: HTTP request / response -------------------------------------------------
    let t0 = Instant::now();
    let request = if cfg.websocket {
        format!(
            "GET {} HTTP/1.1\r\nHost: {}\r\nUser-Agent: Mozilla/5.0 (Windows NT 10.0; Win64; x64) ip-scanner/1.0\r\nAccept: */*\r\nAccept-Encoding: identity\r\nConnection: Upgrade\r\nUpgrade: websocket\r\nSec-WebSocket-Version: 13\r\nSec-WebSocket-Key: dGhlIHNhbXBsZSBub25jZQ==\r\n\r\n",
            cfg.path, cfg.host
        )
    } else {
        format!(
            "GET {} HTTP/1.1\r\nHost: {}\r\nUser-Agent: Mozilla/5.0 (Windows NT 10.0; Win64; x64) ip-scanner/1.0\r\nAccept: */*\r\nAccept-Encoding: identity\r\nConnection: close\r\n\r\n",
            cfg.path, cfg.host
        )
    };
    match timeout(cfg.timeout, stream.write_all(request.as_bytes())).await {
        Err(_) => {
            rec.error = Some("http: write timeout".to_string());
            return finish(rec, start);
        }
        Ok(Err(e)) => {
            rec.error = Some(format!("http: write failed: {}", short_err(&e)));
            return finish(rec, start);
        }
        Ok(Ok(())) => {}
    }

    let mut resp: Vec<u8> = Vec::with_capacity(4096);
    let mut chunk = [0u8; 4096];
    let mut io_note: Option<String> = None;
    loop {
        match timeout(cfg.timeout, stream.read(&mut chunk)).await {
            Err(_) => {
                io_note = Some("read timeout".to_string());
                break;
            }
            Ok(Err(e)) => {
                io_note = Some(format!("read failed: {}", short_err(&e)));
                break;
            }
            Ok(Ok(0)) => break, // server closed the connection: response is complete
            Ok(Ok(n)) => {
                resp.extend_from_slice(&chunk[..n]);
                if resp.len() >= MAX_RESPONSE_BYTES {
                    io_note = Some("response too large".to_string());
                    break;
                }
                if let Some(head) = parse_head(&resp) {
                    let body = &resp[head.body_start..];
                    let status_ok = head
                        .status
                        .map(|status| cfg.accepts_status(status))
                        .unwrap_or(false);
                    if !status_ok {
                        break; // e.g. 403 / 451 block page — no need to read the body
                    }
                    match &cfg.expect {
                        None => break, // any 2xx/3xx response passes
                        Some(text) if find_subslice(body, text.as_bytes()).is_some() => break,
                        Some(_) => {} // keep reading until the expected text appears
                    }
                }
            }
        }
    }
    rec.http_ms = Some(round2(t0.elapsed()));

    let Some(head) = parse_head(&resp) else {
        rec.error = Some(match io_note {
            Some(note) => format!("http: invalid or empty response ({})", note),
            None => "http: invalid or empty response".to_string(),
        });
        return finish(rec, start);
    };
    rec.status = head.status;
    rec.server = head.server;
    let body = &resp[head.body_start..];
    rec.colo = extract_colo(body);

    let Some(status) = head.status else {
        rec.error = Some("http: could not parse the HTTP status line".to_string());
        return finish(rec, start);
    };
    if !cfg.accepts_status(status) {
        rec.error = Some(format!("status: HTTP {}", status));
        return finish(rec, start);
    }
    if let Some(expected) = &cfg.expect {
        if find_subslice(body, expected.as_bytes()).is_none() {
            rec.error = Some(match io_note {
                Some(note) => format!("expect: '{}' not found in response ({})", expected, note),
                None => format!(
                    "expect: '{}' not found in response (HTTP {})",
                    expected, status
                ),
            });
            return finish(rec, start);
        }
    }

    rec.ok = true;
    finish(rec, start)
}

fn finish(mut rec: Record, start: Instant) -> Record {
    if rec.ok {
        rec.latency_ms = Some(round2(start.elapsed()));
    }
    rec
}

fn round2(duration: Duration) -> f64 {
    let ms = duration.as_secs_f64() * 1000.0;
    (ms * 100.0).round() / 100.0
}

fn short_err<E: std::fmt::Display + ?Sized>(err: &E) -> String {
    err.to_string().replace('\n', " ").replace('\r', " ")
}

fn is_ok_status(status: u16) -> bool {
    (200..400).contains(&status)
}

/// Parsed HTTP response head. `body_start` points at the first body byte in the raw buffer.
struct Head {
    status: Option<u16>,
    server: Option<String>,
    body_start: usize,
}

fn parse_head(buf: &[u8]) -> Option<Head> {
    let sep = find_subslice(buf, b"\r\n\r\n")?;
    let text = String::from_utf8_lossy(&buf[..sep]);
    let mut lines = text.split("\r\n");
    let status_line = lines.next().unwrap_or_default();
    let mut parts = status_line.split_whitespace();
    let version = parts.next().unwrap_or_default();
    let status = if version.starts_with("HTTP/") {
        parts.next().and_then(|code| code.parse::<u16>().ok())
    } else {
        None
    };

    let mut server = None;
    for line in lines {
        if let Some((name, value)) = line.split_once(':') {
            if name.trim().eq_ignore_ascii_case("server") {
                let value = value.trim();
                if !value.is_empty() {
                    server = Some(value.chars().take(80).collect());
                }
            }
        }
    }

    Some(Head {
        status,
        server,
        body_start: sep + 4,
    })
}

/// Extract `colo=XXX` from a Cloudflare `/cdn-cgi/trace` body (if present).
fn extract_colo(body: &[u8]) -> Option<String> {
    let text = String::from_utf8_lossy(body);
    for line in text.lines() {
        if let Some(value) = line.trim().strip_prefix("colo=") {
            let value = value.trim();
            if !value.is_empty()
                && value.len() <= 16
                && value.bytes().all(|b| b.is_ascii_alphanumeric())
            {
                return Some(value.to_string());
            }
        }
    }
    None
}

fn find_subslice(haystack: &[u8], needle: &[u8]) -> Option<usize> {
    if needle.is_empty() {
        return Some(0);
    }
    if needle.len() > haystack.len() {
        return None;
    }
    haystack.windows(needle.len()).position(|w| w == needle)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_http_response_head() {
        let raw = b"HTTP/1.1 200 OK\r\nServer: cloudflare\r\nContent-Type: text/plain\r\n\r\nfl=1\ncolo=FRA\n";
        let head = parse_head(raw).expect("head should parse");
        assert_eq!(head.status, Some(200));
        assert_eq!(head.server.as_deref(), Some("cloudflare"));
        assert_eq!(&raw[head.body_start..], b"fl=1\ncolo=FRA\n");
        assert_eq!(extract_colo(&raw[head.body_start..]).as_deref(), Some("FRA"));
    }

    #[test]
    fn parses_minimal_and_odd_heads() {
        let head = parse_head(b"HTTP/1.0 204 No Content\r\n\r\n").unwrap();
        assert_eq!(head.status, Some(204));
        assert!(head.server.is_none());

        // header terminator not received yet
        assert!(parse_head(b"HTTP/1.1 200 OK\r\nServer: x\r\n").is_none());

        // not an HTTP response
        let head = parse_head(b"SSH-2.0-OpenSSH_9.0\r\n\r\n").unwrap();
        assert!(head.status.is_none());

        let head = parse_head(b"HTTP/1.1 403 Forbidden\r\nserver:  test-gateway \r\n\r\nblocked").unwrap();
        assert_eq!(head.status, Some(403));
        assert_eq!(head.server.as_deref(), Some("test-gateway"));
    }

    #[test]
    fn status_and_search_helpers() {
        assert!(is_ok_status(200));
        assert!(is_ok_status(204));
        assert!(is_ok_status(301));
        assert!(is_ok_status(399));
        assert!(!is_ok_status(199));
        assert!(!is_ok_status(400));
        assert!(!is_ok_status(403));
        assert!(!is_ok_status(451));
        assert!(!is_ok_status(502));

        assert_eq!(find_subslice(b"abc\r\n\r\ndef", b"\r\n\r\n"), Some(3));
        assert_eq!(find_subslice(b"abc", b"\r\n\r\n"), None);
        assert_eq!(find_subslice(b"abc", b""), Some(0));
    }

    #[test]
    fn colo_extraction_rejects_junk() {
        assert_eq!(extract_colo(b"colo=IAD\n").as_deref(), Some("IAD"));
        assert_eq!(extract_colo(b"x=1\r\ncolo=AMS\r\n"), Some("AMS".to_string()));
        assert_eq!(extract_colo(b"colo=bad value!\n"), None);
        assert_eq!(extract_colo(b"nothing here"), None);
    }

    #[test]
    fn formats_ipv6_addresses_with_brackets() {
        assert_eq!(host_port("1.2.3.4", 443), "1.2.3.4:443");
        assert_eq!(host_port("2001:db8::1", 8443), "[2001:db8::1]:8443");
    }

    #[test]
    fn websocket_probe_accepts_http_101() {
        let cfg = ProbeConfig::new(
            Mode::Http,
            "example.com",
            "example.com".to_string(),
            "/ws".to_string(),
            None,
            Duration::from_secs(1),
        )
        .unwrap();
        assert!(!cfg.accepts_status(101));
        assert!(cfg.accepts_status(204));
        assert!(!cfg.accepts_status(404));

        let cfg = cfg.with_websocket(true);
        assert!(cfg.accepts_status(101));
        assert!(cfg.accepts_status(204));
        assert!(!cfg.accepts_status(404));
    }
}
