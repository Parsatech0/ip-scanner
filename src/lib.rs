//! Shared scanning engine used by both the CLI (`ip-scanner`) and the desktop GUI.
//!
//! * [`input`] — parsing IPs / CIDRs / ports and selecting targets (sequential or random).
//! * [`countries`] — bundled per-country IPv4 / IPv6 ranges (offline RIR delegation data).
//! * [`probe`] — running real TCP / TLS / HTTP probes and recording results.

pub mod countries;
mod country_data;
pub mod input;
pub mod probe;
