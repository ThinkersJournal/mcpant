//! `BackendServer::mount_http` on a running HTTPAnt `Server`, called over a real socket by HTTPAnt's own `Client`.

#![cfg(feature = "http")]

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

#[tokio::test]
async fn a_mounted_backend_answers_initialize_over_http() {
    let server = BackendServer::new(Nothing)
        .with_server_info("echo-server", "9.9.9")
        .mount_http(Server::new(), "/mcp")
        .bind("127.0.0.1:0")
        .await
        .expect("bind");
    let init = json!({"jsonrpc":"2.0","id":1,"method":"initialize","params":{
        "protocolVersion":"2025-11-25","capabilities":{},"clientInfo":{"name":"t","version":"0"}}});
    let reply = Client::new()
        .post(format!("http://{}/mcp", server.addr()))
        .header("content-type", "application/json")
        .header("accept", "application/json, text/event-stream")
        .body(init.to_string())
        .send()
        .await
        .expect("send");
    let status = reply.status();
    let text = reply.text().await.expect("body");
    assert!(status.is_success(), "{status}: {text}");
    assert!(text.contains("echo-server"), "{text}");
}

async fn mounted() -> (httpant::RunningServer, String) {
    let server = BackendServer::new(Nothing)
        .mount_http(Server::new(), "/mcp")
        .bind("127.0.0.1:0")
        .await
        .expect("bind");
    let url = format!("http://{}/mcp", server.addr());
    (server, url)
}

const ACCEPT: &str = "application/json, text/event-stream";

fn initialize() -> String {
    json!({"jsonrpc":"2.0","id":1,"method":"initialize","params":{
        "protocolVersion":"2025-11-25","capabilities":{},"clientInfo":{"name":"t","version":"0"}}})
    .to_string()
}

#[tokio::test]
async fn a_tool_call_on_2026_07_28_reaches_the_backend_without_a_session() {
    let (_server, url) = mounted().await;
    let call = json!({"jsonrpc":"2.0","id":2,"method":"tools/call","params":{"name":"nope","arguments":{},"_meta":{
        "io.modelcontextprotocol/protocolVersion":"2026-07-28","io.modelcontextprotocol/clientCapabilities":{}}}});
    let reply = Client::new()
        .post(&url)
        .header("content-type", "application/json")
        .header("accept", ACCEPT)
        .header("mcp-protocol-version", "2026-07-28")
        .header("mcp-method", "tools/call")
        .header("mcp-name", "nope")
        .body(call.to_string())
        .send()
        .await
        .expect("send");
    let status = reply.status();
    let text = reply.text().await.expect("body");
    assert!(status.is_success(), "{status}: {text}");
    assert!(text.contains("unknown_tool"), "{text}");
}

#[tokio::test]
async fn a_legacy_session_can_open_its_stream_and_be_deleted() {
    let (_server, url) = mounted().await;
    let client = Client::new();
    let reply = client
        .post(&url)
        .header("content-type", "application/json")
        .header("accept", ACCEPT)
        .body(initialize())
        .send()
        .await
        .expect("initialize");
    let session = reply.headers()["mcp-session-id"]
        .to_str()
        .expect("ascii")
        .to_owned();
    let stream = client
        .get(&url)
        .header("accept", "text/event-stream")
        .header("mcp-session-id", session.as_str())
        .send()
        .await
        .expect("get");
    assert_eq!(stream.status().as_u16(), 200);
    drop(stream);
    let deleted = client
        .delete(&url)
        .header("mcp-session-id", session.as_str())
        .send()
        .await
        .expect("delete");
    assert!(deleted.status().is_success(), "{}", deleted.status());
    let after = client
        .post(&url)
        .header("content-type", "application/json")
        .header("accept", ACCEPT)
        .header("mcp-session-id", session.as_str())
        .body(json!({"jsonrpc":"2.0","id":3,"method":"tools/list"}).to_string())
        .send()
        .await
        .expect("list after delete");
    assert_eq!(after.status().as_u16(), 404);
}

#[tokio::test]
async fn a_foreign_host_header_is_refused() {
    let (_server, url) = mounted().await;
    let reply = Client::new()
        .post(&url)
        .header("host", "evil.example")
        .header("content-type", "application/json")
        .header("accept", ACCEPT)
        .body(initialize())
        .send()
        .await
        .expect("send");
    assert_eq!(reply.status().as_u16(), 403);
}
