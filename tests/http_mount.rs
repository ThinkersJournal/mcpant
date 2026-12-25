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
