//! The SOCKS5 proxy setting.

/// The port a SOCKS5 proxy listens on when the setting names no port.
pub const DEFAULT_SOCKS_PORT: u16 = 1080;

/// Split the value of the proxy address setting into a host and a port.
///
/// The setting takes these forms:
///
/// - `host:port`, where the host is a name or an IPv4 address
/// - `[ipv6 address]:port`
/// - a bare host name or IPv4 address, which means the standard SOCKS port
///
/// An IPv6 address has to be in brackets, with or without a port. Without them
/// a port cannot be told from the last part of the address.
///
/// The error is a message meant for the user.
pub fn split_proxy_address(address: &str) -> Result<(String, u16), String> {
    use std::net::Ipv6Addr;

    const HELP: &str = "Write the proxy as host:port, for example 127.0.0.1:9050. \
                        An IPv6 address goes in brackets: [::1]:9050";

    let address = address.trim();

    if address.is_empty() {
        return Err("The proxy is enabled but has no address.".to_string());
    }

    if let Some(bracketed) = address.strip_prefix('[') {
        let Some((host, rest)) = bracketed.split_once(']') else {
            return Err(format!(
                "The IPv6 address is missing its closing bracket: {address}"
            ));
        };
        if host.parse::<Ipv6Addr>().is_err() {
            return Err(format!("This is not an IPv6 address: {host}"));
        }
        let port = match rest.strip_prefix(':') {
            Some(port) => port
                .parse()
                .map_err(|_| format!("This is not a port: {port}"))?,
            None if rest.is_empty() => DEFAULT_SOCKS_PORT,
            None => return Err(format!("Unexpected text after the IPv6 address: {rest}")),
        };
        return Ok((host.to_string(), port));
    }

    match address.rsplit_once(':') {
        // A single colon separates the host from the port.
        Some((host, port)) if !host.contains(':') => {
            if !is_host(host) {
                return Err(HELP.to_string());
            }
            let port = port
                .parse()
                .map_err(|_| format!("This is not a port: {port}"))?;
            Ok((host.to_string(), port))
        }
        // No port: a name or an IPv4 address.
        _ if is_host(address) => Ok((address.to_string(), DEFAULT_SOCKS_PORT)),
        _ => Err(HELP.to_string()),
    }
}

/// A host is a name or an IPv4 address: no port, no brackets, no whitespace.
fn is_host(host: &str) -> bool {
    !host.is_empty() && !host.contains([':', '[', ']']) && !host.chars().any(char::is_whitespace)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_split_proxy_address() {
        let cases = [
            ("127.0.0.1:9050", Some(("127.0.0.1", 9050))),
            ("localhost:9050", Some(("localhost", 9050))),
            ("  127.0.0.1:9050  ", Some(("127.0.0.1", 9050))),
            ("[::1]:9050", Some(("::1", 9050))),
            ("[2001:db8::1]:1080", Some(("2001:db8::1", 1080))),
            // A bare host means the standard SOCKS port
            ("127.0.0.1", Some(("127.0.0.1", 1080))),
            ("localhost", Some(("localhost", 1080))),
            ("[::1]", Some(("::1", 1080))),
            // Rejected
            ("", None),
            // Both are valid IPv6 addresses, but that is surely not what was meant
            ("::1:9050", None),
            ("::1", None),
            ("[::1", None),
            ("[not-ip]:9050", None),
            ("[::1]x", None),
            ("host:", None),
            ("host:port", None),
            (":9050", None),
            ("a b:9050", None),
        ];

        for (address, expected) in cases {
            let split = split_proxy_address(address);
            match expected {
                Some((host, port)) => assert_eq!(
                    split.unwrap(),
                    (host.to_string(), port),
                    "wrong result for {address:?}"
                ),
                None => assert!(split.is_err(), "{address:?} should be rejected"),
            }
        }
    }
}
