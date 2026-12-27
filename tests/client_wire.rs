//! `client::Client` against a `BackendServer` over a duplex pipe.
#![cfg(feature = "client")]

use mcpant::backend::{BackendServer, ToolBackend, ToolDefinition, ToolFailure, ToolReply};
use mcpant::client::{CallError, Client};
use serde_json::{Value, json};
use tokio::io::duplex;

struct Fixture;

impl ToolBackend for Fixture {
    fn definitions(&self) -> Vec<ToolDefinition> {
        vec![ToolDefinition::new(
            "echo",
            "Echo the text argument",
            std::sync::Arc::new(json!({"type":"object"}).as_object().unwrap().clone()),
        )]
    }
    async fn call(&self, name: &str, args: Value) -> Result<ToolReply, ToolFailure> {
        match name {
            "echo" => Ok(
                ToolReply::text(args["text"].as_str().unwrap_or("").to_owned())
                    .with_structured(json!({"n": 1})),
            ),
            "soft" => Ok(ToolReply::error("plain failure")),
            "hard" => Err(ToolFailure::bad_request("missing text")),
            other => Err(ToolFailure::unknown_tool(other)),
        }
    }
}

async fn connected() -> Client {
    let (c_to_s, s_in) = duplex(1 << 16);
    let (s_out, c_from_s) = duplex(1 << 16);
    tokio::spawn(async move {
        let _ = BackendServer::new(Fixture).serve_io(s_in, s_out).await;
    });
    Client::connect_io(c_from_s, c_to_s).await.expect("connect")
}

#[tokio::test]
async fn lists_the_servers_tools() {
    let client = connected().await;
    let tools = client.list_tools().await.expect("list");
    assert_eq!(tools.len(), 1);
    assert_eq!(tools[0].name, "echo");
    assert_eq!(
        tools[0].description.as_deref(),
        Some("Echo the text argument")
    );
}

#[tokio::test]
async fn a_call_returns_the_text_and_structured_content() {
    let client = connected().await;
    let reply = client
        .call("echo", json!({"text": "hi"}))
        .await
        .expect("call");
    assert_eq!(reply.text, "hi");
    assert_eq!(reply.structured, Some(json!({"n": 1})));
    assert!(!reply.is_error);
}

#[tokio::test]
async fn an_error_result_without_a_code_is_a_reply_marked_as_error() {
    let client = connected().await;
    let reply = client.call("soft", Value::Null).await.expect("call");
    assert!(reply.is_error);
    assert_eq!(reply.text, "plain failure");
}

#[tokio::test]
async fn a_coded_failure_comes_back_as_the_tool_failure() {
    let client = connected().await;
    let Err(CallError::Failed(f)) = client.call("hard", json!({})).await else {
        panic!("expected a coded failure")
    };
    assert_eq!(f, ToolFailure::bad_request("missing text"));
    let Err(CallError::Failed(u)) = client.call("nope", json!({})).await else {
        panic!("expected a coded failure")
    };
    assert_eq!(u.code, "unknown_tool");
}

#[tokio::test]
async fn closing_the_client_ends_the_servers_session() {
    let (c_to_s, s_in) = duplex(1 << 16);
    let (s_out, c_from_s) = duplex(1 << 16);
    let server =
        tokio::spawn(async move { BackendServer::new(Fixture).serve_io(s_in, s_out).await });
    let client = Client::connect_io(c_from_s, c_to_s).await.expect("connect");
    client.close().await;
    let ended = tokio::time::timeout(std::time::Duration::from_secs(5), server).await;
    assert!(
        ended.is_ok(),
        "the server was still serving 5 s after close"
    );
}
