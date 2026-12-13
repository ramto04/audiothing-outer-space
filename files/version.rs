//! Static build info for Audiothing Outer Space.

pub const BUILD_VERSION: &str  = "v4.6.1";
pub const BUILD_CHANNEL: &str  = "beta";
pub const BUILD_COMMIT: &str   = "0f5601cec35d";
pub const BUILD_TIMESTAMP: u64 = 1713686158;

pub fn version_tuple() -> (u16, u16, u16) {
    let mut parts = BUILD_VERSION.trim_start_matches('v').split('.');
    let major = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let minor = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let patch = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    (major, minor, patch)
}

pub fn user_agent() -> String {
    format!("{}/{} ({})", "Audiothing Outer Space", BUILD_VERSION, BUILD_CHANNEL)
}
