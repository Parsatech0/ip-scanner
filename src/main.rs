//! ip-scanner — clean / white IP scanner.
//!
//! Scans IPs (single addresses or CIDR ranges) and keeps the ones that pass a real probe:
//! TCP connect -> TLS handshake with a chosen SNI -> HTTPS request with a chosen Host / path,
//! validating the HTTP status and (optionally) an expected substring in the response body.
//!
//! Because the probe connects directly to the IP (no DNS lookup) and can verify TLS + HTTP,
//! it finds addresses that are genuinely usable on the network the tool runs on — including
//! filtered networks / Iran's national internet where only some IPs ("white" / "clean" IPs)
//! still answer.

use std::net::SocketAddr;
use std::path::PathBuf;
use std::sync::Arc;
use std::time::{Duration, Instant};

use anyhow::{bail, Context, Result};
use clap::{Parser, ValueEnum};
use colored::Colorize;
use futures::stream::{self, StreamExt};
use indicatif::{ProgressBar, ProgressStyle};

use ip_scanner::config::ConfigProfile;
use ip_scanner::countries;
use ip_scanner::input::{collect_explicit_ranges_with_ports, parse_ports, select_ips};
use ip_scanner::probe::{probe, Mode, ProbeConfig, Record};
use ip_scanner::targets;

/// How many working IPs are printed in the final table.
const TOP_SHOWN: usize = 25;

const EXAMPLES: &str = "\
EXAMPLES:
  Scan IP ranges registered to a country (bundled offline, no download needed):
    ip-scanner --country IR --random --limit 1000 --output clean-ips.txt

  Pick one or more countries by ISO code or name (comma separated):
    ip-scanner --country ir,de --random --limit 500 --ports 443,2053

  Include a country's IPv6 prefixes as well (country scans default to IPv4):
    ip-scanner --country DE --include-ipv6 --random --limit 500

  List every bundled country with its IPv4 / IPv6 prefix counts:
    ip-scanner --list-countries

  Find clean Cloudflare IPs (built-in official IPv4 ranges):
    ip-scanner --preset cloudflare --random --limit 1000 --output clean-ips.txt

  Find clean Google IPs (built-in Google frontend ranges):
    ip-scanner --preset google --random --limit 500 --output clean-google.txt

  Find the best IPs for a proxy config (VLESS/VMess/Trojan link, JSON or Clash YAML):
    ip-scanner --config my-config.txt --random --limit 1000 --output clean-ips.txt

  Scan one /24 sequentially and save full details as JSON:
    ip-scanner --cidr 104.16.0.0/24 --output results.json

  Scan several ranges and ports at once (country ranges can be mixed with --cidr / --file):
    ip-scanner --country IR --cidr 104.16.0.0/24 --ports 443,2053,8443 --concurrency 96

  Probe your own domain (e.g. behind Cloudflare) instead of the preset probe:
    ip-scanner --country DE --random --limit 500 --preset generic --sni vpn.example.com

  Reachability test only (good on a heavily restricted / national network):
    ip-scanner --cidr 1.1.1.1,8.8.8.8 --mode tcp

OUTPUT:
  --output file.txt   one working ip:port per line, fastest first
  --output file.json  full details for every working IP (latency, status, server, colo, ...)

NOTES:
  * --country uses embedded RIR-delegated ranges from ipverse/country-ip-blocks (CC0-1.0,
    snapshot 2026-12-24); it reflects registration country, not street geolocation.
  * Country scans use IPv4 prefixes by default; add --include-ipv6 to include IPv6 prefixes.
  * The probe connects straight to each IP and sets SNI + Host explicitly; no DNS is used.
  * 'clean' / 'white' means: the IP passed the configured probe from THIS machine/network.
  * Only scan ranges you are allowed to test, and keep --concurrency reasonable.
";

#[derive(Parser, Debug, Clone)]
#[command(
    name = "ip-scanner",
    version,
    about = "Clean / white IP scanner — finds IPs that pass real TCP / TLS / HTTPS probes",
    after_help = EXAMPLES
)]
struct Args {
    /// IP or CIDR to scan; repeatable and comma separated, e.g. 104.16.0.0/24 or 1.2.3.4
    #[arg(long = "cidr", value_name = "IP_OR_CIDR", value_delimiter = ',')]
    cidrs: Vec<String>,

    /// Read IPs / CIDRs from a file (one per line, '#' starts a comment)
    #[arg(long, short = 'f', value_name = "FILE")]
    file: Option<PathBuf>,

    /// Scan the bundled IP ranges of these countries (ISO code or name, e.g. IR or ir,de);
    /// repeatable and comma separated
    #[arg(long = "country", value_name = "COUNTRY", value_delimiter = ',')]
    countries: Vec<String>,

    /// Also include IPv6 prefixes for --country (country scans default to IPv4 only)
    #[arg(long)]
    include_ipv6: bool,

    /// List all bundled countries (code, name, IPv4 / IPv6 prefix counts) and exit
    #[arg(long)]
    list_countries: bool,

    /// Optional proxy config: file path or inline text (vless://, vmess://, trojan:// link,
    /// Xray/V2Ray/sing-box JSON, or Clash YAML). Extracts SNI / Host / path / port / transport
    /// for the probe; with no --cidr/--file/--country it scans the built-in Cloudflare ranges
    #[arg(long, value_name = "FILE_OR_TEXT")]
    config: Option<String>,

    /// Probe preset (sets default SNI / path / expected text)
    #[arg(long, value_enum, default_value_t = Preset::Cloudflare)]
    preset: Preset,

    /// TLS SNI (and default HTTP Host) — overrides the preset
    #[arg(long, value_name = "DOMAIN")]
    sni: Option<String>,

    /// HTTP Host header — defaults to the SNI value
    #[arg(long, value_name = "HOST")]
    host: Option<String>,

    /// HTTP request path — overrides the preset
    #[arg(long, value_name = "PATH")]
    path: Option<String>,

    /// Substring that must appear in the response body (overrides the preset)
    #[arg(long, value_name = "TEXT")]
    expect: Option<String>,

    /// Disable the expected-substring check (accept any HTTP 2xx/3xx response)
    #[arg(long, conflicts_with = "expect")]
    no_expect: bool,

    /// Probe depth: tcp = reachability, tls = TCP + TLS handshake, http = full HTTPS request
    /// (default: http, or the config's transport-aware mode when --config is used)
    #[arg(long, value_enum)]
    mode: Option<Mode>,

    /// Send WebSocket upgrade headers and accept HTTP 101 (automatic for ws/httpupgrade configs)
    #[arg(long)]
    websocket: bool,

    /// Port(s) to probe; comma separated, e.g. 443 or 443,2053,8443
    /// (default: 443, or inline ip:port / config port when available)
    #[arg(long, value_name = "PORTS")]
    ports: Option<String>,

    /// Number of probes running at the same time
    #[arg(long, default_value_t = 64, value_name = "N")]
    concurrency: usize,

    /// Timeout per stage in milliseconds (TCP connect / TLS handshake / HTTP exchange)
    #[arg(long, default_value_t = 3000, value_name = "MS")]
    timeout_ms: u64,

    /// Maximum number of IPs to scan (with --random and no --limit, 1000 IPs are sampled)
    #[arg(long, value_name = "N")]
    limit: Option<usize>,

    /// Pick distinct random IPs from the ranges instead of scanning sequentially
    #[arg(long)]
    random: bool,

    /// Save working IPs: .json = full details, anything else = "ip:port" per line
    #[arg(long, short = 'o', value_name = "FILE")]
    output: Option<PathBuf>,

    /// Also print failed IPs as they are scanned
    #[arg(long, short = 'v')]
    verbose: bool,

    /// Disable the progress bar
    #[arg(long)]
    no_progress: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, ValueEnum)]
enum Preset {
    /// www.cloudflare.com + GET /cdn-cgi/trace, expects "colo=" (finds clean Cloudflare IPs)
    Cloudflare,
    /// www.google.com + GET /generate_204, expects HTTP 2xx/3xx
    Google,
    /// No defaults: requires --sni, GET /, expects HTTP 2xx/3xx
    Generic,
}

impl Preset {
    fn as_str(self) -> &'static str {
        match self {
            Preset::Cloudflare => "cloudflare",
            Preset::Google => "google",
            Preset::Generic => "generic",
        }
    }
}

struct ProbeSettings {
    sni: String,
    host: String,
    path: String,
    expect: Option<String>,
    mode: Mode,
    websocket: bool,
    config_summary: Option<String>,
}

fn read_config_input(raw: &str) -> Result<String> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        bail!("--config must not be empty");
    }
    let looks_like_path = !trimmed.contains('\n')
        && !trimmed.contains("://")
        && !trimmed.starts_with('{')
        && !trimmed.starts_with('[')
        && (trimmed.contains('\\')
            || trimmed.contains('/')
            || trimmed.ends_with(".json")
            || trimmed.ends_with(".yaml")
            || trimmed.ends_with(".yml")
            || trimmed.ends_with(".txt")
            || trimmed.ends_with(".conf"));
    let path = PathBuf::from(trimmed);
    if path.is_file() || looks_like_path {
        return std::fs::read_to_string(&path)
            .with_context(|| format!("cannot read config file {}", path.display()));
    }
    Ok(raw.to_string())
}

fn resolve_settings(args: &Args, profile: Option<&ConfigProfile>) -> Result<ProbeSettings> {
    let config_probe = match profile {
        Some(profile) => Some(profile.to_probe()?),
        None => None,
    };
    let (default_sni, default_path, default_expect) = match args.preset {
        Preset::Cloudflare => ("www.cloudflare.com", "/cdn-cgi/trace", Some("colo=")),
        Preset::Google => ("www.google.com", "/generate_204", None),
        Preset::Generic => ("", "/", None),
    };

    let sni = args
        .sni
        .clone()
        .or_else(|| config_probe.as_ref().map(|p| p.sni.clone()))
        .unwrap_or_else(|| default_sni.to_string());
    let sni = sni.trim().trim_end_matches('.').to_string();
    if sni.is_empty() {
        bail!("--preset generic needs --sni <domain> (the TLS SNI / Host to probe with)");
    }
    if sni.chars().any(|c| c.is_control() || c.is_whitespace()) {
        bail!("--sni must not contain spaces or control characters");
    }

    let host = args
        .host
        .clone()
        .or_else(|| config_probe.as_ref().map(|p| p.host.clone()))
        .unwrap_or_else(|| sni.clone());
    let host = host.trim().trim_end_matches('.').to_string();
    if host.is_empty() {
        bail!("--host must not be empty");
    }
    if host.chars().any(|c| c.is_control() || c.is_whitespace()) {
        bail!("--host must not contain spaces or control characters");
    }

    let path = args
        .path
        .clone()
        .or_else(|| config_probe.as_ref().map(|p| p.path.clone()))
        .unwrap_or_else(|| default_path.to_string());
    let path = path.trim().to_string();
    if !path.starts_with('/') || path.chars().any(|c| c.is_control() || c == ' ') {
        bail!("--path must start with '/' and contain no spaces or control characters");
    }

    let expect = if args.no_expect {
        None
    } else {
        match &args.expect {
            Some(text) if text.is_empty() => None,
            Some(text) => Some(text.clone()),
            None if config_probe.is_some() => None,
            None => default_expect.map(str::to_string),
        }
    };

    let mode = args
        .mode
        .or_else(|| config_probe.as_ref().map(|p| p.mode))
        .unwrap_or(Mode::Http);
    let config_websocket = config_probe.as_ref().map(|p| p.websocket).unwrap_or(false);
    let websocket = args.websocket || (mode == Mode::Http && config_websocket);
    let config_summary = match (profile, &config_probe) {
        (Some(profile), Some(probe)) => Some(profile.summary(probe)),
        _ => None,
    };

    Ok(ProbeSettings {
        sni,
        host,
        path,
        expect,
        mode,
        websocket,
        config_summary,
    })
}

#[tokio::main]
async fn main() {
    let args = Args::parse();
    if let Err(err) = run(args).await {
        eprintln!("{} {:#}", "error:".red().bold(), err);
        std::process::exit(1);
    }
}

async fn run(args: Args) -> Result<()> {
    if args.list_countries {
        print!("{}", countries::table());
        return Ok(());
    }
    if args.concurrency == 0 {
        bail!("--concurrency must be at least 1");
    }
    if args.timeout_ms == 0 {
        bail!("--timeout-ms must be at least 1");
    }

    let config_profile = match &args.config {
        Some(raw) => {
            let text = read_config_input(raw)?;
            Some(ConfigProfile::parse(&text).context("cannot parse --config")?)
        }
        None => None,
    };
    let settings = resolve_settings(&args, config_profile.as_ref())?;

    let (country_list, country_ranges) = if args.countries.is_empty() {
        (Vec::new(), Vec::new())
    } else {
        let (list, ranges) = countries::collect_ranges(&args.countries, args.include_ipv6)?;
        (list, ranges)
    };
    let country_entry_count = country_ranges.len();
    let (mut ranges, inline_ports) =
        collect_explicit_ranges_with_ports(&args.cidrs, args.file.as_deref())?;
    ranges.extend(country_ranges);
    let mut default_source: Option<&str> = None;
    if ranges.is_empty() {
        match args.preset {
            Preset::Google => {
                ranges = targets::google_v4_ranges().to_vec();
                default_source = Some("Google frontend IPv4 ranges (built-in)");
            }
            Preset::Cloudflare => {
                ranges = targets::cloudflare_v4_ranges().to_vec();
                default_source = Some("Cloudflare IPv4 ranges (built-in)");
            }
            Preset::Generic if config_profile.is_some() => {
                ranges = targets::cloudflare_v4_ranges().to_vec();
                default_source = Some("Cloudflare IPv4 ranges (built-in, used by --config)");
            }
            Preset::Generic => bail!(
                "no IPs or CIDRs given — use --country <CODE>, --cidr <IP/CIDR> or --file <FILE> (see --help for examples)"
            ),
        }
    }
    let ports_raw = if let Some(raw) = &args.ports {
        raw.clone()
    } else if !inline_ports.is_empty() {
        inline_ports
            .iter()
            .map(|port| port.to_string())
            .collect::<Vec<_>>()
            .join(",")
    } else if let Some(port) = config_profile.as_ref().and_then(|profile| profile.port) {
        port.to_string()
    } else {
        "443".to_string()
    };
    let ports = parse_ports(&ports_raw)?;
    let selection = select_ips(&ranges, args.limit, args.random)?;

    let ip_count = selection.ips.len();
    let total_targets = (ip_count as u64).saturating_mul(ports.len() as u64);

    let cfg = Arc::new(
        ProbeConfig::new(
            settings.mode,
            &settings.sni,
            settings.host.clone(),
            settings.path.clone(),
            settings.expect.clone(),
            Duration::from_millis(args.timeout_ms),
        )?
        .with_websocket(settings.mode == Mode::Http && settings.websocket),
    );

    println!("{}", "IP Scanner — clean / white IP finder".green().bold());
    println!("  preset   : {}", args.preset.as_str());
    if let Some(summary) = &settings.config_summary {
        println!("  config   : {}", summary);
    }
    if !country_list.is_empty() {
        println!(
            "  countries: {} -> {} {} entries (bundled RIR-delegated ranges, snapshot {})",
            country_list
                .iter()
                .map(|c| c.label())
                .collect::<Vec<_>>()
                .join(", "),
            commas(country_entry_count as u128),
            if args.include_ipv6 {
                "IPv4 + IPv6"
            } else {
                "IPv4"
            },
            countries::snapshot()
        );
    }
    if let Some(source) = default_source {
        println!("  source   : {}", source);
    }
    println!(
        "  probe    : mode={}  sni={}  host={}  path={}  expect={}{}",
        settings.mode.as_str(),
        settings.sni,
        settings.host,
        settings.path,
        settings
            .expect
            .as_deref()
            .map(|e| format!("'{}'", e))
            .unwrap_or_else(|| "(none: any HTTP 2xx/3xx)".to_string()),
        if settings.mode == Mode::Http && settings.websocket {
            "  upgrade=websocket (accepts 101)"
        } else {
            ""
        },
    );
    println!(
        "  ranges   : {} entries -> {} IPs available",
        commas(ranges.len() as u128),
        commas(selection.total_ips)
    );
    println!(
        "  targets  : {} IPs ({}) x {} port(s) [{}] = {} probes",
        commas(ip_count as u128),
        if args.random {
            "random sample"
        } else {
            "sequential"
        },
        ports.len(),
        ports
            .iter()
            .map(|p| p.to_string())
            .collect::<Vec<_>>()
            .join(","),
        commas(total_targets as u128),
    );
    println!(
        "  settings : concurrency={}  timeout={}ms",
        args.concurrency, args.timeout_ms
    );
    println!();

    let pb = if args.no_progress || total_targets == 0 {
        None
    } else {
        let pb = ProgressBar::new(total_targets);
        let style = ProgressStyle::with_template(
            "{spinner:.cyan} [{elapsed_precise}] [{bar:30.cyan/blue}] {pos}/{len} ({per_sec}, ETA {eta_precise}) {msg}",
        )
        .expect("valid progress template")
        .progress_chars("=>-");
        pb.set_style(style);
        pb.set_message("ok: 0");
        Some(pb)
    };

    let emit = |line: String| match &pb {
        Some(pb) => pb.suspend(|| println!("{}", line)),
        None => println!("{}", line),
    };

    let started = Instant::now();
    let mut ok_results: Vec<Record> = Vec::new();
    let mut fails = [0u64; 5]; // tcp, tls, http, status, expect
    let mut other_fails: u64 = 0;

    let ports_for_stream = ports.clone();
    let stream = stream::iter(selection.ips.into_iter().flat_map(move |ip| {
        let ports = ports_for_stream.clone();
        ports.into_iter().map(move |port| SocketAddr::new(ip, port))
    }))
    .map(|addr| {
        let cfg = Arc::clone(&cfg);
        async move { probe(addr.ip(), addr.port(), cfg).await }
    });

    let in_flight = stream.buffer_unordered(args.concurrency);
    tokio::pin!(in_flight);

    while let Some(rec) = in_flight.next().await {
        if let Some(pb) = &pb {
            pb.inc(1);
        }
        if rec.ok {
            emit(format!(
                "{} {}",
                "[OK]".green().bold(),
                describe_ok(&rec)
            ));
            ok_results.push(rec);
            if let Some(pb) = &pb {
                pb.set_message(format!("ok: {}", ok_results.len()));
            }
        } else {
            match rec.fail_stage() {
                "tcp" => fails[0] += 1,
                "tls" => fails[1] += 1,
                "http" => fails[2] += 1,
                "status" => fails[3] += 1,
                "expect" => fails[4] += 1,
                _ => other_fails += 1,
            }
            if args.verbose {
                emit(format!(
                    "{} {}  {}",
                    "[FAIL]".red().bold(),
                    rec.addr(),
                    rec.error.as_deref().unwrap_or("unknown error").dimmed()
                ));
            }
        }
    }
    if let Some(pb) = pb {
        pb.finish_and_clear();
    }

    let elapsed = started.elapsed();
    let failed = total_targets.saturating_sub(ok_results.len() as u64);
    println!();
    println!("{}", "Scan finished".green().bold());
    println!(
        "  probes   : {} scanned  |  {} ok  |  {} failed",
        commas(total_targets as u128),
        commas(ok_results.len() as u128),
        commas(failed as u128)
    );
    println!(
        "  failures : tcp={}  tls={}  http={}  status={}  expect={}{}",
        commas(fails[0] as u128),
        commas(fails[1] as u128),
        commas(fails[2] as u128),
        commas(fails[3] as u128),
        commas(fails[4] as u128),
        if other_fails > 0 {
            format!("  other={}", commas(other_fails as u128))
        } else {
            String::new()
        }
    );
    println!(
        "  elapsed  : {:.1}s  ({:.0} probes/s)",
        elapsed.as_secs_f64(),
        total_targets as f64 / elapsed.as_secs_f64().max(0.001)
    );

    ok_results.sort_by(|a, b| {
        a.latency_ms
            .partial_cmp(&b.latency_ms)
            .unwrap_or(std::cmp::Ordering::Equal)
    });

    if ok_results.is_empty() {
        println!("\n{}", "No working IPs found.".red().bold());
        println!(
            "Tips: try a different --preset / --sni, a longer --timeout-ms, more targets (--limit / --random), or check your network."
        );
    } else {
        println!(
            "\n{}",
            format!(
                "Working IPs, fastest first (showing up to {}):",
                TOP_SHOWN
            )
            .green()
            .bold()
        );
        println!(
            "  {:>3}  {:<39} {:>8} {:>7} {:>7} {:>7} {:>6}  {}",
            "#", "address", "total", "tcp", "tls", "http", "status", "info"
        );
        for (i, rec) in ok_results.iter().take(TOP_SHOWN).enumerate() {
            let mut info = String::new();
            if let Some(colo) = &rec.colo {
                info.push_str(&format!("colo={} ", colo));
            }
            if let Some(server) = &rec.server {
                info.push_str(&format!("server={}", server));
            }
            println!(
                "  {:>3}  {:<39} {:>8} {:>7} {:>7} {:>7} {:>6}  {}",
                i + 1,
                rec.addr(),
                fmt_ms_wide(rec.latency_ms),
                fmt_ms_wide(rec.tcp_ms),
                fmt_ms_wide(rec.tls_ms),
                fmt_ms_wide(rec.http_ms),
                rec.status
                    .map(|s| s.to_string())
                    .unwrap_or_else(|| "-".to_string()),
                info.trim_end()
            );
        }
        if ok_results.len() > TOP_SHOWN {
            println!(
                "  ... and {} more (save all of them with --output <file>)",
                commas((ok_results.len() - TOP_SHOWN) as u128)
            );
        }
    }

    if let Some(path) = &args.output {
        if let Some(parent) = path.parent() {
            if !parent.as_os_str().is_empty() {
                std::fs::create_dir_all(parent)
                    .with_context(|| format!("cannot create directory {}", parent.display()))?;
            }
        }
        let is_json = path
            .extension()
            .map(|e| e.to_string_lossy().to_ascii_lowercase() == "json")
            .unwrap_or(false);
        if is_json {
            let mut json =
                serde_json::to_string_pretty(&ok_results).context("cannot serialize results")?;
            json.push('\n');
            std::fs::write(path, json)
                .with_context(|| format!("cannot write {}", path.display()))?;
        } else {
            let mut text = String::new();
            for rec in &ok_results {
                text.push_str(&rec.addr());
                text.push('\n');
            }
            std::fs::write(path, text)
                .with_context(|| format!("cannot write {}", path.display()))?;
        }
        println!(
            "\n{} {} ({} working IP{}, fastest first)",
            "Saved:".green().bold(),
            path.display(),
            commas(ok_results.len() as u128),
            if ok_results.len() == 1 { "" } else { "s" }
        );
    }

    Ok(())
}

fn describe_ok(rec: &Record) -> String {
    let mut parts = vec![rec.addr()];
    if let Some(v) = rec.latency_ms {
        parts.push(format!("total={}", compact_ms(v)));
    }
    if let Some(v) = rec.tcp_ms {
        parts.push(format!("tcp={}", compact_ms(v)));
    }
    if let Some(v) = rec.tls_ms {
        parts.push(format!("tls={}", compact_ms(v)));
    }
    if let Some(v) = rec.http_ms {
        parts.push(format!("http={}", compact_ms(v)));
    }
    if let Some(status) = rec.status {
        parts.push(format!("status={}", status));
    }
    if let Some(colo) = &rec.colo {
        parts.push(format!("colo={}", colo));
    }
    if let Some(server) = &rec.server {
        parts.push(format!("server={}", server));
    }
    parts.join("  ")
}

fn compact_ms(v: f64) -> String {
    format!("{:.0}ms", v)
}

fn fmt_ms_wide(v: Option<f64>) -> String {
    match v {
        Some(ms) => format!("{:.0} ms", ms),
        None => "-".to_string(),
    }
}

/// Format an integer with thousands separators (e.g. 4919552 -> "4,919,552").
fn commas(n: u128) -> String {
    let digits = n.to_string();
    let mut out = String::with_capacity(digits.len() + digits.len() / 3);
    for (i, ch) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i) % 3 == 0 {
            out.push(',');
        }
        out.push(ch);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn formats_thousands() {
        assert_eq!(commas(0), "0");
        assert_eq!(commas(999), "999");
        assert_eq!(commas(1_000), "1,000");
        assert_eq!(commas(4_919_552), "4,919,552");
        assert_eq!(commas(u128::MAX), "340,282,366,920,938,463,463,374,607,431,768,211,455");
    }

    #[test]
    fn parses_country_options() {
        let args = Args::parse_from([
            "ip-scanner",
            "--country",
            "ir,de",
            "--country",
            "Iran",
            "--include-ipv6",
        ]);
        assert_eq!(args.countries, vec!["ir", "de", "Iran"]);
        assert!(args.include_ipv6);
        assert!(!args.list_countries);

        let args = Args::parse_from(["ip-scanner", "--list-countries"]);
        assert!(args.list_countries);
        assert!(args.countries.is_empty());
        assert_eq!(args.ports, None);
        assert_eq!(args.mode, None);
    }

    #[test]
    fn resolves_preset_defaults_and_overrides() {
        let base = Args::parse_from(["ip-scanner", "--cidr", "1.1.1.1"]);
        let s = resolve_settings(&base, None).unwrap();
        assert_eq!(s.sni, "www.cloudflare.com");
        assert_eq!(s.host, "www.cloudflare.com");
        assert_eq!(s.path, "/cdn-cgi/trace");
        assert_eq!(s.expect.as_deref(), Some("colo="));
        assert_eq!(s.mode, Mode::Http);
        assert!(!s.websocket);

        let args = Args::parse_from([
            "ip-scanner",
            "--cidr",
            "1.1.1.1",
            "--preset",
            "generic",
            "--sni",
            "example.com",
        ]);
        let s = resolve_settings(&args, None).unwrap();
        assert_eq!(s.sni, "example.com");
        assert_eq!(s.host, "example.com");
        assert_eq!(s.path, "/");
        assert_eq!(s.expect, None);

        let args = Args::parse_from([
            "ip-scanner",
            "--cidr",
            "1.1.1.1",
            "--sni",
            "vpn.example.com",
            "--expect",
            "",
        ]);
        let s = resolve_settings(&args, None).unwrap();
        assert_eq!(s.sni, "vpn.example.com");
        assert_eq!(s.host, "vpn.example.com");
        assert_eq!(s.path, "/cdn-cgi/trace"); // still from the cloudflare preset
        assert_eq!(s.expect, None); // explicitly disabled

        // --no-expect disables the expected-text check without needing an empty argument
        // (Windows PowerShell 5 drops empty-string arguments when calling native exes).
        let args = Args::parse_from([
            "ip-scanner",
            "--cidr",
            "1.1.1.1",
            "--sni",
            "vpn.example.com",
            "--no-expect",
        ]);
        let s = resolve_settings(&args, None).unwrap();
        assert_eq!(s.sni, "vpn.example.com");
        assert_eq!(s.expect, None);

        let args = Args::parse_from(["ip-scanner", "--cidr", "1.1.1.1", "--preset", "generic"]);
        assert!(resolve_settings(&args, None).is_err());

        let args = Args::parse_from(["ip-scanner", "--cidr", "1.1.1.1", "--path", "no-slash"]);
        assert!(resolve_settings(&args, None).is_err());
    }

    #[test]
    fn config_drives_probe_and_explicit_flags_override() {
        let link = "vless://id@worker.example.com:443?security=tls&type=ws&sni=worker.example.com&host=host.example.com&path=%2Fws";
        let profile = ConfigProfile::parse(link).unwrap();

        let args = Args::parse_from(["ip-scanner", "--config", link]);
        let s = resolve_settings(&args, Some(&profile)).unwrap();
        assert_eq!(s.sni, "worker.example.com");
        assert_eq!(s.host, "host.example.com");
        assert_eq!(s.path, "/ws");
        assert_eq!(s.expect, None); // config is not the Cloudflare trace probe
        assert_eq!(s.mode, Mode::Http);
        assert!(s.websocket);
        assert!(s.config_summary.as_deref().unwrap().contains("VLESS share link"));

        let args = Args::parse_from([
            "ip-scanner",
            "--config",
            link,
            "--sni",
            "override.example.com",
            "--mode",
            "tls",
            "--no-expect",
        ]);
        let s = resolve_settings(&args, Some(&profile)).unwrap();
        assert_eq!(s.sni, "override.example.com");
        assert_eq!(s.host, "host.example.com");
        assert_eq!(s.mode, Mode::Tls);
        assert!(!s.websocket);
    }

    #[test]
    fn reads_config_from_file_or_inline_text() {
        let inline = "vless://id@worker.example.com:443?security=tls&sni=worker.example.com#n";
        assert_eq!(read_config_input(inline).unwrap(), inline);

        let path = std::env::temp_dir().join("ip-scanner-config-test.txt");
        std::fs::write(&path, inline).unwrap();
        let read = read_config_input(path.to_str().unwrap()).unwrap();
        assert_eq!(read.trim(), inline);
        let _ = std::fs::remove_file(&path);

        assert!(read_config_input("   ").is_err());
    }
}
