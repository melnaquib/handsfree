//! The zbus client against a real (private) D-Bus session daemon, with a recording stand-in for the
//! GNOME extension. The daemon is started by each test; the tests print a note and pass when the
//! `dbus-daemon` program is missing. No display and no GNOME are needed.
#![allow(clippy::unwrap_used, clippy::expect_used)]

use handsfree::highlight::{
    HighlightError, Highlighter, Item, Overlay, Rect, WireItem, ZbusHighlighter, BUS_NAME,
    INTERFACE, OBJECT_PATH,
};
use std::io::{BufRead, BufReader};
use std::process::{Child, Command, Stdio};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

type Log = Arc<Mutex<Vec<String>>>;

/// A private session bus; killed when dropped.
struct Daemon {
    child: Child,
    address: String,
}

impl Daemon {
    fn start() -> Option<Self> {
        let mut child = Command::new("dbus-daemon")
            .args(["--session", "--nofork", "--print-address=1"])
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
            .ok()?;
        let mut line = String::new();
        BufReader::new(child.stdout.take()?)
            .read_line(&mut line)
            .ok()?;
        let address = line.trim().to_string();
        if address.is_empty() {
            let _ = child.kill();
            return None;
        }
        Some(Self { child, address })
    }

    fn client(&self) -> zbus::blocking::Connection {
        zbus::blocking::connection::Builder::address(self.address.as_str())
            .unwrap()
            .method_timeout(Duration::from_secs(2))
            .build()
            .unwrap()
    }
}

impl Drop for Daemon {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

/// Records what the extension would have received.
struct Extension {
    log: Log,
}

#[zbus::interface(name = "io.github.melnaquib.handsfree.Highlight")]
impl Extension {
    fn show(&self, items: Vec<WireItem>) {
        self.log.lock().unwrap().push(format!("Show {items:?}"));
    }

    fn hide(&self) {
        self.log.lock().unwrap().push("Hide".to_string());
    }

    fn set_style(&self, border: String, fill: String, thickness: i32, text: String, bg: String) {
        self.log.lock().unwrap().push(format!(
            "SetStyle {border} | {fill} | {thickness} | {text} | {bg}"
        ));
    }
}

/// Serve the stand-in extension on the daemon; keep the returned connection alive.
fn serve(daemon: &Daemon) -> (zbus::Connection, Log) {
    let log: Log = Arc::default();
    let conn = zbus::block_on(
        zbus::connection::Builder::address(daemon.address.as_str())
            .unwrap()
            .name(BUS_NAME)
            .unwrap()
            .serve_at(OBJECT_PATH, Extension { log: log.clone() })
            .unwrap()
            .build(),
    )
    .unwrap();
    (conn, log)
}

fn client(daemon: &Daemon) -> ZbusHighlighter {
    ZbusHighlighter::with_connection(daemon.client(), Some(BUS_NAME.to_string()))
}

fn style() -> hf_config::HighlightStyle {
    hf_config::Highlight::default().style()
}

fn item(x: i32, y: i32, w: i32, h: i32) -> Item {
    Item::new(Rect::new(x, y, w, h).unwrap())
}

/// Wait up to a few seconds for `log` to satisfy `done`.
fn wait_for(log: &Log, done: impl Fn(&[String]) -> bool) -> Vec<String> {
    let start = Instant::now();
    loop {
        let now = log.lock().unwrap().clone();
        if done(&now) || start.elapsed() > Duration::from_secs(5) {
            return now;
        }
        std::thread::sleep(Duration::from_millis(20));
    }
}

macro_rules! daemon_or_skip {
    () => {
        match Daemon::start() {
            Some(d) => d,
            None => {
                eprintln!("skipped: dbus-daemon is not available");
                return;
            }
        }
    };
}

#[test]
fn show_sends_the_style_then_the_items_with_the_documented_signature() {
    let daemon = daemon_or_skip!();
    let (_server, log) = serve(&daemon);
    let items = [
        item(10, -20, 300, 40)
            .with_title("Save")
            .with_descr("the Save button"),
        item(1, 2, 3, 4),
    ];
    client(&daemon)
        .show(&items, &style(), Duration::from_secs(30))
        .unwrap();
    let seen = log.lock().unwrap().clone();
    assert_eq!(seen.len(), 2, "{seen:?}");
    assert_eq!(
        seen[0],
        "SetStyle rgba(255, 106, 19, 1.000) | rgba(255, 106, 19, 0.188) | 3 | rgba(26, 26, 26, 1.000) | rgba(255, 106, 19, 0.949)"
    );
    assert_eq!(
        seen[1],
        "Show [((10, -20, 300, 40), \"Save\", \"the Save button\"), ((1, 2, 3, 4), \"\", \"\")]"
    );
}

#[test]
fn hide_is_sent_and_cancels_the_timer() {
    let daemon = daemon_or_skip!();
    let (_server, log) = serve(&daemon);
    let client = client(&daemon);
    client
        .show(&[item(0, 0, 5, 5)], &style(), Duration::from_millis(300))
        .unwrap();
    client.hide().unwrap();
    std::thread::sleep(Duration::from_millis(700));
    let seen = log.lock().unwrap().clone();
    let hides = seen.iter().filter(|l| *l == "Hide").count();
    assert_eq!(hides, 1, "the timer must not hide again: {seen:?}");
}

#[test]
fn the_items_hide_by_themselves_after_the_duration() {
    let daemon = daemon_or_skip!();
    let (_server, log) = serve(&daemon);
    client(&daemon)
        .show(&[item(0, 0, 5, 5)], &style(), Duration::from_millis(150))
        .unwrap();
    let seen = wait_for(&log, |l| l.last().is_some_and(|s| s == "Hide"));
    assert_eq!(seen.last().map(String::as_str), Some("Hide"), "{seen:?}");
}

#[test]
fn a_newer_call_cancels_the_older_timer() {
    let daemon = daemon_or_skip!();
    let (_server, log) = serve(&daemon);
    let client = client(&daemon);
    client
        .show(&[item(0, 0, 5, 5)], &style(), Duration::from_millis(250))
        .unwrap();
    client
        .show(&[item(9, 9, 5, 5)], &style(), Duration::from_secs(30))
        .unwrap();
    std::thread::sleep(Duration::from_millis(700));
    let seen = log.lock().unwrap().clone();
    assert!(!seen.iter().any(|l| l == "Hide"), "{seen:?}");
}

#[test]
fn a_missing_extension_is_unavailable_within_the_timeout_and_never_fails_overlay() {
    let daemon = daemon_or_skip!();
    // No server: nobody owns the name.
    let backend = client(&daemon);
    let start = Instant::now();
    let err = backend
        .show(&[item(0, 0, 5, 5)], &style(), Duration::from_secs(1))
        .unwrap_err();
    assert!(matches!(err, HighlightError::Unavailable(_)), "{err}");
    assert!(start.elapsed() < Duration::from_secs(3));

    let overlay = Overlay::new(Box::new(client(&daemon)), style());
    overlay.show(&[item(0, 0, 5, 5)], None).unwrap();
    overlay.hide().unwrap();
    assert_eq!(overlay.warnings(), 1);
}

#[test]
fn overlay_uses_the_default_duration_through_the_bus() {
    let daemon = daemon_or_skip!();
    let (_server, log) = serve(&daemon);
    let settings = hf_config::Highlight {
        default_duration_ms: 150,
        ..Default::default()
    };
    let overlay = Overlay::new(Box::new(client(&daemon)), settings.style());
    overlay.show(&[item(0, 0, 5, 5)], None).unwrap();
    let seen = wait_for(&log, |l| l.last().is_some_and(|s| s == "Hide"));
    assert_eq!(seen.last().map(String::as_str), Some("Hide"), "{seen:?}");
}

#[test]
fn the_interface_name_is_the_documented_one() {
    assert_eq!(INTERFACE, "io.github.melnaquib.handsfree.Highlight");
    assert_eq!(BUS_NAME, INTERFACE);
}
