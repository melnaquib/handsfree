//! The single source of defaults for a run (FR-009).
//!
//! Nothing else in the crate may repeat these values. The settings ticket
//! (hf-coy.2) replaces this module with real settings.

use std::net::{IpAddr, Ipv4Addr, SocketAddr};

/// Default HTTP port, from the owner's draft settings.
pub const HTTP_PORT: u16 = 54321;
/// Default bind address: loopback only.
pub const HTTP_BIND: IpAddr = IpAddr::V4(Ipv4Addr::LOCALHOST);
/// Serve MCP over stdio.
pub const SERVE_STDIO: bool = true;
/// Serve MCP over HTTP.
pub const SERVE_HTTP: bool = true;
/// Call the GUI start hook.
pub const START_GUI: bool = true;

/// The default HTTP socket address.
#[must_use]
pub const fn http_addr() -> SocketAddr {
    SocketAddr::new(HTTP_BIND, HTTP_PORT)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn port_is_54321() {
        assert_eq!(HTTP_PORT, 54321);
    }

    #[test]
    fn bind_is_loopback() {
        assert_eq!(HTTP_BIND, IpAddr::V4(Ipv4Addr::new(127, 0, 0, 1)));
        assert!(http_addr().ip().is_loopback());
    }

    #[test]
    fn everything_runs_by_default() {
        let flags = [SERVE_STDIO, SERVE_HTTP, START_GUI];
        assert!(flags.iter().all(|f| *f));
    }
}
