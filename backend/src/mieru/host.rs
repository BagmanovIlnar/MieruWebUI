pub fn format_server_host(host: &str) -> String {
    let host = host.trim();
    if host.contains(':') && !host.starts_with('[') {
        format!("[{host}]")
    } else {
        host.to_string()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wraps_ipv6_in_brackets() {
        assert_eq!(format_server_host("2001:db8::1"), "[2001:db8::1]");
        assert_eq!(format_server_host("144.31.71.142"), "144.31.71.142");
        assert_eq!(format_server_host("[2001:db8::1]"), "[2001:db8::1]");
    }
}
