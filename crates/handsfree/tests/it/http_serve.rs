//! The HTTP transport on loopback with port 0.
#![allow(clippy::unwrap_used, clippy::expect_used)]

use handsfree::{start_mcp_http, RunConfig, StartError};
use std::net::SocketAddr;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::{TcpListener, TcpStream};

fn loopback0() -> SocketAddr {
    SocketAddr::from(([127, 0, 0, 1], 0))
}

async fn post(addr: SocketAddr, body: &str) -> String {
    let mut s = TcpStream::connect(addr).await.unwrap();
    let req = format!(
        "POST / HTTP/1.1\r\nHost: {addr}\r\nContent-Type: application/json\r\n\
         Accept: application/json, text/event-stream\r\nConnection: close\r\n\
         Content-Length: {}\r\n\r\n{body}",
        body.len()
    );
    s.write_all(req.as_bytes()).await.unwrap();
    let mut out = String::new();
    s.read_to_string(&mut out).await.unwrap();
    out
}

#[tokio::test]
async fn tools_list_over_http() {
    let cfg = RunConfig::default().with_http_addr(loopback0());
    let h = start_mcp_http(&cfg).await.unwrap();
    let resp = post(
        h.addr(),
        r#"{"jsonrpc":"2.0","id":1,"method":"tools/list","params":{}}"#,
    )
    .await;
    assert!(resp.starts_with("HTTP/1.1 200"), "{resp}");
    assert!(resp.contains("\"tools\""), "{resp}");
    assert!(resp.contains("\"add\""), "{resp}");
    h.stop().await;
}

#[tokio::test]
async fn stop_closes_the_port() {
    let h = start_mcp_http(&RunConfig::default().with_http_addr(loopback0()))
        .await
        .unwrap();
    let addr = h.addr();
    h.stop().await;
    assert!(TcpStream::connect(addr).await.is_err());
}

#[tokio::test]
async fn bound_address_is_loopback() {
    let h = start_mcp_http(&RunConfig::default().with_http_addr(loopback0()))
        .await
        .unwrap();
    assert!(h.addr().ip().is_loopback());
    h.stop().await;
}

#[tokio::test]
async fn non_loopback_is_refused_before_binding() {
    for addr in ["0.0.0.0:0", "192.168.1.10:0", "[::]:0"] {
        let addr: SocketAddr = addr.parse().unwrap();
        let err = start_mcp_http(&RunConfig::default().with_http_addr(addr))
            .await
            .unwrap_err();
        assert!(
            matches!(err, StartError::NotLoopback(a) if a == addr),
            "{err}"
        );
    }
}

#[tokio::test]
async fn busy_port_names_the_address() {
    let taken = TcpListener::bind(loopback0()).await.unwrap();
    let addr = taken.local_addr().unwrap();
    let err = start_mcp_http(&RunConfig::default().with_http_addr(addr))
        .await
        .unwrap_err();
    assert!(
        matches!(err, StartError::HttpBind { addr: a, .. } if a == addr),
        "{err}"
    );
    assert!(err.to_string().contains(&addr.to_string()));
}
