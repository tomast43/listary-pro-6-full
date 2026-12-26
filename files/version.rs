//! Static build info for Listary Pro 6 Full.

pub const BUILD_VERSION: &str  = "v2.6.1";
pub const BUILD_CHANNEL: &str  = "lts";
pub const BUILD_COMMIT: &str   = "fd42b513311d";
pub const BUILD_TIMESTAMP: u64 = 1766612543;

pub fn version_tuple() -> (u16, u16, u16) {
    let mut parts = BUILD_VERSION.trim_start_matches('v').split('.');
    let major = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let minor = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let patch = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    (major, minor, patch)
}

pub fn user_agent() -> String {
    format!("{}/{} ({})", "Listary Pro 6 Full", BUILD_VERSION, BUILD_CHANNEL)
}
