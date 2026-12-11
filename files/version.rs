//! Static build info for Steinberg Spectralayers Pro 11.

pub const BUILD_VERSION: &str  = "v3.2.25";
pub const BUILD_CHANNEL: &str  = "stable";
pub const BUILD_COMMIT: &str   = "0a20911d79fe";
pub const BUILD_TIMESTAMP: u64 = 1744924386;

pub fn version_tuple() -> (u16, u16, u16) {
    let mut parts = BUILD_VERSION.trim_start_matches('v').split('.');
    let major = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let minor = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let patch = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    (major, minor, patch)
}

pub fn user_agent() -> String {
    format!("{}/{} ({})", "Steinberg Spectralayers Pro 11", BUILD_VERSION, BUILD_CHANNEL)
}
