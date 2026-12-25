# `serve_http`: design note

**Is it covered by the board 473 deferral? No.** Option B, which CireSnave ruled for on 2026-11-20, is defined as:

> **B** only the shared host layer (tool registry, limits, truncation, namespacing, channel push, HTTP via HTTPAnt) over one pinned rmcp.

(Portfolio decision archive, not in this repository: `CIRESNAVE-DECIDED-ARCHIVE.md:8610`; the ruling is at line 8622.) What the ruling defers is the own protocol core (`docs/DESIGN.md` 4b). A client half is not in that list, and this note does not propose one.

Status: `mount_http` is built as proposed, behind the `http` feature. The sections below are the note as written before it, kept for the reasons.

## What exists

`tests/spike_httpant_server.rs` and `tests/channel_over_http.rs` mount rmcp's `StreamableHttpService` on a running HTTPAnt `Server` by hand. `tests/http_rate_limit.rs` puts a per-client limiter in front of it. Each repeats the same dozen lines of adapter code, and a backend author has to write them too.

## Proposal

An `http` feature (implies `backend`; adds `httpant` as an optional dependency) with one method:

```rust
impl<B: ToolBackend> BackendServer<B> {
    /// Add the MCP routes (POST, GET, DELETE) for this backend at `path`.
    pub fn mount_http(self, server: httpant::Server, path: &str) -> httpant::Server;
}
```

It returns the `Server`, so the host still owns binding, shutdown, TLS, limits and its other routes. The name `serve_http` is left for a one-call form on top of it, if a consumer asks.

Points to hold to:

- rmcp's Host/origin checks stay at their defaults, and the method takes no option that switches them off. A host that must widen them needs a second method taking rmcp's config.
- No authentication here. The rustdoc must say that a mount on a non-loopback address is open unless the host puts something in front of it.
- Sessions use rmcp's in-memory `LocalSessionManager`, so one process only.
- The `claude/channel` push needs a `Peer`, which `BackendServer` does not expose today. Out of scope here.

## First red test

`tests/http_mount.rs`, `a_mounted_backend_answers_initialize_over_http`:

```rust
#![cfg(feature = "backend")] // becomes `feature = "http"` once that feature exists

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
```

Against a stub that mounted nothing (`09e2999`) it failed by its own assertion, `404 Not Found`, and passed with the implementation (`eaaa45d`). The other three tests in `tests/http_mount.rs` were written after the code and then shown red by a deliberate break each. Those tests, in order: `tools/call` on 2026-07-28 with no session; GET and DELETE on a legacy session; a foreign `Host` header is refused.
