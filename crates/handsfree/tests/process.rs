//! Launches the real `handsfree` binary. One test function, because the
//! default HTTP port is fixed and two tests must not use it at once. The fixed
//! port is a known limitation, to be revisited when the testing approach is
//! extended.
#![allow(clippy::unwrap_used, clippy::expect_used)]

use serde_json::Value;
use std::io::{BufRead, BufReader, Read, Write};
use std::net::{SocketAddr, TcpListener, TcpStream};
use std::process::{Child, Command, ExitStatus, Stdio};
use std::sync::mpsc::{channel, Receiver};
use std::thread;
use std::time::{Duration, Instant};

const ADDR: &str = "127.0.0.1:54321";
const LIST: &str = r#"{"jsonrpc":"2.0","id":1,"method":"tools/list","params":{}}"#;

struct Proc {
    child: Child,
    out: Receiver<String>,
    err: Receiver<String>,
}

impl Drop for Proc {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

fn lines<R: Read + Send + 'static>(r: R) -> Receiver<String> {
    let (tx, rx) = channel();
    thread::spawn(move || {
        for line in BufReader::new(r).lines().map_while(Result::ok) {
            if tx.send(line).is_err() {
                break;
            }
        }
    });
    rx
}

/// A settings file under the temp dir (GUI off); never the user's real file.
fn temp_cfg(content: Option<&str>) -> std::path::PathBuf {
    use std::sync::atomic::{AtomicU32, Ordering};
    static N: AtomicU32 = AtomicU32::new(0);
    let dir = std::env::temp_dir().join(format!(
        "hf-process-test-{}-{}",
        std::process::id(),
        N.fetch_add(1, Ordering::Relaxed)
    ));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("settings.toml");
    // The GUI is always off here: a developer machine must never open a window. stdio is off by
    // default while handsfree is developed, and this test is about stdio, so it is switched on
    // inside the file's own `[mcp]` table when it has one (a table cannot be opened twice).
    let extra = content.unwrap_or("");
    let extra = if extra.contains("[mcp]\n") {
        extra.replacen("[mcp]\n", "[mcp]\nstdio = true\n", 1)
    } else {
        format!("[mcp]\nstdio = true\n{extra}")
    };
    std::fs::write(&path, format!("[gui]\nenabled = false\n{extra}")).unwrap();
    path
}

fn spawn(args: &[&str]) -> Proc {
    spawn_cfg(args, &temp_cfg(None))
}

fn spawn_cfg(args: &[&str], cfg: &std::path::Path) -> Proc {
    let mut child = Command::new(env!("CARGO_BIN_EXE_handsfree"))
        .env("HANDSFREE_CONFIG", cfg)
        .args(args)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    let out = lines(child.stdout.take().unwrap());
    let err = lines(child.stderr.take().unwrap());
    Proc { child, out, err }
}

fn wait_exit(p: &mut Proc, secs: u64) -> ExitStatus {
    let end = Instant::now() + Duration::from_secs(secs);
    loop {
        if let Some(st) = p.child.try_wait().unwrap() {
            return st;
        }
        assert!(Instant::now() < end, "process did not exit in {secs}s");
        thread::sleep(Duration::from_millis(50));
    }
}

fn wait_http_up() {
    let addr: SocketAddr = ADDR.parse().unwrap();
    let end = Instant::now() + Duration::from_secs(10);
    while TcpStream::connect(addr).is_err() {
        assert!(Instant::now() < end, "HTTP never came up");
        thread::sleep(Duration::from_millis(50));
    }
}

fn http_post(body: &str) -> Value {
    let mut s = TcpStream::connect(ADDR).unwrap();
    let req = format!(
        "POST / HTTP/1.1\r\nHost: {ADDR}\r\nContent-Type: application/json\r\n\
         Accept: application/json, text/event-stream\r\nConnection: close\r\n\
         Content-Length: {}\r\n\r\n{body}",
        body.len()
    );
    s.write_all(req.as_bytes()).unwrap();
    let mut resp = String::new();
    s.read_to_string(&mut resp).unwrap();
    assert!(resp.starts_with("HTTP/1.1 200"), "{resp}");
    let body = resp.split("\r\n\r\n").nth(1).unwrap();
    serde_json::from_str(body).unwrap()
}

fn drain(rx: &Receiver<String>) -> Vec<String> {
    let mut v = Vec::new();
    while let Ok(l) = rx.recv_timeout(Duration::from_millis(300)) {
        v.push(l);
    }
    v
}

#[test]
fn handsfree_process_contract() {
    // 1. stdio and HTTP serve the same tools; stdout is protocol only; clean exit on EOF.
    let cfg = temp_cfg(None);
    let mut p = spawn_cfg(&[], &cfg);
    wait_http_up();
    let stdin = p.child.stdin.as_mut().unwrap();
    writeln!(stdin, "{LIST}").unwrap();
    stdin.flush().unwrap();
    let first = p
        .out
        .recv_timeout(Duration::from_secs(10))
        .expect("no stdio reply");
    let reply: Value = serde_json::from_str(&first).unwrap();
    assert_eq!(reply["id"], 1);
    let http_reply = http_post(LIST);
    // pmcp lists tools in no fixed order: compare by name.
    let by_name = |v: &Value| {
        let mut tools = v["result"]["tools"].as_array().cloned().unwrap_or_default();
        tools.sort_by_key(|t| t["name"].as_str().unwrap_or_default().to_string());
        tools
    };
    assert_eq!(by_name(&reply), by_name(&http_reply));
    assert!(reply["result"]["tools"]
        .as_array()
        .is_some_and(|t| !t.is_empty()));

    drop(p.child.stdin.take()); // EOF
    assert_eq!(wait_exit(&mut p, 10).code(), Some(0), "EOF must exit 0");
    let mut all = vec![first];
    all.extend(drain(&p.out));
    for l in &all {
        let v: Value = serde_json::from_str(l).unwrap_or_else(|_| panic!("stdout not JSON: {l}"));
        assert_eq!(v["jsonrpc"], "2.0", "stdout line is not JSON-RPC: {l}");
    }
    // 5. handsfree's own log lines carry the run id (pmcp's own lines may not).
    let errs = drain(&p.err);
    let own: Vec<&String> = errs.iter().filter(|l| l.contains("handsfree::")).collect();
    assert!(!own.is_empty(), "no handsfree log lines: {errs:?}");
    let id = own[0]
        .split("run_id=")
        .nth(1)
        .and_then(|r| r.split(['}', ' ']).next())
        .unwrap();
    assert!(!id.is_empty());
    for l in own {
        assert!(l.contains(&format!("run_id={id}")), "no run id: {l}");
    }

    // 1b. SIGTERM stops everything and frees the port.
    #[cfg(unix)]
    {
        let mut p = spawn(&[]);
        wait_http_up();
        let pid = p.child.id().to_string();
        assert!(Command::new("kill")
            .args(["-TERM", &pid])
            .status()
            .unwrap()
            .success());
        assert_eq!(wait_exit(&mut p, 10).code(), Some(0), "SIGTERM must exit 0");
        assert!(
            TcpStream::connect(ADDR).is_err(),
            "port still open after SIGTERM"
        );
    }

    // 3. Busy port: exit 1, message names the address.
    let taken = TcpListener::bind(ADDR);
    if let Ok(_taken) = taken {
        let mut p = spawn(&[]);
        assert_eq!(wait_exit(&mut p, 10).code(), Some(1));
        let errs = drain(&p.err).join("\n");
        assert!(errs.contains(ADDR), "{errs}");
    }

    // 4. Unknown argument: exit 2, message names it.
    let mut p = spawn(&["--nope"]);
    assert_eq!(wait_exit(&mut p, 10).code(), Some(2));
    assert!(drain(&p.err).join("\n").contains("--nope"));

    // 5. Settings: another port is honoured, on loopback.
    let free = TcpListener::bind("127.0.0.1:0")
        .unwrap()
        .local_addr()
        .unwrap();
    let cfg = temp_cfg(Some(&format!("[mcp.http]\nport = {}\n", free.port())));
    let mut p = spawn_cfg(&[], &cfg);
    let end = Instant::now() + Duration::from_secs(10);
    while TcpStream::connect(free).is_err() {
        assert!(Instant::now() < end, "HTTP never came up on {free}");
        thread::sleep(Duration::from_millis(50));
    }
    assert!(
        TcpStream::connect(ADDR).is_err(),
        "default port must not be used"
    );
    drop(p.child.stdin.take());
    assert_eq!(wait_exit(&mut p, 10).code(), Some(0));

    // 6. Settings: HTTP disabled means nothing listens on the default port.
    let cfg = temp_cfg(Some("[mcp.http]\nenabled = false\n"));
    let mut p = spawn_cfg(&[], &cfg);
    thread::sleep(Duration::from_millis(800));
    assert!(TcpStream::connect(ADDR).is_err());
    drop(p.child.stdin.take());
    assert_eq!(wait_exit(&mut p, 10).code(), Some(0));

    // 7. Settings: an unknown key and an invalid value exit 1 naming the cause.
    for (content, needle) in [
        ("[mcp]\nbogus = 1\n", "bogus"),
        ("[mcp.http]\nport = 0\n", "mcp.http.port"),
    ] {
        let mut p = spawn_cfg(&[], &temp_cfg(Some(content)));
        assert_eq!(wait_exit(&mut p, 10).code(), Some(1), "{content}");
        let errs = drain(&p.err).join("\n");
        assert!(errs.contains(needle), "{errs}");
    }
}
