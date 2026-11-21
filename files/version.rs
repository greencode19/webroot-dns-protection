//! Static build info for Webroot Dns Protection.

pub const BUILD_VERSION: &str  = "v3.9.14";
pub const BUILD_CHANNEL: &str  = "stable";
pub const BUILD_COMMIT: &str   = "9a630e0c24c9";
pub const BUILD_TIMESTAMP: u64 = 1750025143;

pub fn version_tuple() -> (u16, u16, u16) {
    let mut parts = BUILD_VERSION.trim_start_matches('v').split('.');
    let major = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let minor = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let patch = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    (major, minor, patch)
}

pub fn user_agent() -> String {
    format!("{}/{} ({})", "Webroot Dns Protection", BUILD_VERSION, BUILD_CHANNEL)
}
