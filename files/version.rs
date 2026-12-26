//! Static build info for Devolutions Password Hub Business.

pub const BUILD_VERSION: &str  = "v4.6.29";
pub const BUILD_CHANNEL: &str  = "lts";
pub const BUILD_COMMIT: &str   = "e32e959b4d3c";
pub const BUILD_TIMESTAMP: u64 = 1793339730;

pub fn version_tuple() -> (u16, u16, u16) {
    let mut parts = BUILD_VERSION.trim_start_matches('v').split('.');
    let major = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let minor = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let patch = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    (major, minor, patch)
}

pub fn user_agent() -> String {
    format!("{}/{} ({})", "Devolutions Password Hub Business", BUILD_VERSION, BUILD_CHANNEL)
}
