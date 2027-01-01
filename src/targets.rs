//! Built-in target ranges used by the Cloudflare and Google presets.
//!
//! Cloudflare ranges come from <https://www.cloudflare.com/ips-v4>. The Google ranges are
//! curated frontend prefixes that answered `www.google.com/generate_204` with HTTP 204 (derived
//! from Google public DNS answers for `www.google.com` and regional Google domains, snapshot
//! 2027-01-01). Google anycast frontends move over time; users can still scan broader ranges via
//! a custom list whenever needed.

use std::sync::OnceLock;

use crate::input::{parse_entries, IpRange};

/// Cloudflare's official IPv4 ranges.
pub const CLOUDFLARE_V4: &str = "\
173.245.48.0/20
103.21.244.0/22
103.22.200.0/22
103.31.4.0/22
141.101.64.0/18
108.162.192.0/18
190.93.240.0/20
188.114.96.0/20
197.234.240.0/22
198.41.128.0/17
162.158.0.0/15
104.16.0.0/13
104.24.0.0/14
172.64.0.0/13
131.0.72.0/22";

/// Curated Google frontend IPv4 ranges (all verified against `www.google.com/generate_204`).
pub const GOOGLE_V4: &str = "\
34.3.0.0/23
136.22.4.0/23
142.250.154.0/24
142.250.186.0/24
142.250.187.0/24
142.250.202.0/24
142.251.13.0/24
142.251.14.0/24
142.251.20.0/24
142.251.38.0/24
142.251.110.0/24
142.251.127.0/24
142.251.150.0/24
142.251.151.0/24
142.251.152.0/24
142.251.153.0/24
142.251.154.0/24
142.251.155.0/24
142.251.156.0/24
142.251.157.0/24
172.217.18.0/24
172.217.20.0/24
172.217.23.0/24
192.178.24.0/24
192.178.183.0/24
216.239.38.0/24";

static CLOUDFLARE_V4_RANGES: OnceLock<Vec<IpRange>> = OnceLock::new();
static GOOGLE_V4_RANGES: OnceLock<Vec<IpRange>> = OnceLock::new();

fn cached(cell: &'static OnceLock<Vec<IpRange>>, text: &str, label: &str) -> &'static [IpRange] {
    cell.get_or_init(|| parse_entries(text).expect(label)).as_slice()
}

/// Parsed Cloudflare IPv4 ranges.
pub fn cloudflare_v4_ranges() -> &'static [IpRange] {
    cached(
        &CLOUDFLARE_V4_RANGES,
        CLOUDFLARE_V4,
        "embedded Cloudflare IPv4 ranges must be valid",
    )
}

/// Parsed Google frontend IPv4 ranges.
pub fn google_v4_ranges() -> &'static [IpRange] {
    cached(
        &GOOGLE_V4_RANGES,
        GOOGLE_V4,
        "embedded Google IPv4 ranges must be valid",
    )
}

/// Total number of addresses covered by `ranges`.
pub fn total_ips(ranges: &[IpRange]) -> u128 {
    ranges.iter().map(|range| range.count()).sum()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builtin_ranges_parse_and_are_non_empty() {
        let cf = cloudflare_v4_ranges();
        assert_eq!(cf.len(), 15);
        assert!(total_ips(cf) > 1_500_000);

        let google = google_v4_ranges();
        assert!(google.len() >= 20);
        assert!(total_ips(google) >= 5_000);
    }
}
