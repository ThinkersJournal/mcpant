//! What a client reads in the `initialize` result besides the tools: `instructions`, and a protocol-version cap.
#![cfg(feature = "backend")]

use mcpant::backend::{
    BackendServer, ProtocolVersion, ToolBackend, ToolDefinition, ToolFailure, ToolReply,
};
use serde_json::{Value, json};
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

/// The `result` of `initialize` when the client asks for `asked`.
async fn initialize_result(server: BackendServer<Nothing>, asked: &str) -> Value {
    let (mut to_server, server_in) = duplex(1 << 16);
    let (server_out, from_server) = duplex(1 << 16);
    let running = tokio::spawn(async move {
        let _ = server.serve_io(server_in, server_out).await;
    });
    let init = json!({"jsonrpc":"2.0","id":1,"method":"initialize","params":{
        "protocolVersion":asked,"capabilities":{},"clientInfo":{"name":"t","version":"0"}}});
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
    reply["result"].clone()
}

#[tokio::test]
async fn instructions_reach_the_client() {
    let r = initialize_result(
        BackendServer::new(Nothing).with_instructions("read me first"),
        "2025-11-25",
    )
    .await;
    assert_eq!(r["instructions"], "read me first");
}

#[tokio::test]
async fn without_a_cap_the_newer_version_the_client_asks_for_is_granted() {
    let r = initialize_result(BackendServer::new(Nothing), "2025-11-25").await;
    assert_eq!(r["protocolVersion"], "2025-11-25");
}

#[tokio::test]
async fn a_cap_answers_a_newer_request_with_the_cap() {
    let server = BackendServer::new(Nothing).with_protocol_cap(ProtocolVersion::V_2025_06_18);
    let r = initialize_result(server, "2025-11-25").await;
    assert_eq!(r["protocolVersion"], "2025-06-18");
}

#[tokio::test]
async fn a_cap_still_grants_an_older_version_at_or_below_it() {
    let server = BackendServer::new(Nothing).with_protocol_cap(ProtocolVersion::V_2025_06_18);
    let r = initialize_result(server, "2024-11-05").await;
    assert_eq!(r["protocolVersion"], "2024-11-05");
}
