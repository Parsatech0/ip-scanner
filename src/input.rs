//! Parsing of IP / CIDR inputs, port lists and selection (sequential or random) of targets.

use anyhow::{bail, Context, Result};
use ipnet::IpNet;
use rand::rngs::StdRng;
use rand::seq::SliceRandom;
use rand::{Rng, SeedableRng};
use std::collections::HashSet;
use std::net::{IpAddr, Ipv4Addr, Ipv6Addr};
use std::path::Path;

/// Upper bound on how many IPs may be loaded into memory for a single scan.
pub const MAX_IPS_IN_MEMORY: usize = 1_000_000;
/// Number of IPs sampled when `--random` is used without `--limit`.
pub const DEFAULT_RANDOM_LIMIT: usize = 1_000;

/// Inclusive range of IP addresses. Both ends are valid unicast candidates and are scanned.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IpRange {
    V4 { start: u32, end: u32 },
    V6 { start: u128, end: u128 },
}

impl IpRange {
    fn from_v4(addr: Ipv4Addr, prefix: u8) -> Self {
        let start = u32::from(addr) & v4_mask(prefix);
        let size: u64 = 1u64 << (32 - prefix as u32); // prefix 0 => 2^32 (fits in u64)
        let end = (start as u64 + size - 1) as u32;
        IpRange::V4 { start, end }
    }

    fn from_v6(addr: Ipv6Addr, prefix: u8) -> Self {
        // prefix 0 is rejected while parsing, so 128 - prefix is in 1..=128 below.
        let start = u128::from(addr) & v6_mask(prefix);
        let end = if prefix == 0 {
            u128::MAX
        } else {
            start + (1u128 << (128 - prefix as u32)) - 1
        };
        IpRange::V6 { start, end }
    }

    /// Number of addresses in the range (exact for every supported range).
    pub fn count(&self) -> u128 {
        match *self {
            IpRange::V4 { start, end } => (end as u128) - (start as u128) + 1,
            IpRange::V6 { start, end } => (end - start) + 1,
        }
    }

    fn ip_at(&self, offset: u128) -> IpAddr {
        match *self {
            IpRange::V4 { start, .. } => {
                IpAddr::V4(Ipv4Addr::from((start as u64 + offset as u64) as u32))
            }
            IpRange::V6 { start, .. } => IpAddr::V6(Ipv6Addr::from(start + offset)),
        }
    }
}

fn v4_mask(prefix: u8) -> u32 {
    if prefix == 0 {
        0
    } else {
        u32::MAX << (32 - prefix)
    }
}

fn v6_mask(prefix: u8) -> u128 {
    if prefix == 0 {
        0
    } else {
        u128::MAX << (128 - prefix)
    }
}

fn parse_port_number(raw: &str) -> Result<u16> {
    let port: u16 = raw
        .trim()
        .parse()
        .with_context(|| format!("invalid port '{}'", raw.trim()))?;
    if port == 0 {
        bail!("port 0 is not valid");
    }
    Ok(port)
}

fn parse_cidr_or_ip(s: &str) -> Result<IpRange> {
    if s.contains('/') {
        let net: IpNet = s
            .parse()
            .with_context(|| format!("invalid CIDR '{}'", s))?;
        match net {
            IpNet::V4(n) => Ok(IpRange::from_v4(n.network(), n.prefix_len())),
            IpNet::V6(n) => {
                if n.prefix_len() == 0 {
                    bail!("IPv6 /0 is not supported (the whole IPv6 space cannot be enumerated)");
                }
                Ok(IpRange::from_v6(n.network(), n.prefix_len()))
            }
        }
    } else {
        let ip: IpAddr = s
            .parse()
            .with_context(|| format!("invalid IP address '{}'", s))?;
        Ok(match ip {
            IpAddr::V4(a) => IpRange::from_v4(a, 32),
            IpAddr::V6(a) => IpRange::from_v6(a, 128),
        })
    }
}

/// Parse one entry and an optional `:port` suffix. Accepts:
/// `1.2.3.4`, `1.2.3.4:8443`, `1.2.3.0/24`, `1.2.3.0/24:8443`, `2001:db8::1`,
/// `[2001:db8::1]:443` and `2001:db8::/126`. The port is returned separately so callers can
/// use inline ports from saved result lists (`ip:port`).
pub fn parse_entry_with_port(raw: &str) -> Result<(IpRange, Option<u16>)> {
    let s = raw.trim();
    if s.is_empty() {
        bail!("empty entry");
    }

    // Bracketed IPv6 with optional :port, e.g. [2001:db8::1]:443
    if let Some(rest) = s.strip_prefix('[') {
        let (addr, after) = rest
            .split_once(']')
            .with_context(|| format!("invalid IPv6 entry '{}' (missing ']')", s))?;
        let port = if after.is_empty() {
            None
        } else if let Some(raw_port) = after.strip_prefix(':') {
            Some(parse_port_number(raw_port)?)
        } else {
            bail!("invalid entry '{}' (expected [IPv6]:port)", s);
        };
        let ip: Ipv6Addr = addr
            .parse()
            .with_context(|| format!("invalid IP address '{}'", addr))?;
        return Ok((IpRange::from_v6(ip, 128), port));
    }

    // CIDR with optional :port, e.g. 104.16.0.0/24:8443 (never matches IPv6 CIDRs).
    if s.contains('/') {
        if let Some((cidr, raw_port)) = s.rsplit_once(':') {
            if !cidr.contains(':') {
                let port = parse_port_number(raw_port)?;
                return Ok((parse_cidr_or_ip(cidr)?, Some(port)));
            }
        }
        return Ok((parse_cidr_or_ip(s)?, None));
    }

    // Plain IPv4 with optional :port. Unbracketed IPv6 keeps all its colons.
    if s.contains(':') && !s.contains("::") {
        if let Some((host, raw_port)) = s.rsplit_once(':') {
            if host.parse::<Ipv4Addr>().is_ok() {
                let port = parse_port_number(raw_port)?;
                return Ok((parse_cidr_or_ip(host)?, Some(port)));
            }
        }
    }

    Ok((parse_cidr_or_ip(s)?, None))
}

/// Parse one entry: a single IPv4/IPv6 address or a CIDR block (e.g. `104.16.0.0/13`).
/// An optional `:port` suffix is accepted and ignored; use [`parse_entry_with_port`] to keep it.
pub fn parse_entry(raw: &str) -> Result<IpRange> {
    parse_entry_with_port(raw).map(|(range, _)| range)
}

fn push_unique_port(ports: &mut Vec<u16>, port: Option<u16>) {
    if let Some(port) = port {
        if !ports.contains(&port) {
            ports.push(port);
        }
    }
}

/// Gather all `--cidr` values and all entries from the `--file` (one per line, `#` comments)
/// including any inline `:port` suffixes, without requiring the result to be non-empty.
pub fn collect_explicit_ranges_with_ports(
    cidrs: &[String],
    file: Option<&Path>,
) -> Result<(Vec<IpRange>, Vec<u16>)> {
    let mut ranges = Vec::new();
    let mut ports = Vec::new();

    for cidr in cidrs {
        let (range, port) = parse_entry_with_port(cidr)
            .with_context(|| format!("--cidr '{}'", cidr))?;
        ranges.push(range);
        push_unique_port(&mut ports, port);
    }

    if let Some(path) = file {
        let text = std::fs::read_to_string(path)
            .with_context(|| format!("cannot read input file {}", path.display()))?;
        let text = text.strip_prefix('\u{feff}').unwrap_or(&text); // strip UTF-8 BOM if present
        for (idx, raw_line) in text.lines().enumerate() {
            let line = raw_line.split('#').next().unwrap_or("").trim();
            if line.is_empty() {
                continue;
            }
            let (range, port) = parse_entry_with_port(line)
                .with_context(|| format!("{}:{}", path.display(), idx + 1))?;
            ranges.push(range);
            push_unique_port(&mut ports, port);
        }
    }

    Ok((ranges, ports))
}

/// Gather all `--cidr` values and all entries from the `--file` (one per line, `#` comments)
/// without requiring the result to be non-empty. Inline `:port` suffixes are ignored.
pub fn collect_explicit_ranges(cidrs: &[String], file: Option<&Path>) -> Result<Vec<IpRange>> {
    collect_explicit_ranges_with_ports(cidrs, file).map(|(ranges, _)| ranges)
}

/// Gather all `--cidr` values and all entries from the `--file` (one per line, `#` comments).
pub fn collect_ranges(cidrs: &[String], file: Option<&Path>) -> Result<Vec<IpRange>> {
    let ranges = collect_explicit_ranges(cidrs, file)?;
    if ranges.is_empty() {
        bail!(
            "no IPs or CIDRs given — use --country <CODE>, --cidr <IP/CIDR> or --file <FILE> (see --help for examples)"
        );
    }
    Ok(ranges)
}

/// Parse free-form text containing IPs / CIDRs (with optional inline `:port` suffixes): one or
/// more per line, separated by whitespace, commas or semicolons. `#` starts a comment that runs
/// to the end of the line. A leading UTF-8 BOM is ignored. Returns the ranges plus the distinct
/// inline ports that were found (empty when the list has no `:port` entries).
pub fn parse_entries_with_ports(text: &str) -> Result<(Vec<IpRange>, Vec<u16>)> {
    let text = text.strip_prefix('\u{feff}').unwrap_or(text);
    let mut ranges = Vec::new();
    let mut ports = Vec::new();
    for (idx, raw_line) in text.lines().enumerate() {
        let line = raw_line.split('#').next().unwrap_or("");
        for token in line.split(|c: char| c.is_whitespace() || c == ',' || c == ';') {
            let token = token.trim();
            if token.is_empty() {
                continue;
            }
            let (range, port) = parse_entry_with_port(token)
                .with_context(|| format!("line {}: '{}'", idx + 1, token))?;
            ranges.push(range);
            push_unique_port(&mut ports, port);
        }
    }
    if ranges.is_empty() {
        bail!("no IPs or CIDRs given");
    }
    Ok((ranges, ports))
}

/// Parse free-form text containing IPs / CIDRs. Inline `:port` suffixes are accepted and ignored.
pub fn parse_entries(text: &str) -> Result<Vec<IpRange>> {
    parse_entries_with_ports(text).map(|(ranges, _)| ranges)
}

/// Parse a comma separated port list such as `443` or `443,2053,8443`.
pub fn parse_ports(raw: &str) -> Result<Vec<u16>> {
    let mut ports: Vec<u16> = Vec::new();
    for part in raw.split(',') {
        let part = part.trim();
        if part.is_empty() {
            continue;
        }
        let port: u16 = part
            .parse()
            .with_context(|| format!("invalid port '{}'", part))?;
        if port == 0 {
            bail!("port 0 is not valid");
        }
        if !ports.contains(&port) {
            ports.push(port);
        }
    }
    if ports.is_empty() {
        bail!("no ports given (use e.g. --ports 443 or --ports 443,2053,8443)");
    }
    Ok(ports)
}

/// The IP addresses chosen for one scan.
pub struct Selection {
    pub ips: Vec<IpAddr>,
    /// Total number of IPs across all input ranges (saturating at `u128::MAX`).
    pub total_ips: u128,
}

/// Pick the IPs to scan.
///
/// * `random == false`: first `limit` IPs in input order (all of them when `limit` is `None`).
/// * `random == true`: `limit` (default [`DEFAULT_RANDOM_LIMIT`]) distinct random IPs.
pub fn select_ips(ranges: &[IpRange], limit: Option<usize>, random: bool) -> Result<Selection> {
    let mut total: u128 = 0;
    for range in ranges {
        total = total.saturating_add(range.count());
    }
    if ranges.is_empty() || total == 0 {
        bail!("no IP addresses to scan");
    }

    let requested: u128 = if random {
        limit.unwrap_or(DEFAULT_RANDOM_LIMIT) as u128
    } else {
        limit.map(|n| n as u128).unwrap_or(total)
    };
    if requested == 0 {
        bail!("--limit must be at least 1");
    }
    let take = requested.min(total);
    if take > MAX_IPS_IN_MEMORY as u128 {
        bail!(
            "refusing to load {} IPs into memory (limit is {}); use --limit <N> (usually with --random) or scan smaller ranges",
            take,
            MAX_IPS_IN_MEMORY
        );
    }
    let n = take as usize;

    // When sampling a large fraction of a small-enough space, enumerating + shuffling is
    // faster and simpler than rejection sampling for distinct values.
    let dense_random =
        random && take < total && total <= MAX_IPS_IN_MEMORY as u128 && take * 2 >= total;

    let mut ips: Vec<IpAddr> = Vec::with_capacity(n);
    if dense_random {
        collect_sequential(ranges, total as usize, &mut ips);
        let mut rng = StdRng::from_entropy();
        ips.shuffle(&mut rng);
        ips.truncate(n);
    } else if random && take < total {
        let mut rng = StdRng::from_entropy();
        let mut seen: HashSet<IpAddr> = HashSet::with_capacity(n);
        while ips.len() < n {
            let ip = sample_ip(ranges, total, &mut rng);
            if seen.insert(ip) {
                ips.push(ip);
            }
        }
    } else {
        collect_sequential(ranges, n, &mut ips);
        if random && n > 1 {
            let mut rng = StdRng::from_entropy();
            ips.shuffle(&mut rng);
        }
    }

    Ok(Selection {
        ips,
        total_ips: total,
    })
}

fn collect_sequential(ranges: &[IpRange], max: usize, out: &mut Vec<IpAddr>) {
    'outer: for range in ranges {
        let count = range.count();
        let mut offset: u128 = 0;
        while offset < count {
            out.push(range.ip_at(offset));
            if out.len() >= max {
                break 'outer;
            }
            offset += 1;
        }
    }
}

fn sample_ip(ranges: &[IpRange], total: u128, rng: &mut StdRng) -> IpAddr {
    let mut pick = rng.gen_range(0..total);
    for range in ranges {
        let count = range.count();
        if pick < count {
            return range.ip_at(pick);
        }
        pick -= count;
    }
    // Unreachable in practice (if `total` saturated, the real sum is even larger).
    ranges.last().expect("ranges is not empty").ip_at(0)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ip(s: &str) -> IpAddr {
        s.parse().unwrap()
    }

    #[test]
    fn parses_single_ips_and_cidrs() {
        let r = parse_entry("104.16.5.7").unwrap();
        assert_eq!(r.count(), 1);
        assert_eq!(r.ip_at(0), ip("104.16.5.7"));

        let r = parse_entry("104.16.0.0/13").unwrap();
        assert_eq!(r.count(), 524_288);
        assert_eq!(r.ip_at(0), ip("104.16.0.0"));
        assert_eq!(r.ip_at(r.count() - 1), ip("104.23.255.255"));

        // host bits in the input are masked off
        let r = parse_entry("104.16.5.7/13").unwrap();
        assert_eq!(r.count(), 524_288);
        assert_eq!(r.ip_at(0), ip("104.16.0.0"));

        let r = parse_entry("0.0.0.0/0").unwrap();
        assert_eq!(r.count(), 1u128 << 32);
        assert_eq!(r.ip_at((1u128 << 32) - 1), ip("255.255.255.255"));

        let r = parse_entry("2001:db8::/126").unwrap();
        assert_eq!(r.count(), 4);
        assert_eq!(r.ip_at(3), ip("2001:db8::3"));

        let r = parse_entry("2001:db8::1").unwrap();
        assert_eq!(r.count(), 1);
        assert_eq!(r.ip_at(0), ip("2001:db8::1"));

        assert!(parse_entry("::/0").is_err());
        assert!(parse_entry("not-an-ip").is_err());
        assert!(parse_entry("1.2.3.4/33").is_err());
        assert!(parse_entry("").is_err());
    }

    #[test]
    fn parses_free_form_text() {
        let text = "\u{feff}# Cloudflare ranges\n104.16.0.0/24\n\n1.1.1.1, 8.8.8.8; 2001:db8::1 # inline comment\n2606:4700::/126\n";
        let ranges = parse_entries(text).unwrap();
        assert_eq!(ranges.len(), 5);
        let total: u128 = ranges.iter().map(|r| r.count()).sum();
        assert_eq!(total, 256 + 1 + 1 + 1 + 4);

        assert!(parse_entries("   \n# only comments\n").is_err());
        assert!(parse_entries("1.1.1.1\nnot-an-ip\n").is_err());
    }

    #[test]
    fn accepts_inline_ports_from_saved_lists() {
        let text = "104.16.1.1:8443\n1.1.1.1:443, 8.8.8.8:8443\n[2001:db8::1]:2053\n104.16.0.0/24:443\n";
        let (ranges, ports) = parse_entries_with_ports(text).unwrap();
        assert_eq!(ranges.len(), 5);
        assert_eq!(ports, vec![8443, 443, 2053]);
        assert_eq!(ranges[0].ip_at(0), ip("104.16.1.1"));
        assert_eq!(ranges[1].ip_at(0), ip("1.1.1.1"));
        assert_eq!(ranges[2].ip_at(0), ip("8.8.8.8"));
        assert_eq!(ranges[3].ip_at(0), ip("2001:db8::1"));
        assert_eq!(ranges[4].count(), 256);

        // parse_entry remains backwards compatible and plain IPv6 is not mistaken for host:port
        assert_eq!(parse_entry("104.16.1.1:8443").unwrap().ip_at(0), ip("104.16.1.1"));
        assert_eq!(parse_entry("2001:db8::1").unwrap().ip_at(0), ip("2001:db8::1"));
        assert!(parse_entry_with_port("1.2.3.4:0").is_err());
        assert!(parse_entry_with_port("1.2.3.4:notaport").is_err());
        assert!(parse_entry_with_port("[2001:db8::1]443").is_err());
    }

    #[test]
    fn parses_ports() {
        assert_eq!(parse_ports("443").unwrap(), vec![443]);
        assert_eq!(parse_ports("443, 2053 ,443").unwrap(), vec![443, 2053]);
        assert!(parse_ports("").is_err());
        assert!(parse_ports("0").is_err());
        assert!(parse_ports("70000").is_err());
        assert!(parse_ports("abc").is_err());
    }

    #[test]
    fn selects_sequentially_and_with_limit() {
        let ranges = vec![
            parse_entry("10.0.0.0/30").unwrap(),
            parse_entry("10.0.1.0/31").unwrap(),
        ];
        let sel = select_ips(&ranges, None, false).unwrap();
        assert_eq!(sel.total_ips, 6);
        let got: Vec<String> = sel.ips.iter().map(|i| i.to_string()).collect();
        assert_eq!(
            got,
            vec![
                "10.0.0.0", "10.0.0.1", "10.0.0.2", "10.0.0.3", "10.0.1.0", "10.0.1.1"
            ]
        );

        let sel = select_ips(&ranges, Some(3), false).unwrap();
        assert_eq!(sel.ips.len(), 3);
        assert_eq!(sel.ips[2], ip("10.0.0.2"));

        assert!(select_ips(&ranges, Some(0), false).is_err());
    }

    #[test]
    fn random_selection_is_distinct_and_bounded() {
        let ranges = vec![parse_entry("10.0.0.0/24").unwrap()];

        // sparse sample (rejection sampling path)
        let sel = select_ips(&ranges, Some(40), true).unwrap();
        assert_eq!(sel.ips.len(), 40);
        let unique: HashSet<IpAddr> = sel.ips.iter().copied().collect();
        assert_eq!(unique.len(), 40);
        for addr in &sel.ips {
            match addr {
                IpAddr::V4(v4) => {
                    assert_eq!(v4.octets()[0..3], [10, 0, 0]);
                }
                other => panic!("unexpected address {}", other),
            }
        }

        // dense sample (enumerate + shuffle path)
        let sel = select_ips(&ranges, Some(200), true).unwrap();
        assert_eq!(sel.ips.len(), 200);
        let unique: HashSet<IpAddr> = sel.ips.iter().copied().collect();
        assert_eq!(unique.len(), 200);

        // limit larger than the range falls back to every IP exactly once
        let sel = select_ips(&ranges, Some(1_000), true).unwrap();
        assert_eq!(sel.ips.len(), 256);
        let unique: HashSet<IpAddr> = sel.ips.iter().copied().collect();
        assert_eq!(unique.len(), 256);

        let sel = select_ips(&ranges, Some(1_000), false).unwrap();
        assert_eq!(sel.ips.len(), 256);

        // default random limit applies when --limit is omitted
        let big = vec![parse_entry("104.16.0.0/13").unwrap()];
        let sel = select_ips(&big, None, true).unwrap();
        assert_eq!(sel.ips.len(), DEFAULT_RANDOM_LIMIT);
        let unique: HashSet<IpAddr> = sel.ips.iter().copied().collect();
        assert_eq!(unique.len(), DEFAULT_RANDOM_LIMIT);
    }

    #[test]
    fn refuses_to_materialize_too_many_ips() {
        let big = vec![parse_entry("10.0.0.0/8").unwrap()];
        assert!(select_ips(&big, None, false).is_err());
        let sel = select_ips(&big, Some(1000), true).unwrap();
        assert_eq!(sel.ips.len(), 1000);
    }
}
