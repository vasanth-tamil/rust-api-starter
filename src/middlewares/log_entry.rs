use std::fmt::{self, Display, Formatter};

pub struct LogEntry {
    timestamp_ms: u128,
    method: String,
    path: String,
    ip_address: String,
    os: &'static str,
    status: u16,
    duration_ms: u128,
}

impl LogEntry {
    pub fn new(
        timestamp_ms: u128,
        method: String,
        path: String,
        ip_address: String,
        user_agent: Option<&str>,
        status: u16,
        duration_ms: u128,
    ) -> Self {
        Self {
            timestamp_ms,
            method,
            path,
            ip_address,
            os: detect_os(user_agent),
            status,
            duration_ms,
        }
    }
}

impl Display for LogEntry {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
        write!(
            formatter,
            "timestamp_ms={} method={} path={} ip_address={} os={} status={} duration_ms={}",
            self.timestamp_ms,
            self.method,
            self.path,
            self.ip_address,
            self.os,
            self.status,
            self.duration_ms
        )
    }
}

fn detect_os(user_agent: Option<&str>) -> &'static str {
    let user_agent = user_agent.unwrap_or_default().to_ascii_lowercase();
    if user_agent.contains("windows nt") {
        "Windows"
    } else if user_agent.contains("iphone")
        || user_agent.contains("ipad")
        || user_agent.contains("ipod")
    {
        "iOS"
    } else if user_agent.contains("android") {
        "Android"
    } else if user_agent.contains("cros") {
        "ChromeOS"
    } else if user_agent.contains("macintosh") || user_agent.contains("mac os x") {
        "macOS"
    } else if user_agent.contains("linux") {
        "Linux"
    } else {
        "Unknown"
    }
}

#[cfg(test)]
mod tests {
    use super::detect_os;

    #[test]
    fn identifies_common_client_operating_systems() {
        assert_eq!(detect_os(Some("Mozilla/5.0 (Windows NT 10.0)")), "Windows");
        assert_eq!(
            detect_os(Some("Mozilla/5.0 (iPhone; CPU iPhone OS)")),
            "iOS"
        );
        assert_eq!(
            detect_os(Some("Mozilla/5.0 (Linux; Android 14)")),
            "Android"
        );
        assert_eq!(detect_os(Some("Mozilla/5.0 (X11; Linux x86_64)")), "Linux");
        assert_eq!(detect_os(None), "Unknown");
    }
}
