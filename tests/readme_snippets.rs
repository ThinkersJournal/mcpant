//! The README's code snippets, compiled and run, so they cannot drift from the API. Keep in step with README.md.
#![cfg(all(
    feature = "backend",
    feature = "truncate",
    feature = "limits",
    feature = "namespace",
    feature = "http",
    feature = "channel"
))]

use mcpant::backend::{BackendServer, ToolBackend, ToolDefinition, ToolFailure, ToolReply};
use serde_json::Value;

struct Greeter;

impl ToolBackend for Greeter {
    fn definitions(&self) -> Vec<ToolDefinition> {
        Vec::new()
    }
    async fn call(&self, name: &str, _args: Value) -> Result<ToolReply, ToolFailure> {
        Err(ToolFailure::unknown_tool(name))
    }
}

#[test]
fn truncate_snippet() {
    use mcpant::truncate::{Truncated, estimate_tokens, fit_reported, within_budget_reported};
    use serde_json::{Value, json};

    let t: Truncated<&str> = fit_reported("a long answer...", 4096);
    let rows: Vec<Value> = vec![json!({"id": 1}), json!({"id": 2})];
    let r: Truncated<Vec<Value>> = within_budget_reported(rows, 4096);
    println!("{} {} {}", t.kept, r.kept.len(), r.truncated);
    let tokens: usize = estimate_tokens(4096);
    assert_eq!(tokens, 1024);
    assert!(!t.truncated && !r.truncated);

    let r = fit_reported("a long answer...", 4096);
    let reply = if r.truncated {
        ToolReply::text(format!("{}\n[truncated: ask for a narrower query]", r.kept))
    } else {
        ToolReply::text(r.kept)
    };
    assert_eq!(reply, ToolReply::text("a long answer..."));
}

#[test]
fn limits_snippet() {
    use mcpant::limits::{Limited, Limits};
    use std::time::Duration;

    let limits = Limits {
        call_timeout: Some(Duration::from_secs(30)),
        max_concurrent: Some(8),
    };
    let _server = BackendServer::new(Limited::new(Greeter, limits));
}

#[test]
fn namespace_snippet() {
    use mcpant::namespace::{Table, qualify, split};

    assert_eq!(qualify("files", "read").as_deref(), Some("files__read"));
    assert_eq!(split("files__read"), Some(("files", "read")));
    let mut table = Table::new();
    let offered: String = table
        .register("files", "read")
        .expect("usable and not taken");
    assert_eq!(table.resolve(&offered), Some(("files", "read")));
    assert!(table.register("files", "read").is_err());
}

#[tokio::test]
async fn http_snippet() -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    use httpant::Server;

    let server = BackendServer::new(Greeter)
        .mount_http(Server::new(), "/mcp")
        .bind("127.0.0.1:0")
        .await?;
    println!("MCP at http://{}/mcp", server.addr());
    server.shutdown().await?;
    Ok(())
}

#[allow(dead_code)]
async fn channel_snippet() -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    use mcpant::channel;
    use rmcp::{RoleServer, service::Peer};
    use std::sync::{Arc, Mutex};

    let slot: Arc<Mutex<Option<Peer<RoleServer>>>> = Arc::default();
    let keep = Arc::clone(&slot);
    let (key, value) = channel::capability();
    let server = BackendServer::new(Greeter)
        .with_experimental_capability(key, value)
        .with_peer_hook(move |peer| *keep.lock().unwrap() = Some(peer))
        .with_instructions("read me")
        .with_protocol_cap(mcpant::backend::ProtocolVersion::V_2025_06_18);
    let _ = server;
    let peer = slot
        .lock()
        .unwrap()
        .clone()
        .expect("a client has initialised");
    channel::notify(&peer, "pm", "build finished", &[("room", "ci")]).await?;
    Ok(())
}
