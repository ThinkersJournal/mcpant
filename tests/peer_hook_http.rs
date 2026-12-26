//! `with_peer_hook` over `mount_http`: each session is a connection, so the hook runs once per session, after that
//! session's `notifications/initialized`.
#![cfg(feature = "http")]

use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use httpant::{Client, Server};
use mcpant::backend::{BackendServer, ToolBackend, ToolDefinition, ToolFailure, ToolReply};
use serde_json::{Value, json};

struct Nothing;

impl ToolBackend for Nothing {
    fn definitions(&self) -> Vec<ToolDefinition> {
        Vec::new()
    }
    async fn call(&self, name: &str, _args: Value) -> Result<ToolReply, ToolFailure> {
        Err(ToolFailure::unknown_tool(name))
    }
}

const ACCEPT: &str = "application/json, text/event-stream";

async fn open_session(client: &Client, url: &str) -> String {
    let init = json!({"jsonrpc":"2.0","id":1,"method":"initialize","params":{
        "protocolVersion":"2025-11-25","capabilities":{},"clientInfo":{"name":"t","version":"0"}}});
    let reply = client
        .post(url)
        .header("content-type", "application/json")
        .header("accept", ACCEPT)
        .body(init.to_string())
        .send()
        .await
        .expect("initialize");
    assert!(reply.status().is_success(), "{}", reply.status());
    reply.headers()["mcp-session-id"]
        .to_str()
        .expect("ascii")
        .to_owned()
}

async fn send_initialized(client: &Client, url: &str, session: &str) {
    let reply = client
        .post(url)
        .header("content-type", "application/json")
        .header("accept", ACCEPT)
        .header("mcp-session-id", session)
        .body(json!({"jsonrpc":"2.0","method":"notifications/initialized"}).to_string())
        .send()
        .await
        .expect("initialized");
    assert!(reply.status().is_success(), "{}", reply.status());
}

async fn wait_for(count: &AtomicUsize, n: usize) {
    for _ in 0..500 {
        if count.load(Ordering::SeqCst) >= n {
            return;
        }
        tokio::time::sleep(Duration::from_millis(10)).await;
    }
    panic!(
        "expected {n} hook call(s), have {}",
        count.load(Ordering::SeqCst)
    );
}

#[tokio::test]
async fn the_hook_runs_once_per_session_after_that_sessions_initialized() {
    let calls = Arc::new(AtomicUsize::new(0));
    let peers = Arc::new(Mutex::new(Vec::new()));
    let (c, p) = (Arc::clone(&calls), Arc::clone(&peers));
    let server = BackendServer::new(Nothing)
        .with_peer_hook(move |peer| {
            p.lock().unwrap().push(peer);
            c.fetch_add(1, Ordering::SeqCst);
        })
        .mount_http(Server::new(), "/mcp")
        .bind("127.0.0.1:0")
        .await
        .expect("bind");
    let url = format!("http://{}/mcp", server.addr());
    let client = Client::new();

    let a = open_session(&client, &url).await;
    tokio::time::sleep(Duration::from_millis(150)).await;
    assert_eq!(
        calls.load(Ordering::SeqCst),
        0,
        "before notifications/initialized"
    );
    send_initialized(&client, &url, &a).await;
    wait_for(&calls, 1).await;

    let b = open_session(&client, &url).await;
    tokio::time::sleep(Duration::from_millis(150)).await;
    assert_eq!(
        calls.load(Ordering::SeqCst),
        1,
        "a second session that is not initialized yet"
    );
    send_initialized(&client, &url, &b).await;
    wait_for(&calls, 2).await;
    tokio::time::sleep(Duration::from_millis(150)).await;
    assert_eq!(calls.load(Ordering::SeqCst), 2, "once per session");
    assert_eq!(peers.lock().unwrap().len(), 2);
    server.shutdown().await.expect("shutdown");
}
