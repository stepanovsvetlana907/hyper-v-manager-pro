//! Static build info for Hyper V Manager Pro.

pub const BUILD_VERSION: &str  = "v4.3.21";
pub const BUILD_CHANNEL: &str  = "stable";
pub const BUILD_COMMIT: &str   = "cb6715842431";
pub const BUILD_TIMESTAMP: u64 = 1796611973;

pub fn version_tuple() -> (u16, u16, u16) {
    let mut parts = BUILD_VERSION.trim_start_matches('v').split('.');
    let major = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let minor = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let patch = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    (major, minor, patch)
}

pub fn user_agent() -> String {
    format!("{}/{} ({})", "Hyper V Manager Pro", BUILD_VERSION, BUILD_CHANNEL)
}
