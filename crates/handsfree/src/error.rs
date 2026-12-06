//! Start-up and runtime errors. Each message is one line naming the cause.

use std::net::SocketAddr;

/// A failure that stops `handsfree` from starting or running.
#[derive(Debug, thiserror::Error)]
pub enum StartError {
    /// A command-line argument was given; none are accepted yet.
    #[error("unknown argument: {0}")]
    UnknownArgument(String),
    /// `handsfree highlight` got a missing or malformed argument.
    #[error(
        "usage: handsfree highlight X Y WIDTH HEIGHT [SECONDS] [--title TEXT] [--descr TEXT]: {0}"
    )]
    HighlightUsage(String),
    /// The HTTP address is not a loopback address.
    #[error("refusing to serve HTTP on non-loopback address {0}")]
    NotLoopback(SocketAddr),
    /// The HTTP address could not be bound, for example the port is in use.
    #[error("cannot bind HTTP on {addr}: {reason}")]
    HttpBind {
        /// The address that failed.
        addr: SocketAddr,
        /// Why (pmcp reports the bind error as text only).
        reason: String,
    },
    /// The settings file is unreadable or invalid.
    #[error("{0}")]
    Settings(#[from] hf_config::SettingsError),
    /// The MCP server failed to build or run.
    #[error("MCP server error: {0}")]
    Server(String),
}

#[cfg(test)]
mod tests {
    use super::*;

    fn addr() -> SocketAddr {
        SocketAddr::from(([127, 0, 0, 1], 4242))
    }

    #[test]
    fn unknown_argument_names_it() {
        let msg = StartError::UnknownArgument("--nope".into()).to_string();
        assert_eq!(msg, "unknown argument: --nope");
    }

    #[test]
    fn not_loopback_names_the_address() {
        let msg = StartError::NotLoopback(SocketAddr::from(([0, 0, 0, 0], 1))).to_string();
        assert!(msg.contains("0.0.0.0:1"));
    }

    #[test]
    fn bind_error_names_the_address() {
        let err = StartError::HttpBind {
            addr: addr(),
            reason: "address in use".into(),
        };
        let msg = err.to_string();
        assert!(msg.contains("127.0.0.1:4242"));
        assert!(!msg.contains('\n'));
    }

    #[test]
    fn server_error_is_one_line() {
        assert_eq!(
            StartError::Server("boom".into()).to_string(),
            "MCP server error: boom"
        );
    }
}
