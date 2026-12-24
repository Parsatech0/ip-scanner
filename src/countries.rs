//! Bundled country IP ranges.
//!
//! Every country / territory in [`all`] has its RIR-delegated IPv4 and IPv6 prefixes
//! embedded in the binary (see `data/countries/` and `scripts/update-country-ranges.py`),
//! so selecting a country works completely offline on every platform — CLI, desktop GUI
//! and Android. Data comes from [ipverse/country-ip-blocks](https://github.com/ipverse/country-ip-blocks)
//! (CC0-1.0), aggregated from the five Regional Internet Registry delegation files.

use anyhow::{bail, Context, Result};

use crate::country_data;
use crate::input::{parse_entries, IpRange};

/// One country / territory and its embedded delegated IP ranges.
#[derive(Debug, Clone, Copy)]
pub struct Country {
    /// ISO 3166-1 alpha-2 code, uppercase (e.g. `IR`).
    pub code: &'static str,
    /// English display name from the dataset (e.g. `Iran`).
    pub name: &'static str,
    /// Number of IPv4 prefixes in [`Self::ranges`].
    pub v4_prefixes: u32,
    /// Number of IPv6 prefixes in [`Self::ranges`].
    pub v6_prefixes: u32,
    /// Total number of addresses across all embedded prefixes (saturating at [`u128::MAX`]).
    pub total_ips: u128,
    /// Embedded range list (one CIDR per line, `#` comments ignored).
    pub(crate) data: &'static str,
}

impl Country {
    /// Number of CIDR prefixes embedded for this country (IPv4 + IPv6).
    pub fn prefix_count(&self) -> u32 {
        self.v4_prefixes + self.v6_prefixes
    }

    /// Human-readable label, e.g. `Iran (IR)`.
    pub fn label(&self) -> String {
        format!("{} ({})", self.name, self.code)
    }

    /// Parse every embedded prefix (IPv4 + IPv6) into IP ranges usable by the scanner.
    pub fn ranges(&self) -> Result<Vec<IpRange>> {
        let ranges = parse_entries(self.data)
            .with_context(|| format!("cannot parse bundled ranges for {}", self.label()))?;
        Ok(ranges)
    }

    /// Ranges to scan for this country: IPv4 prefixes only by default (IPv6 blocks are
    /// astronomically larger and would otherwise dominate random sampling), or IPv4 + IPv6
    /// when `include_ipv6` is set.
    pub fn ranges_for(&self, include_ipv6: bool) -> Result<Vec<IpRange>> {
        let mut ranges = self.ranges()?;
        if !include_ipv6 {
            ranges.retain(|range| matches!(range, IpRange::V4 { .. }));
        }
        Ok(ranges)
    }
}

/// Every bundled country / territory, sorted by name.
pub fn all() -> &'static [Country] {
    country_data::COUNTRIES
}

/// Date (UTC) of the bundled dataset snapshot, e.g. `2026-12-24`.
pub fn snapshot() -> &'static str {
    country_data::SNAPSHOT
}

fn normalized(value: &str) -> String {
    value
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .to_lowercase()
}

fn alias_code(query: &str) -> Option<&'static str> {
    match query {
        "usa" | "u.s.a." | "united states of america" | "america" => Some("US"),
        "uk" | "u.k." | "britain" | "great britain" => Some("GB"),
        "uae" | "u.a.e." => Some("AE"),
        "turkey" | "turkiye" | "türkiye" => Some("TR"),
        "czech republic" => Some("CZ"),
        "ivory coast" => Some("CI"),
        "holland" => Some("NL"),
        "burma" => Some("MM"),
        "swaziland" => Some("SZ"),
        "cape verde" => Some("CV"),
        "east timor" => Some("TL"),
        "vatican" | "holy see" => Some("VA"),
        _ => None,
    }
}

/// Find a country by ISO code (case-insensitive), English name (case-insensitive) or a
/// few common aliases (`USA`, `UK`, `UAE`, `Turkey`, ...).
pub fn lookup(query: &str) -> Result<&'static Country> {
    let raw = query.trim();
    if raw.is_empty() {
        bail!("empty country name or code");
    }
    let norm = normalized(raw);
    if let Some(code) = alias_code(&norm) {
        return all()
            .iter()
            .find(|c| c.code == code)
            .with_context(|| format!("bundled data is missing {}", code));
    }
    if let Some(country) = all()
        .iter()
        .find(|c| c.code.eq_ignore_ascii_case(&norm) || normalized(c.name) == norm)
    {
        return Ok(country);
    }
    bail!(
        "unknown country '{}' — use ISO codes or names like IR / Iran (run with --list-countries to see all {})",
        raw.trim(),
        all().len()
    )
}

/// Resolve a list of `--country` values (each may contain comma-separated codes/names)
/// into unique countries, preserving the first-seen order.
pub fn lookup_many(queries: &[String]) -> Result<Vec<&'static Country>> {
    let mut countries: Vec<&'static Country> = Vec::new();
    for raw in queries {
        for part in raw.split(',') {
            let part = part.trim();
            if part.is_empty() {
                continue;
            }
            let country = lookup(part)?;
            if !countries.iter().any(|c| c.code == country.code) {
                countries.push(country);
            }
        }
    }
    if countries.is_empty() {
        bail!("no countries given (use e.g. --country IR or --country ir,de)");
    }
    Ok(countries)
}

/// Resolve queries to countries and their combined embedded ranges (IPv4 by default;
/// pass `include_ipv6 = true` to add the IPv6 prefixes as well).
pub fn collect_ranges(
    queries: &[String],
    include_ipv6: bool,
) -> Result<(Vec<&'static Country>, Vec<IpRange>)> {
    let countries = lookup_many(queries)?;
    let mut ranges = Vec::new();
    for country in &countries {
        ranges.extend(country.ranges_for(include_ipv6)?);
    }
    Ok((countries, ranges))
}

/// Formatted table for `--list-countries`.
pub fn table() -> String {
    let countries = all();
    let name_width = countries
        .iter()
        .map(|c| c.name.chars().count())
        .max()
        .unwrap_or(4)
        .max(4);
    let mut out = String::new();
    out.push_str(&format!(
        "Supported countries ({} — bundled offline IPv4 + IPv6 RIR-delegated ranges,\n\
         ipverse/country-ip-blocks CC0-1.0, snapshot {}):\n\n",
        countries.len(),
        snapshot()
    ));
    out.push_str(&format!(
        "  {:<4}  {:<name_width$}  {:>6}  {:>6}\n",
        "CODE",
        "NAME",
        "IPv4",
        "IPv6",
        name_width = name_width
    ));
    for country in countries {
        out.push_str(&format!(
            "  {:<4}  {:<name_width$}  {:>6}  {:>6}\n",
            country.code,
            country.name,
            country.v4_prefixes,
            country.v6_prefixes,
            name_width = name_width
        ));
    }
    out.push_str(
        "\nUse --country <CODE|NAME> (repeatable or comma separated), e.g. --country IR or --country ir,de.\n\
         Country scans use IPv4 prefixes by default; add --include-ipv6 to include IPv6 prefixes too.\n",
    );
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::input::parse_entry;

    #[test]
    fn dataset_is_complete_and_sorted() {
        let countries = all();
        assert_eq!(countries.len(), 238);
        assert!(!snapshot().is_empty());
        for pair in countries.windows(2) {
            assert!(
                pair[0].name.to_lowercase() <= pair[1].name.to_lowercase(),
                "countries are not sorted: {} before {}",
                pair[0].name,
                pair[1].name
            );
        }
        for country in countries {
            assert!(!country.code.is_empty());
            assert!(country.v4_prefixes > 0, "{} has no IPv4 ranges", country.name);
            assert!(country.prefix_count() > 0, "{} has no ranges", country.name);
            assert!(country.total_ips > 0, "{} has no addresses", country.name);
        }
    }

    #[test]
    fn lookup_accepts_codes_names_and_aliases() {
        assert_eq!(lookup("ir").unwrap().code, "IR");
        assert_eq!(lookup(" IR ").unwrap().name, "Iran");
        assert_eq!(lookup("Iran").unwrap().code, "IR");
        assert_eq!(lookup("united states").unwrap().code, "US");
        assert_eq!(lookup("USA").unwrap().code, "US");
        assert_eq!(lookup("uk").unwrap().code, "GB");
        assert_eq!(lookup("UAE").unwrap().code, "AE");
        assert_eq!(lookup("Türkiye").unwrap().code, "TR");
        assert_eq!(lookup("turkey").unwrap().code, "TR");
        assert_eq!(lookup("Germany").unwrap().code, "DE");

        assert!(lookup("").is_err());
        assert!(lookup("atlantis").is_err());
        assert!(lookup("xx").is_err());
    }

    #[test]
    fn resolves_and_dedupes_country_lists() {
        let picked = lookup_many(&[
            "ir, DE".to_string(),
            "Iran".to_string(),
            "de".to_string(),
        ])
        .unwrap();
        let codes: Vec<&str> = picked.iter().map(|c| c.code).collect();
        assert_eq!(codes, vec!["IR", "DE"]);

        assert!(lookup_many(&[]).is_err());
        assert!(lookup_many(&[" , ".to_string()]).is_err());
        assert!(lookup_many(&["IR, nope".to_string()]).is_err());

        let (countries, ranges) = collect_ranges(&["IR,DE".to_string()], false).unwrap();
        assert_eq!(countries.len(), 2);
        assert_eq!(
            ranges.len(),
            (countries[0].v4_prefixes + countries[1].v4_prefixes) as usize
        );
        assert!(ranges.iter().all(|r| matches!(r, IpRange::V4 { .. })));

        let (countries, ranges) = collect_ranges(&["IR,DE".to_string()], true).unwrap();
        assert_eq!(countries.len(), 2);
        assert_eq!(
            ranges.len(),
            (countries[0].prefix_count() + countries[1].prefix_count()) as usize
        );
        assert!(ranges.iter().any(|r| matches!(r, IpRange::V6 { .. })));
    }

    #[test]
    fn embedded_ranges_match_reported_counts() {
        let ir = lookup("IR").unwrap();
        let ranges = ir.ranges().unwrap();
        assert_eq!(ranges.len(), ir.prefix_count() as usize);
        assert_eq!(ranges[0], parse_entry("2.57.3.0/24").unwrap());
        let total: u128 = ranges.iter().map(|r| r.count()).sum();
        assert_eq!(total, ir.total_ips);

        // Every bundled file must parse cleanly and agree with the generated table.
        for country in all() {
            let parsed = country.ranges().unwrap();
            assert_eq!(
                parsed.len(),
                country.prefix_count() as usize,
                "{} ({}) prefix count mismatch",
                country.name,
                country.code
            );
            let sum: u128 = parsed.iter().map(|r| r.count()).sum();
            assert_eq!(sum, country.total_ips, "{} total mismatch", country.code);

            let v4 = country.ranges_for(false).unwrap();
            assert_eq!(
                v4.len(),
                country.v4_prefixes as usize,
                "{} IPv4 prefix count mismatch",
                country.code
            );
            assert!(v4.iter().all(|r| matches!(r, IpRange::V4 { .. })));
        }
    }

    #[test]
    fn default_country_scan_samples_ipv4_only() {
        let ir = lookup("IR").unwrap();
        let ranges = ir.ranges_for(false).unwrap();
        let selection = crate::input::select_ips(&ranges, Some(200), true).unwrap();
        assert_eq!(selection.ips.len(), 200);
        assert!(selection
            .ips
            .iter()
            .all(|ip| matches!(ip, std::net::IpAddr::V4(_))));

        let sequential = crate::input::select_ips(&ranges, Some(10), false).unwrap();
        assert!(sequential
            .ips
            .iter()
            .all(|ip| matches!(ip, std::net::IpAddr::V4(_))));
        assert_eq!(sequential.ips[0].to_string(), "2.57.3.0");
    }

    #[test]
    fn formats_country_table() {
        let text = table();
        assert!(text.contains("CODE"));
        assert!(text.contains("Iran"));
        assert!(text.contains("IR"));
        assert!(text.contains("238"));
    }
}
