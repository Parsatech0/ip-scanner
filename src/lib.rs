//! Shared scanning engine used by both the CLI (`ip-scanner`) and the desktop GUI.
//!
//! * [`input`] — parsing IPs / CIDRs / ports and selecting targets (sequential or random).
//! * [`probe`] — running real TCP / TLS / HTTP probes and recording results.

pub mod input;
pub mod probe;
