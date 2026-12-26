//! `BackendServer::with_experimental_capability`: what the client reads in the `initialize` result.
#![cfg(feature = "backend")]

use mcpant::backend::{BackendServer, ToolBackend, ToolDefinition, ToolFailure, ToolReply};
use serde_json::{Map, Value, json};
use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader, duplex};

struct Nothing;

impl ToolBackend for Nothing {
    fn definitions(&self) -> Vec<ToolDefinition> {
        Vec::new()
    }
    async fn call(&self, name: &str, _args: Value) -> Result<ToolReply, ToolFailure> {
        Err(ToolFailure::unknown_tool(name))
    }
}

/// The `capabilities` object the server answers `initialize` with.
async fn capabilities_of(server: BackendServer<Nothing>) -> Value {
    let (mut to_server, server_in) = duplex(1 << 16);
    let (server_out, from_server) = duplex(1 << 16);
    let running = tokio::spawn(async move {
        let _ = server.serve_io(server_in, server_out).await;
    });
    let init = json!({"jsonrpc":"2.0","id":1,"method":"initialize","params":{
        "protocolVersion":"2025-11-25","capabilities":{},"clientInfo":{"name":"t","version":"0"}}});
    to_server
        .write_all(format!("{init}\n").as_bytes())
        .await
        .unwrap();
    let mut line = String::new();
    BufReader::new(from_server)
        .read_line(&mut line)
        .await
        .unwrap();
    drop(to_server);
    let _ = running.await;
    let reply: Value = serde_json::from_str(&line).unwrap();
    reply["result"]["capabilities"].clone()
}

fn object(v: Value) -> Map<String, Value> {
    let Value::Object(m) = v else {
        panic!("not an object")
    };
    m
}

#[tokio::test]
async fn a_declared_experimental_capability_is_in_the_initialize_result() {
    let caps = capabilities_of(
        BackendServer::new(Nothing).with_experimental_capability("claude/channel", Map::new()),
    )
    .await;
    assert_eq!(caps["experimental"]["claude/channel"], json!({}));
    assert!(caps["tools"].is_object(), "tools stays declared: {caps}");
}

#[tokio::test]
async fn the_value_and_several_keys_pass_through() {
    let caps = capabilities_of(
        BackendServer::new(Nothing)
            .with_experimental_capability("a/one", object(json!({"k": 1})))
            .with_experimental_capability("b/two", Map::new()),
    )
    .await;
    assert_eq!(caps["experimental"]["a/one"], json!({"k": 1}));
    assert_eq!(caps["experimental"]["b/two"], json!({}));
}

#[tokio::test]
async fn without_one_there_is_no_experimental_key() {
    let caps = capabilities_of(BackendServer::new(Nothing)).await;
    assert!(caps.get("experimental").is_none(), "{caps}");
    assert!(caps["tools"].is_object());
}
