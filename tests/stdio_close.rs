//! `serve_io` (what `serve_stdio` runs) when the client closes its input, and replies with text and `structuredContent`.
#![cfg(feature = "backend")]

use std::time::Duration;

use mcpant::backend::{BackendServer, ToolBackend, ToolDefinition, ToolFailure, ToolReply, tool};
use serde_json::{Value, json};
use tokio::io::{AsyncReadExt, AsyncWriteExt, duplex};
use tokio::time::Instant;

struct Replies;

impl ToolBackend for Replies {
    fn definitions(&self) -> Vec<ToolDefinition> {
        vec![tool("say", "Say something", json!({"type":"object"}))]
    }

    async fn call(&self, name: &str, _arguments: Value) -> Result<ToolReply, ToolFailure> {
        match name {
            "data" => Ok(ToolReply::text("3 rows").with_structured(json!({"rows": 3}))),
            "broken" => Ok(ToolReply::error("file not found")),
            "slow" => {
                // longer than the 5 s rmcp waits for replies after the end of input
                tokio::time::sleep(Duration::from_secs(20)).await;
                Ok(ToolReply::text("done"))
            }
            "stuck" => std::future::pending().await,
            other => Err(ToolFailure::unknown_tool(other)),
        }
    }
}

fn initialize() -> Value {
    json!({"jsonrpc":"2.0","id":1,"method":"initialize","params":{
        "protocolVersion":"2025-11-25","capabilities":{},"clientInfo":{"name":"t","version":"0"}}})
}

fn call(id: u32, name: &str) -> Value {
    json!({"jsonrpc":"2.0","id":id,"method":"tools/call","params":{"name":name,"arguments":{}}})
}

/// Write `messages`, close the input at once, and return every line the server wrote before it returned `Ok`.
async fn run_then_close(messages: &[Value]) -> Vec<Value> {
    let (mut to_server, server_in) = duplex(1 << 16);
    let (server_out, mut from_server) = duplex(1 << 16);
    for m in messages {
        to_server
            .write_all(format!("{m}\n").as_bytes())
            .await
            .unwrap();
    }
    drop(to_server);
    BackendServer::new(Replies)
        .serve_io(server_in, server_out)
        .await
        .expect("a closed input is a normal end");
    let mut out = String::new();
    from_server.read_to_string(&mut out).await.unwrap();
    out.lines()
        .map(|l| serde_json::from_str(l).unwrap())
        .collect()
}

fn reply(lines: &[Value], id: u32) -> &Value {
    &lines
        .iter()
        .find(|l| l["id"] == id)
        .unwrap_or_else(|| panic!("no reply to request {id}: {lines:?}"))["result"]
}

#[tokio::test(start_paused = true)]
async fn input_closed_before_initialize_is_not_an_error() {
    assert!(run_then_close(&[]).await.is_empty());
}

#[tokio::test(start_paused = true)]
async fn prose_and_structured_content_reach_the_client() {
    let lines = run_then_close(&[initialize(), call(2, "data"), call(3, "broken")]).await;
    let data = reply(&lines, 2);
    assert_eq!(data["content"][0]["text"], "3 rows");
    assert_eq!(data["structuredContent"], json!({"rows": 3}));
    assert_eq!(data["isError"], false);
    let broken = reply(&lines, 3);
    assert_eq!(broken["content"][0]["text"], "file not found");
    assert_eq!(broken["isError"], true);
    assert!(broken.get("structuredContent").is_none());
}

#[tokio::test(start_paused = true)]
async fn a_call_still_running_when_the_input_closes_is_answered() {
    let lines = run_then_close(&[initialize(), call(2, "slow")]).await;
    assert_eq!(reply(&lines, 2)["content"][0]["text"], "done");
}

#[tokio::test(start_paused = true)]
async fn the_wait_after_close_is_capped() {
    let start = Instant::now();
    let lines = run_then_close(&[initialize(), call(2, "stuck")]).await;
    assert!(lines.iter().all(|l| l["id"] != 2));
    let waited = start.elapsed();
    assert!(waited >= Duration::from_secs(60), "{waited:?}");
    assert!(waited < Duration::from_secs(70), "{waited:?}");
}

#[tokio::test(start_paused = true)]
async fn a_request_answered_with_a_jsonrpc_error_is_not_waited_for() {
    let start = Instant::now();
    let unknown = json!({"jsonrpc":"2.0","id":2,"method":"no/such/method"});
    let lines = run_then_close(&[initialize(), unknown]).await;
    let answered = lines.iter().find(|l| l["id"] == 2).expect("an error reply");
    assert!(answered.get("error").is_some(), "{answered:?}");
    assert!(
        start.elapsed() < Duration::from_secs(10),
        "{:?}",
        start.elapsed()
    );
}

#[tokio::test(start_paused = true)]
async fn a_cancelled_call_is_not_waited_for() {
    let start = Instant::now();
    let cancel =
        json!({"jsonrpc":"2.0","method":"notifications/cancelled","params":{"requestId":2}});
    run_then_close(&[initialize(), call(2, "stuck"), cancel]).await;
    assert!(start.elapsed() < Duration::from_secs(10));
}
