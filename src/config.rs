//! Parse common proxy client configs into probe settings.
//!
//! Supported inputs:
//! - share links: `vless://`, `vmess://`, `trojan://`
//! - Xray / V2Ray or sing-box JSON outbounds
//! - Clash / Clash.Meta YAML proxy definitions
//!
//! The parser extracts the TLS SNI, HTTP `Host` header, request path, port and transport so the
//! scanner can find working IPs for that exact config (for example alternate Cloudflare edge IPs
//! for a VLESS+WS+TLS worker config). It never contacts the server named in the config.

use std::collections::HashMap;
use std::net::IpAddr;

use anyhow::{bail, Context, Result};
use serde_json::Value;

use crate::probe::Mode;

/// Raw properties extracted from a proxy config.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ConfigProfile {
    /// Human-readable source description, e.g. `VLESS share link` or `Clash YAML (trojan)`.
    pub kind: String,
    pub protocol: String,
    pub server: Option<String>,
    pub port: Option<u16>,
    pub sni: Option<String>,
    pub host: Option<String>,
    pub path: Option<String>,
    pub transport: Option<String>,
    pub tls: bool,
    pub reality: bool,
}

/// Probe settings derived from a config, ready to feed into [`crate::probe::ProbeConfig`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ConfigProbe {
    pub sni: String,
    pub host: String,
    pub path: String,
    pub port: u16,
    pub mode: Mode,
    pub websocket: bool,
    /// Extra explanation when the config uses a transport we can only verify at TLS/ TCP level.
    pub note: Option<String>,
}

impl ConfigProfile {
    /// Parse a share link, JSON config or Clash YAML config.
    pub fn parse(text: &str) -> Result<Self> {
        let text = text.trim().trim_start_matches('\u{feff}');
        if text.is_empty() {
            bail!("config is empty");
        }
        if text.starts_with('{') || text.starts_with('[') {
            return parse_json_config(text);
        }
        for line in text.lines() {
            let line = line.trim();
            if line.is_empty() || line.starts_with('#') {
                continue;
            }
            if is_share_link(line) {
                return parse_share_link(line);
            }
        }
        if text.contains("proxies:") || text.contains("server:") || text.trim_start().starts_with("- ") {
            return parse_clash_yaml(text);
        }
        bail!(
            "unsupported config format — paste a vless://, vmess:// or trojan:// share link, an Xray/V2Ray/sing-box JSON config, or a Clash YAML proxy"
        )
    }

    /// Resolve the probe SNI / Host / path / port / mode for this config.
    pub fn to_probe(&self) -> Result<ConfigProbe> {
        let server = self.server.as_deref().map(clean_host);
        let explicit_sni = self.sni.as_deref().map(clean_host).filter(|s| !s.is_empty());
        let host_header = self.host.as_deref().map(clean_host).filter(|s| !s.is_empty());

        let sni = explicit_sni
            .clone()
            .or_else(|| host_header.clone().filter(|h| is_dns_name(h)))
            .or_else(|| server.clone().filter(|s| is_dns_name(s)))
            .ok_or_else(|| {
                anyhow::anyhow!(
                    "config does not contain a usable SNI / domain name (server is missing or is an IP address); pass --sni <domain> / set the SNI field manually"
                )
            })?;
        if !is_dns_name(&sni) {
            bail!(
                "config SNI '{}' is not a DNS hostname (SNI cannot be an IP address); set --sni / the SNI field manually",
                sni
            );
        }

        let host = host_header.unwrap_or_else(|| sni.clone());
        let mut path = self
            .path
            .as_deref()
            .map(str::trim)
            .filter(|p| !p.is_empty())
            .unwrap_or("/")
            .to_string();
        if !path.starts_with('/') {
            path.insert(0, '/');
        }
        if path.chars().any(|c| c.is_control() || c.is_whitespace()) {
            bail!("config path '{}' contains spaces or control characters", path);
        }

        let transport = self
            .transport
            .as_deref()
            .map(str::trim)
            .filter(|t| !t.is_empty())
            .unwrap_or("tcp")
            .to_ascii_lowercase();
        let port = self
            .port
            .unwrap_or(if self.tls { 443 } else { 80 });

        let (mode, websocket, note) = if !self.tls {
            (
                Mode::Tcp,
                false,
                Some("config has no TLS; only TCP reachability is tested".to_string()),
            )
        } else if self.reality {
            (
                Mode::Tls,
                false,
                Some("Reality config: verifying TCP + TLS handshake/certificate only".to_string()),
            )
        } else if matches!(transport.as_str(), "ws" | "websocket" | "httpupgrade") {
            (Mode::Http, true, None)
        } else {
            (
                Mode::Tls,
                false,
                Some(format!(
                    "transport '{}' is not HTTP-probed: verifying TCP + TLS handshake/certificate",
                    transport
                )),
            )
        };

        Ok(ConfigProbe {
            sni,
            host,
            path,
            port,
            mode,
            websocket,
            note,
        })
    }

    /// One-line summary shown in the CLI banner and the GUI config status.
    pub fn summary(&self, probe: &ConfigProbe) -> String {
        let transport = self.transport.as_deref().unwrap_or("tcp");
        let mut text = format!(
            "{} · {} · port {} · transport {} · SNI {} · Host {} · path {}{}",
            self.kind,
            self.protocol,
            probe.port,
            transport,
            probe.sni,
            probe.host,
            probe.path,
            if probe.websocket { " · WebSocket upgrade" } else { "" }
        );
        if let Some(note) = &probe.note {
            text.push_str(" · ");
            text.push_str(note);
        }
        text
    }
}

fn is_share_link(line: &str) -> bool {
    let lower = line.to_ascii_lowercase();
    lower.starts_with("vless://") || lower.starts_with("vmess://") || lower.starts_with("trojan://")
}

fn parse_share_link(line: &str) -> Result<ConfigProfile> {
    let line = line.trim();
    let (scheme, rest) = line
        .split_once("://")
        .context("invalid share link (missing ://)")?;
    match scheme.to_ascii_lowercase().as_str() {
        "vmess" => parse_vmess_link(rest),
        "vless" | "trojan" => parse_url_link(&scheme.to_ascii_lowercase(), rest),
        other => bail!("unsupported share link scheme '{}://'", other),
    }
}

fn parse_vmess_link(rest: &str) -> Result<ConfigProfile> {
    let encoded = rest.split('#').next().unwrap_or("").trim();
    if encoded.is_empty() {
        bail!("VMess link is missing its base64 payload");
    }
    let bytes = base64_decode(encoded).context("VMess link contains invalid base64")?;
    let text = String::from_utf8(bytes).context("VMess link payload is not valid UTF-8")?;
    let value: Value = serde_json::from_str(&text).context("VMess link payload is not valid JSON")?;
    parse_vmess_value(&value)
}

fn parse_url_link(scheme: &str, rest: &str) -> Result<ConfigProfile> {
    let without_fragment = rest.split('#').next().unwrap_or(rest);
    let (authority, query) = match without_fragment.split_once('?') {
        Some((a, q)) => (a, Some(q)),
        None => (without_fragment, None),
    };
    let host_port = authority.rsplit_once('@').map(|(_, hp)| hp).unwrap_or(authority);
    let (server, port) = parse_host_port(host_port, None);
    if server.is_empty() {
        bail!("{} share link is missing the server address", scheme.to_uppercase());
    }
    let params = parse_query(query.unwrap_or(""));
    let security = get_param(&params, "security")
        .unwrap_or("")
        .to_ascii_lowercase();
    let protocol = scheme.to_ascii_lowercase();
    let reality = security == "reality";
    let tls = match protocol.as_str() {
        "trojan" => security != "none",
        "vless" => matches!(security.as_str(), "tls" | "reality"),
        _ => false,
    };
    let transport = get_param(&params, "type")
        .or_else(|| get_param(&params, "net"))
        .unwrap_or("tcp")
        .to_ascii_lowercase();
    let sni = get_param(&params, "sni")
        .or_else(|| get_param(&params, "peer"))
        .or_else(|| get_param(&params, "servername"))
        .map(str::to_string);
    let host = get_param(&params, "host")
        .or_else(|| get_param(&params, "hostheader"))
        .map(str::to_string);
    let path = get_param(&params, "path").map(str::to_string);

    Ok(ConfigProfile {
        kind: format!("{} share link", protocol.to_ascii_uppercase()),
        protocol,
        server: Some(server),
        port,
        sni,
        host,
        path,
        transport: Some(transport),
        tls,
        reality,
    })
}

fn parse_vmess_value(value: &Value) -> Result<ConfigProfile> {
    let add = value_string(value.get("add")).context("VMess config is missing 'add' (server address)")?;
    let port = value.get("port").and_then(value_u16);
    let tls_raw = value_string(value.get("tls")).unwrap_or_default().to_ascii_lowercase();
    let reality = tls_raw == "reality";
    let tls = tls_raw == "tls" || reality;
    let sni = value_string(value.get("sni")).or_else(|| value_string(value.get("servername")));
    let host = value_string(value.get("host"));
    let path = value_string(value.get("path"));
    let transport = value_string(value.get("net"))
        .or_else(|| value_string(value.get("network")))
        .unwrap_or_else(|| "tcp".to_string())
        .to_ascii_lowercase();

    Ok(ConfigProfile {
        kind: "VMess share link".to_string(),
        protocol: "vmess".to_string(),
        server: Some(add),
        port,
        sni,
        host,
        path,
        transport: Some(transport),
        tls,
        reality,
    })
}

fn parse_json_config(text: &str) -> Result<ConfigProfile> {
    let value: Value = serde_json::from_str(text).context("invalid JSON config")?;
    if let Some(outbounds) = value.get("outbounds").and_then(Value::as_array) {
        let mut first_error: Option<anyhow::Error> = None;
        for outbound in outbounds {
            match parse_outbound(outbound) {
                Ok(Some(profile)) => return Ok(profile),
                Ok(None) => {}
                Err(err) => {
                    if first_error.is_none() {
                        first_error = Some(err);
                    }
                }
            }
        }
        if let Some(err) = first_error {
            return Err(err);
        }
        bail!("no supported proxy outbound (vless / vmess / trojan) found in JSON config");
    }
    if let Some(profile) = parse_outbound(&value)? {
        return Ok(profile);
    }
    bail!("unsupported JSON config: expected an Xray/V2Ray or sing-box outbound with vless / vmess / trojan");
}

fn parse_outbound(value: &Value) -> Result<Option<ConfigProfile>> {
    if !value.is_object() {
        return Ok(None);
    }
    let protocol = value_string(value.get("protocol"))
        .or_else(|| value_string(value.get("type")))
        .unwrap_or_default()
        .to_ascii_lowercase();
    if protocol.is_empty() {
        return Ok(None);
    }
    if !matches!(protocol.as_str(), "vless" | "vmess" | "trojan") {
        return Ok(None);
    }

    // Xray / V2Ray outbound
    if value.get("settings").is_some() || value.get("streamSettings").is_some() {
        let settings = value.get("settings").unwrap_or(&Value::Null);
        let server_entry = settings
            .get("vnext")
            .and_then(Value::as_array)
            .and_then(|a| a.first())
            .or_else(|| {
                settings
                    .get("servers")
                    .and_then(Value::as_array)
                    .and_then(|a| a.first())
            });
        let server = server_entry
            .and_then(|s| value_string(s.get("address")))
            .or_else(|| value_string(settings.get("address")));
        let port = server_entry
            .and_then(|s| s.get("port"))
            .and_then(value_u16)
            .or_else(|| settings.get("port").and_then(value_u16));
        if server.is_none() && port.is_none() {
            return Ok(None);
        }

        let stream = value
            .get("streamSettings")
            .or_else(|| value.get("stream_settings"))
            .unwrap_or(&Value::Null);
        let transport = value_string(stream.get("network"))
            .unwrap_or_else(|| "tcp".to_string())
            .to_ascii_lowercase();
        let security = value_string(stream.get("security"))
            .unwrap_or_else(|| "none".to_string())
            .to_ascii_lowercase();
        let reality = security == "reality";
        let tls = security == "tls" || reality;
        let tls_settings = stream.get("tlsSettings").unwrap_or(&Value::Null);
        let reality_settings = stream.get("realitySettings").unwrap_or(&Value::Null);
        let sni = value_string(tls_settings.get("serverName"))
            .or_else(|| value_string(reality_settings.get("serverName")))
            .or_else(|| value_string(tls_settings.get("sni")));

        let ws = stream.get("wsSettings").unwrap_or(&Value::Null);
        let httpupgrade = stream.get("httpupgradeSettings").unwrap_or(&Value::Null);
        let xhttp = stream.get("xhttpSettings").unwrap_or(&Value::Null);
        let http_settings = stream.get("httpSettings").unwrap_or(&Value::Null);
        let host = header_host(ws)
            .or_else(|| header_host(httpupgrade))
            .or_else(|| header_host(xhttp))
            .or_else(|| value_string(ws.get("host")))
            .or_else(|| value_string(httpupgrade.get("host")))
            .or_else(|| value_string(xhttp.get("host")))
            .or_else(|| first_host(http_settings.get("host")));
        let path = value_string(ws.get("path"))
            .or_else(|| value_string(httpupgrade.get("path")))
            .or_else(|| value_string(xhttp.get("path")))
            .or_else(|| value_string(http_settings.get("path")));

        return Ok(Some(ConfigProfile {
            kind: "Xray/V2Ray JSON outbound".to_string(),
            protocol,
            server,
            port,
            sni,
            host,
            path,
            transport: Some(transport),
            tls,
            reality,
        }));
    }

    // sing-box outbound
    if value.get("server").is_some() || value.get("server_port").is_some() {
        let server = value_string(value.get("server"));
        let port = value.get("server_port").and_then(value_u16);
        let tls_value = value.get("tls");
        let tls_enabled = match tls_value {
            Some(Value::Bool(b)) => *b,
            Some(Value::Object(map)) => map
                .get("enabled")
                .and_then(Value::as_bool)
                .unwrap_or(true),
            _ => false,
        };
        let sni = tls_value.and_then(|tls| value_string(tls.get("server_name")));
        let transport_obj = value.get("transport").unwrap_or(&Value::Null);
        let transport = value_string(transport_obj.get("type"))
            .unwrap_or_else(|| "tcp".to_string())
            .to_ascii_lowercase();
        let path = value_string(transport_obj.get("path"));
        let host = header_host(transport_obj)
            .or_else(|| first_host(transport_obj.get("host")));
        return Ok(Some(ConfigProfile {
            kind: "sing-box JSON outbound".to_string(),
            protocol,
            server,
            port,
            sni,
            host,
            path,
            transport: Some(transport),
            tls: tls_enabled,
            reality: false,
        }));
    }

    Ok(None)
}

fn parse_clash_yaml(text: &str) -> Result<ConfigProfile> {
    let lines: Vec<&str> = text.lines().collect();
    let mut blocks: Vec<Vec<(usize, String)>> = Vec::new();
    let mut in_proxies = false;
    let mut saw_proxies = false;
    let mut item_indent: Option<usize> = None;
    let mut current: Vec<(usize, String)> = Vec::new();

    for raw in &lines {
        let stripped = strip_yaml_comment(raw);
        if stripped.trim().is_empty() {
            continue;
        }
        let indent = leading_spaces(&stripped);
        let trimmed = stripped.trim_start();

        if !saw_proxies {
            if let Some(after) = trimmed.strip_prefix("proxies:") {
                saw_proxies = true;
                if after.trim().is_empty() || after.trim_start().starts_with('#') {
                    in_proxies = true;
                }
                continue;
            }
        }

        if in_proxies {
            if let Some(item_rest) = trimmed.strip_prefix("- ") {
                match item_indent {
                    None => {
                        item_indent = Some(indent);
                        let spaces_after = item_rest.len() - item_rest.trim_start().len();
                        let key_indent = indent + 1 + spaces_after;
                        current.push((key_indent, item_rest.trim_start().to_string()));
                    }
                    Some(base) if indent == base => {
                        if !current.is_empty() {
                            blocks.push(std::mem::take(&mut current));
                        }
                        let spaces_after = item_rest.len() - item_rest.trim_start().len();
                        let key_indent = indent + 1 + spaces_after;
                        current.push((key_indent, item_rest.trim_start().to_string()));
                    }
                    Some(base) if indent > base => {
                        current.push((indent, trimmed.to_string()));
                    }
                    Some(base) => {
                        // dedented out of the proxies list
                        let _ = base;
                        in_proxies = false;
                    }
                }
                continue;
            }
            if let Some(base) = item_indent {
                if indent <= base {
                    in_proxies = false;
                    continue;
                }
            }
            if !current.is_empty() {
                current.push((indent, trimmed.to_string()));
            }
        }
    }
    if !current.is_empty() {
        blocks.push(current);
    }

    if blocks.is_empty() {
        // Accept a single proxy snippet without the surrounding `proxies:` key.
        let mut block = Vec::new();
        for raw in &lines {
            let stripped = strip_yaml_comment(raw);
            if stripped.trim().is_empty() {
                continue;
            }
            let indent = leading_spaces(&stripped);
            let mut trimmed = stripped.trim_start();
            if let Some(rest) = trimmed.strip_prefix("- ") {
                trimmed = rest.trim_start();
            }
            block.push((indent, trimmed.to_string()));
        }
        if !block.is_empty() {
            blocks.push(block);
        }
    }

    let mut first_error: Option<anyhow::Error> = None;
    for block in &blocks {
        match parse_clash_block(block) {
            Ok(Some(profile)) => return Ok(profile),
            Ok(None) => {}
            Err(err) => {
                if first_error.is_none() {
                    first_error = Some(err);
                }
            }
        }
    }
    if let Some(err) = first_error {
        return Err(err);
    }
    bail!("no supported proxy entry (vless / vmess / trojan with server + port) found in Clash YAML");
}

fn parse_clash_block(lines: &[(usize, String)]) -> Result<Option<ConfigProfile>> {
    let mut map: HashMap<String, String> = HashMap::new();
    let mut stack: Vec<(usize, String)> = Vec::new();

    for (indent, content) in lines {
        let content = content.trim();
        if content.is_empty() {
            continue;
        }
        if let Some(rest) = content.strip_prefix("- ") {
            if !stack.is_empty() {
                let path = stack
                    .iter()
                    .map(|(_, k)| k.as_str())
                    .collect::<Vec<_>>()
                    .join(".");
                let value = unquote(rest.trim());
                let entry = map.entry(path).or_default();
                if !entry.is_empty() {
                    entry.push('\n');
                }
                entry.push_str(&value);
            }
            continue;
        }
        let Some((raw_key, raw_value)) = content.split_once(':') else {
            continue;
        };
        let key = unquote(raw_key.trim()).to_ascii_lowercase();
        if key.is_empty() {
            continue;
        }
        while let Some((top_indent, _)) = stack.last() {
            if *top_indent >= *indent {
                stack.pop();
            } else {
                break;
            }
        }
        let path = if stack.is_empty() {
            key.clone()
        } else {
            format!(
                "{}.{}",
                stack
                    .iter()
                    .map(|(_, k)| k.as_str())
                    .collect::<Vec<_>>()
                    .join("."),
                key
            )
        };
        let value = unquote(raw_value.trim());
        if value.is_empty() {
            stack.push((*indent, key));
        } else {
            map.insert(path, value);
        }
    }

    let protocol = map
        .get("type")
        .map(|s| s.to_ascii_lowercase())
        .unwrap_or_default();
    if !matches!(protocol.as_str(), "vless" | "vmess" | "trojan") {
        return Ok(None);
    }
    let Some(server) = map.get("server").cloned().filter(|s| !s.is_empty()) else {
        return Ok(None);
    };
    let port = map
        .get("port")
        .and_then(|p| p.trim().parse::<u16>().ok())
        .filter(|p| *p > 0);
    let tls = map
        .get("tls")
        .map(|v| matches!(v.to_ascii_lowercase().as_str(), "true" | "yes" | "1"))
        .unwrap_or(protocol == "trojan");
    let has_reality_opts = map
        .keys()
        .any(|key| key == "reality-opts" || key.starts_with("reality-opts."));
    let reality = map
        .get("reality")
        .map(|v| matches!(v.to_ascii_lowercase().as_str(), "true" | "yes" | "1"))
        .unwrap_or(false)
        || has_reality_opts;
    let sni = first_value(
        map.get("servername")
            .or_else(|| map.get("sni"))
            .or_else(|| map.get("peer")),
    );
    let host = first_value(
        map.get("ws-opts.headers.host")
            .or_else(|| map.get("http-opts.headers.host"))
            .or_else(|| map.get("h2-opts.headers.host"))
            .or_else(|| map.get("h2-opts.host"))
            .or_else(|| map.get("http-opts.host"))
            .or_else(|| map.get("ws-opts.host")),
    )
    .or_else(|| header_list_host(map.get("ws-opts.headers")))
    .or_else(|| header_list_host(map.get("http-opts.headers")));
    let path = first_value(
        map.get("ws-opts.path")
            .or_else(|| map.get("http-opts.path"))
            .or_else(|| map.get("h2-opts.path"))
            .or_else(|| map.get("xhttp-opts.path")),
    );
    let transport = map
        .get("network")
        .map(|s| s.to_ascii_lowercase())
        .unwrap_or_else(|| "tcp".to_string());

    Ok(Some(ConfigProfile {
        kind: format!("Clash YAML ({})", protocol.to_ascii_uppercase()),
        protocol,
        server: Some(server),
        port,
        sni,
        host,
        path,
        transport: Some(transport),
        tls,
        reality,
    }))
}

// --- small parsing helpers --------------------------------------------------------------------

fn value_string(value: Option<&Value>) -> Option<String> {
    match value? {
        Value::String(s) => {
            let t = s.trim();
            if t.is_empty() {
                None
            } else {
                Some(t.to_string())
            }
        }
        Value::Number(n) => Some(n.to_string()),
        _ => None,
    }
}

fn value_u16(value: &Value) -> Option<u16> {
    match value {
        Value::Number(n) => n.as_u64().and_then(|v| u16::try_from(v).ok()),
        Value::String(s) => s.trim().parse::<u16>().ok(),
        _ => None,
    }
    .filter(|p| *p > 0)
}

fn first_host(value: Option<&Value>) -> Option<String> {
    match value? {
        Value::String(s) => {
            let t = s.trim();
            if t.is_empty() {
                None
            } else {
                Some(t.to_string())
            }
        }
        Value::Array(items) => items.iter().find_map(|item| value_string(Some(item))),
        _ => None,
    }
}

fn header_host(value: &Value) -> Option<String> {
    let headers = value.get("headers")?;
    let obj = headers.as_object()?;
    for (key, val) in obj {
        if key.eq_ignore_ascii_case("host") {
            return first_host(Some(val));
        }
    }
    None
}

fn clean_host(value: &str) -> String {
    value.trim().trim_end_matches('.').to_string()
}

fn is_dns_name(value: &str) -> bool {
    let value = clean_host(value);
    !value.is_empty()
        && value.parse::<IpAddr>().is_err()
        && !value.contains(':')
        && !value.contains('[')
        && !value.contains(']')
        && !value.chars().any(|c| c.is_whitespace() || c.is_control())
}

fn parse_host_port(input: &str, default_port: Option<u16>) -> (String, Option<u16>) {
    let s = input.trim();
    if let Some(rest) = s.strip_prefix('[') {
        if let Some((host, after)) = rest.split_once(']') {
            let port = after
                .strip_prefix(':')
                .and_then(|p| p.trim().parse::<u16>().ok())
                .filter(|p| *p > 0)
                .or(default_port);
            return (host.to_string(), port);
        }
    }
    if let Some((host, raw_port)) = s.rsplit_once(':') {
        if !host.contains(':') {
            if let Ok(port) = raw_port.trim().parse::<u16>() {
                if port > 0 {
                    return (host.to_string(), Some(port));
                }
            }
        }
    }
    (s.to_string(), default_port)
}

fn parse_query(query: &str) -> Vec<(String, String)> {
    query
        .split('&')
        .filter(|part| !part.is_empty())
        .map(|part| {
            let (key, value) = part.split_once('=').unwrap_or((part, ""));
            (percent_decode(key).to_ascii_lowercase(), percent_decode(value))
        })
        .collect()
}

fn get_param<'a>(params: &'a [(String, String)], key: &str) -> Option<&'a str> {
    params
        .iter()
        .find(|(k, _)| k == key)
        .map(|(_, v)| v.as_str())
        .filter(|v| !v.trim().is_empty())
}

fn percent_decode(input: &str) -> String {
    let bytes = input.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%' && i + 2 < bytes.len() {
            if let (Some(hi), Some(lo)) = (hex_value(bytes[i + 1]), hex_value(bytes[i + 2])) {
                out.push((hi << 4) | lo);
                i += 3;
                continue;
            }
        }
        out.push(bytes[i]);
        i += 1;
    }
    String::from_utf8_lossy(&out).into_owned()
}

fn hex_value(byte: u8) -> Option<u8> {
    match byte {
        b'0'..=b'9' => Some(byte - b'0'),
        b'a'..=b'f' => Some(byte - b'a' + 10),
        b'A'..=b'F' => Some(byte - b'A' + 10),
        _ => None,
    }
}

fn base64_decode(input: &str) -> Result<Vec<u8>> {
    let mut out = Vec::new();
    let mut buffer: u32 = 0;
    let mut bits = 0u32;
    let mut seen_padding = false;
    for ch in input.chars() {
        if ch.is_ascii_whitespace() {
            continue;
        }
        if ch == '=' {
            seen_padding = true;
            continue;
        }
        if seen_padding {
            bail!("unexpected base64 data after padding");
        }
        let value = match ch {
            'A'..='Z' => ch as u32 - 'A' as u32,
            'a'..='z' => ch as u32 - 'a' as u32 + 26,
            '0'..='9' => ch as u32 - '0' as u32 + 52,
            '+' | '-' => 62,
            '/' | '_' => 63,
            other => bail!("invalid base64 character '{}'", other),
        };
        buffer = (buffer << 6) | value;
        bits += 6;
        if bits >= 8 {
            bits -= 8;
            out.push(((buffer >> bits) & 0xff) as u8);
            if bits == 0 {
                buffer = 0;
            } else {
                buffer &= (1 << bits) - 1;
            }
        }
    }
    Ok(out)
}

fn strip_yaml_comment(line: &str) -> String {
    let mut out = String::with_capacity(line.len());
    let mut quote: Option<char> = None;
    let mut prev_ws = true;
    for ch in line.chars() {
        if let Some(q) = quote {
            out.push(ch);
            if ch == q {
                quote = None;
            }
            prev_ws = ch.is_whitespace();
            continue;
        }
        if ch == '"' || ch == '\'' {
            quote = Some(ch);
            out.push(ch);
            prev_ws = false;
            continue;
        }
        if ch == '#' && prev_ws {
            break;
        }
        out.push(ch);
        prev_ws = ch.is_whitespace();
    }
    out.trim_end().to_string()
}

fn leading_spaces(line: &str) -> usize {
    line.chars().take_while(|c| *c == ' ' || *c == '\t').count()
}

fn unquote(value: &str) -> String {
    let value = value.trim();
    if value.len() >= 2 {
        let bytes = value.as_bytes();
        let first = bytes[0] as char;
        let last = bytes[value.len() - 1] as char;
        if (first == '"' && last == '"') || (first == '\'' && last == '\'') {
            let inner = &value[1..value.len() - 1];
            if first == '"' {
                return inner.replace("\\\"", "\"").replace("\\\\", "\\");
            }
            return inner.to_string();
        }
    }
    value.to_string()
}

fn first_value(value: Option<&String>) -> Option<String> {
    let value = value?;
    value
        .lines()
        .flat_map(|line| line.split(','))
        .map(|part| unquote(part.trim()))
        .find(|part| !part.is_empty())
}

fn header_list_host(value: Option<&String>) -> Option<String> {
    let value = value?;
    for line in value.lines() {
        if let Some((name, val)) = line.split_once(':') {
            if name.trim().eq_ignore_ascii_case("host") {
                let val = unquote(val.trim());
                if !val.is_empty() {
                    return Some(val);
                }
            }
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_vless_ws_tls_link() {
        let link = "vless://11111111-2222-3333-4444-555555555555@worker.example.com:443?encryption=none&security=tls&sni=edge.example.com&type=ws&host=worker.example.com&path=%2Fws%3Fed%3D2048#My%20Node";
        let profile = ConfigProfile::parse(link).unwrap();
        assert_eq!(profile.protocol, "vless");
        assert_eq!(profile.server.as_deref(), Some("worker.example.com"));
        assert_eq!(profile.port, Some(443));
        assert_eq!(profile.sni.as_deref(), Some("edge.example.com"));
        assert_eq!(profile.host.as_deref(), Some("worker.example.com"));
        assert_eq!(profile.path.as_deref(), Some("/ws?ed=2048"));
        assert_eq!(profile.transport.as_deref(), Some("ws"));
        assert!(profile.tls);

        let probe = profile.to_probe().unwrap();
        assert_eq!(probe.sni, "edge.example.com");
        assert_eq!(probe.host, "worker.example.com");
        assert_eq!(probe.path, "/ws?ed=2048");
        assert_eq!(probe.mode, Mode::Http);
        assert!(probe.websocket);
    }

    #[test]
    fn parses_trojan_and_reality_links() {
        let trojan = "trojan://secret@example.com:8443?security=tls&sni=cdn.example.com&type=tcp#node";
        let profile = ConfigProfile::parse(trojan).unwrap();
        assert_eq!(profile.protocol, "trojan");
        assert_eq!(profile.port, Some(8443));
        assert!(profile.tls);
        let probe = profile.to_probe().unwrap();
        assert_eq!(probe.mode, Mode::Tls);
        assert!(!probe.websocket);
        assert_eq!(probe.sni, "cdn.example.com");
        assert_eq!(probe.host, "cdn.example.com");

        let reality = "vless://id@1.2.3.4:443?security=reality&sni=www.microsoft.com&type=tcp#r";
        let profile = ConfigProfile::parse(reality).unwrap();
        assert!(profile.reality);
        let probe = profile.to_probe().unwrap();
        assert_eq!(probe.mode, Mode::Tls);
        assert_eq!(probe.sni, "www.microsoft.com");
        assert_eq!(probe.port, 443);
    }

    #[test]
    fn parses_plain_trojan_without_security_param() {
        let profile = ConfigProfile::parse("trojan://pw@example.com:443?sni=example.com#n").unwrap();
        assert!(profile.tls);
        let probe = profile.to_probe().unwrap();
        assert_eq!(probe.mode, Mode::Tls);
    }

    #[test]
    fn rejects_config_without_sni_or_domain() {
        let profile = ConfigProfile::parse("vless://id@1.2.3.4:443?security=tls&type=tcp").unwrap();
        assert!(profile.to_probe().is_err());

        let profile = ConfigProfile::parse("vless://id@1.2.3.4:443?security=none&type=tcp").unwrap();
        let probe = profile.to_probe().unwrap_err();
        assert!(probe.to_string().contains("SNI"));
    }

    #[test]
    fn parses_vmess_base64_link() {
        use base64_encode_for_test as b64;
        let json = r#"{"v":"2","ps":"node","add":"vm.example.com","port":"443","id":"uuid","aid":"0","net":"ws","host":"ws.example.com","path":"/vm","tls":"tls","sni":"sni.example.com"}"#;
        let link = format!("vmess://{}#Node", b64(json.as_bytes()));
        let profile = ConfigProfile::parse(&link).unwrap();
        assert_eq!(profile.protocol, "vmess");
        assert_eq!(profile.server.as_deref(), Some("vm.example.com"));
        assert_eq!(profile.port, Some(443));
        assert_eq!(profile.sni.as_deref(), Some("sni.example.com"));
        assert_eq!(profile.host.as_deref(), Some("ws.example.com"));
        assert_eq!(profile.path.as_deref(), Some("/vm"));
        assert_eq!(profile.transport.as_deref(), Some("ws"));
        let probe = profile.to_probe().unwrap();
        assert!(probe.websocket);
        assert_eq!(probe.mode, Mode::Http);
    }

    #[test]
    fn parses_xray_json_outbound() {
        let config = r#"{
            "outbounds": [
                { "protocol": "freedom", "settings": {} },
                {
                    "protocol": "vless",
                    "settings": { "vnext": [{ "address": "worker.example.com", "port": 443, "users": [{ "id": "uuid" }] }] },
                    "streamSettings": {
                        "network": "ws",
                        "security": "tls",
                        "tlsSettings": { "serverName": "worker.example.com" },
                        "wsSettings": { "path": "/chat", "headers": { "Host": "host.example.com" } }
                    }
                }
            ]
        }"#;
        let profile = ConfigProfile::parse(config).unwrap();
        assert_eq!(profile.kind, "Xray/V2Ray JSON outbound");
        assert_eq!(profile.server.as_deref(), Some("worker.example.com"));
        assert_eq!(profile.sni.as_deref(), Some("worker.example.com"));
        assert_eq!(profile.host.as_deref(), Some("host.example.com"));
        assert_eq!(profile.path.as_deref(), Some("/chat"));
        let probe = profile.to_probe().unwrap();
        assert_eq!(probe.mode, Mode::Http);
        assert!(probe.websocket);
    }

    #[test]
    fn parses_sing_box_json_outbound() {
        let config = r#"{
            "outbounds": [{
                "type": "trojan",
                "server": "example.com",
                "server_port": 2053,
                "tls": { "enabled": true, "server_name": "example.com" },
                "transport": { "type": "ws", "path": "/ws", "headers": { "Host": "cdn.example.com" } }
            }]
        }"#;
        let profile = ConfigProfile::parse(config).unwrap();
        assert_eq!(profile.kind, "sing-box JSON outbound");
        assert_eq!(profile.port, Some(2053));
        assert_eq!(profile.host.as_deref(), Some("cdn.example.com"));
        let probe = profile.to_probe().unwrap();
        assert_eq!(probe.mode, Mode::Http);
        assert!(probe.websocket);
        assert_eq!(probe.path, "/ws");
    }

    #[test]
    fn parses_clash_yaml_proxy() {
        let yaml = r#"
proxies:
  - name: "US node"
    type: ss
    server: ss.example.com
    port: 8388
    cipher: aes-256-gcm
  - name: "DE node"
    type: vless
    server: edge.example.com
    port: 443
    uuid: 11111111-2222-3333-4444-555555555555
    tls: true
    servername: sni.example.com
    network: ws
    ws-opts:
      path: /clash-ws
      headers:
        Host: host.example.com
    skip-cert-verify: false
"#;
        let profile = ConfigProfile::parse(yaml).unwrap();
        assert_eq!(profile.kind, "Clash YAML (VLESS)");
        assert_eq!(profile.server.as_deref(), Some("edge.example.com"));
        assert_eq!(profile.port, Some(443));
        assert_eq!(profile.sni.as_deref(), Some("sni.example.com"));
        assert_eq!(profile.host.as_deref(), Some("host.example.com"));
        assert_eq!(profile.path.as_deref(), Some("/clash-ws"));
        assert!(profile.tls);
        let probe = profile.to_probe().unwrap();
        assert_eq!(probe.mode, Mode::Http);
        assert!(probe.websocket);
    }

    #[test]
    fn parses_single_clash_proxy_snippet_and_bad_yaml() {
        let yaml = "type: vmess\nserver: vm.example.com\nport: 8443\nservername: vm.example.com\nnetwork: ws\nws-opts:\n  path: /vm\n";
        let profile = ConfigProfile::parse(yaml).unwrap();
        assert_eq!(profile.kind, "Clash YAML (VMESS)");
        assert_eq!(profile.sni.as_deref(), Some("vm.example.com"));
        assert!(profile.tls == false); // vmess snippet had no tls key

        let reality = "type: vless\nserver: 1.2.3.4\nport: 443\ntls: true\nservername: www.microsoft.com\nnetwork: tcp\nclient-fingerprint: chrome\nreality-opts:\n  public-key: abc\n  short-id: def\n";
        let profile = ConfigProfile::parse(reality).unwrap();
        assert!(profile.reality);
        let probe = profile.to_probe().unwrap();
        assert_eq!(probe.sni, "www.microsoft.com");
        assert_eq!(probe.mode, Mode::Tls);
        assert_eq!(probe.port, 443);

        assert!(ConfigProfile::parse("just some random text").is_err());
        assert!(ConfigProfile::parse("ss://abc@example.com:8388#x").is_err());
    }

    #[test]
    fn base64_and_percent_decoders_handle_url_safe_and_errors() {
        assert_eq!(percent_decode("%2Fws%3Fed%3D2048").as_str(), "/ws?ed=2048");
        assert_eq!(percent_decode("a+b").as_str(), "a+b");
        assert_eq!(base64_decode("aGVsbG8").unwrap(), b"hello");
        assert_eq!(base64_decode("aGVsbG8=").unwrap(), b"hello");
        assert!(base64_decode("***").is_err());
    }

    fn base64_encode_for_test(bytes: &[u8]) -> String {
        const TABLE: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
        let mut out = String::new();
        for chunk in bytes.chunks(3) {
            let b0 = chunk[0] as u32;
            let b1 = *chunk.get(1).unwrap_or(&0) as u32;
            let b2 = *chunk.get(2).unwrap_or(&0) as u32;
            let n = (b0 << 16) | (b1 << 8) | b2;
            out.push(TABLE[((n >> 18) & 63) as usize] as char);
            out.push(TABLE[((n >> 12) & 63) as usize] as char);
            out.push(if chunk.len() > 1 {
                TABLE[((n >> 6) & 63) as usize] as char
            } else {
                '='
            });
            out.push(if chunk.len() > 2 {
                TABLE[(n & 63) as usize] as char
            } else {
                '='
            });
        }
        out
    }
}
