//! Start order and shutdown (FR-001, FR-007, FR-008).
//!
//! Order: HTTP is bound first (a busy port fails before anything else
//! starts), stdio is spawned as a task, the GUI hook is called last, on the
//! calling thread and outside the runtime, because a real GUI blocks.

use crate::config::RunConfig;
use crate::error::StartError;
use crate::gui::{start_gui, GuiLauncher, GuiOutcome};
use crate::http::{start_mcp_http, HttpHandle};
use crate::stdio::start_mcp_stdio;
use std::future::Future;
use std::time::Duration;
use tokio::task::JoinHandle;
use tracing::{Instrument, Span};

/// Process exit codes (see the process contract).
pub const EXIT_OK: u8 = 0;
/// Runtime failure, for example the HTTP port is busy.
pub const EXIT_FAILURE: u8 = 1;
/// Unknown command-line argument.
pub const EXIT_USAGE: u8 = 2;

/// The transports that are running.
#[derive(Debug)]
pub struct Servers {
    /// The HTTP transport, when served.
    pub http: Option<HttpHandle>,
    /// The stdio transport task, when served; ends when stdin closes.
    pub stdio: Option<JoinHandle<Result<(), StartError>>>,
}

/// Bind HTTP, then spawn stdio. If HTTP fails, stdio is never started.
///
/// # Errors
/// Whatever [`start_mcp_http`] returns.
pub async fn start_servers(cfg: &RunConfig, span: &Span) -> Result<Servers, StartError> {
    let http = if cfg.serve_http {
        Some(start_mcp_http(cfg).await?)
    } else {
        None
    };
    let stdio = cfg.serve_stdio.then(|| {
        let cfg = cfg.clone();
        tokio::spawn(async move { start_mcp_stdio(&cfg).await }.instrument(span.clone()))
    });
    Ok(Servers { http, stdio })
}

/// Resolves on SIGINT or SIGTERM.
pub async fn stop_signal() {
    #[cfg(unix)]
    {
        use tokio::signal::unix::{signal, SignalKind};
        match signal(SignalKind::terminate()) {
            Ok(mut term) => {
                tokio::select! {
                    _ = tokio::signal::ctrl_c() => {}
                    _ = term.recv() => {}
                }
            }
            Err(err) => {
                tracing::warn!(error = %err, "cannot listen for SIGTERM");
                let _ = tokio::signal::ctrl_c().await;
            }
        }
    }
    #[cfg(not(unix))]
    {
        let _ = tokio::signal::ctrl_c().await;
    }
}

/// Run everything until `stop` resolves or stdio closes; returns the exit
/// code. `main` passes [`stop_signal`]; tests pass their own future.
pub fn run_with<F>(cfg: &RunConfig, span: &Span, gui: Option<&dyn GuiLauncher>, stop: F) -> u8
where
    F: Future<Output = ()>,
{
    let _entered = span.enter();
    let rt = match tokio::runtime::Runtime::new() {
        Ok(rt) => rt,
        Err(err) => {
            tracing::error!(error = %err, "cannot build the async runtime");
            return EXIT_FAILURE;
        }
    };
    let servers = match rt.block_on(start_servers(cfg, span)) {
        Ok(s) => s,
        Err(err) => {
            tracing::error!(error = %err, "start failed");
            return EXIT_FAILURE;
        }
    };
    let outcome = if cfg.start_gui {
        gui.map_or(GuiOutcome::Detached, start_gui)
    } else {
        GuiOutcome::Detached
    };
    let Servers { http, stdio } = servers;
    let code = rt.block_on(async {
        let stdio_done = async {
            match stdio {
                Some(task) => Some(task.await),
                None => std::future::pending().await,
            }
        };
        let code = if outcome == GuiOutcome::Closed {
            tracing::info!("GUI closed; stopping");
            EXIT_OK
        } else {
            tokio::select! {
            res = stdio_done => match res {
                Some(Ok(Ok(()))) => {
                    tracing::info!("stdio closed; stopping");
                    EXIT_OK
                }
                Some(Ok(Err(err))) => {
                    tracing::error!(error = %err, "stdio server failed");
                    EXIT_FAILURE
                }
                _ => {
                    tracing::error!("stdio task ended unexpectedly");
                    EXIT_FAILURE
                }
            },
            () = stop => {
                tracing::info!("stop signal; stopping");
                EXIT_OK
            }
            }
        };
        if let Some(h) = http {
            h.stop().await;
        }
        code
    });
    // A blocked stdin read must not delay exit.
    rt.shutdown_timeout(Duration::from_millis(200));
    code
}

/// Run until a stop signal or stdio closes. Used by `main`.
pub fn run(cfg: &RunConfig, span: &Span, gui: Option<&dyn GuiLauncher>) -> u8 {
    run_with(cfg, span, gui, stop_signal())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::gui::GuiError;
    use std::cell::Cell;
    use std::net::{SocketAddr, TcpListener, TcpStream};

    struct Probe {
        addr: SocketAddr,
        called: Cell<u32>,
        http_up: Cell<bool>,
        outcome: GuiOutcome,
    }
    impl GuiLauncher for Probe {
        fn start(&self) -> Result<GuiOutcome, GuiError> {
            self.called.set(self.called.get() + 1);
            self.http_up.set(TcpStream::connect(self.addr).is_ok());
            Ok(self.outcome)
        }
    }

    fn free_loopback_addr() -> SocketAddr {
        let l = TcpListener::bind("127.0.0.1:0").unwrap();
        l.local_addr().unwrap()
    }

    #[test]
    fn http_is_bound_before_the_gui_is_called() {
        let addr = free_loopback_addr();
        let cfg = RunConfig::default().with_http_addr(addr).without_stdio();
        let gui = Probe {
            addr,
            called: Cell::new(0),
            http_up: Cell::new(false),
            outcome: GuiOutcome::Detached,
        };
        let code = run_with(&cfg, &Span::none(), Some(&gui), std::future::ready(()));
        assert_eq!(code, EXIT_OK);
        assert_eq!(gui.called.get(), 1);
        assert!(
            gui.http_up.get(),
            "HTTP was not accepting when the GUI started"
        );
    }

    #[test]
    fn busy_port_fails_before_the_gui_is_called() {
        let taken = TcpListener::bind("127.0.0.1:0").unwrap();
        let addr = taken.local_addr().unwrap();
        let cfg = RunConfig::default().with_http_addr(addr).without_stdio();
        let gui = Probe {
            addr,
            called: Cell::new(0),
            http_up: Cell::new(false),
            outcome: GuiOutcome::Detached,
        };
        let code = run_with(&cfg, &Span::none(), Some(&gui), std::future::ready(()));
        assert_eq!(code, EXIT_FAILURE);
        assert_eq!(gui.called.get(), 0);
    }

    #[test]
    fn closed_gui_stops_the_run_even_if_nothing_else_stops() {
        let addr = free_loopback_addr();
        let cfg = RunConfig::default().with_http_addr(addr).without_stdio();
        let gui = Probe {
            addr,
            called: Cell::new(0),
            http_up: Cell::new(false),
            outcome: GuiOutcome::Closed,
        };
        let code = run_with(&cfg, &Span::none(), Some(&gui), std::future::pending());
        assert_eq!(code, EXIT_OK);
        assert_eq!(gui.called.get(), 1);
        assert!(TcpStream::connect(addr).is_err(), "HTTP must be stopped");
    }

    #[test]
    fn disabled_gui_is_not_called() {
        let addr = free_loopback_addr();
        let mut cfg = RunConfig::default().with_http_addr(addr).without_stdio();
        cfg.start_gui = false;
        let gui = Probe {
            addr,
            called: Cell::new(0),
            http_up: Cell::new(false),
            outcome: GuiOutcome::Closed,
        };
        let code = run_with(&cfg, &Span::none(), Some(&gui), std::future::ready(()));
        assert_eq!(code, EXIT_OK);
        assert_eq!(gui.called.get(), 0);
    }
}
