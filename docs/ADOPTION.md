# What three current rmcp users would need from mcpant

Read 2026-12-26 at each repository's `origin/main`, by `git grep` and `git show` (no checkout touched, no change to those
repositories). Question: for each, what would it need from mcpant to adopt it, and what blocks that. This is a docs note
for the maintainers of those crates; nothing here is a request to change them.

Common to all three: mcpant pins rmcp 3.17 (`Cargo.toml`), and each depends on rmcp directly at an older line (below), so
adoption includes moving rmcp to 3.17 first.

| Crate | `origin/main` | rmcp now | How it serves tools now |
|---|---|---|---|
| `synapse-mcp-server` | synapse `9432bfd6` | 3.12.0 | `#[tool_router(server_handler)]` macro server in `lib.rs`, plus a hand-written `ServerHandler` (`PushServer` in `push.rs`) that declares an experimental capability and sends `CustomNotification` |
| `sageant-mcp` | sageant `44d0d38` | 3.10 | hand-written `ServerHandler` in `server.rs`: `tool_definitions() -> Vec<Tool>`, `list_tools`, `call_tool`; a success is `CallToolResult::success` with the JSON as text, an error is `CallToolResult::error` with `e.to_json()` as text |
| `editant-server` | editant `264074a` | 3.17 (workspace) | `#[tool_router]` macro routers composed at runtime (`tool_router + sync_router()`, a read-only subset), `#[tool_handler]`, and rmcp's `StreamableHttpService` mounted on axum at `/mcp` with a bearer-token middleware, an Origin allowlist and a raised session idle timeout (`http.rs`) |

## `sageant-mcp`: the closest fit for `backend`

Its shape is already mcpant's: a list of `Tool` values and one dispatch function, with errors returned as an `isError`
result carrying JSON text. `backend` (`ToolBackend`, `ToolFailure::to_json`, `ToolReply`) would replace `server.rs`.

- Needs: `backend`; rmcp 3.10 to 3.17.
- Blockers: none found in the API. Unchecked: whether the JSON its errors carry matches `{"error": {"code", "message"}}`
  (mcpant's shape), which decides whether clients see a change.
- Not a fit for `truncate`: its `truncated` flags count items against a total (`lib.rs`), while mcpant's budgets count
  bytes of the JSON encoding.

## `synapse-mcp-server`: `channel` yes, `backend` only with a macro replacement

- Tools: the macro router derives schemas and argument parsing from Rust types. `ToolBackend` takes a hand-written JSON
  Schema and a `serde_json::Value`, so adopting `backend` means writing each schema by hand. Blocker: no schema-from-type
  helper in mcpant.
- Push: `channel::capability()` and `channel::notify(&peer, ...)` cover the declare-and-push pair, and `notify` takes a
  `Peer`, which a hand-written handler like `PushServer` has. Whether the method name differs: `push.rs` sends the string its `Renderer`
  supplies (`Renderer::method(&self) -> &str`, `push.rs:68`; copied into `PeerNotifier.method` at `push.rs:555` and used at
  `push.rs:138`; synapse `origin/main` `9432bfd6`, re-read 2026-12-26), while mcpant's `notify` sends the fixed
  `notifications/claude/channel`. Whether a synapse renderer returns that same value was not checked.
- `BackendServer` does not expose a `Peer`, so the push server cannot be built on it.

## `editant-server`: `http` does not fit as built

- Its web stack is axum (`Cargo.toml`: `axum` 0.8); `mount_http` takes an HTTPAnt `Server`. Blocker: a different stack.
- It layers a bearer token, an Origin allowlist and a longer session idle timeout on rmcp's service. `mount_http` keeps
  rmcp's defaults, takes no authentication, and takes no session or Origin settings. Blocker: no configuration surface.
- Tools: the same macro-router point as above, and its runtime-composed and read-only-filtered routers have no `backend`
  counterpart. `Limited` and `namespace` could apply to a backend, but there is no backend to wrap.

## What mcpant could add if a consumer asks (not planned)

A schema-from-type helper for `backend`; a configurable channel method and key; session, Origin and authentication
settings on the HTTP mount, or a mount that returns the tower service for any web stack. None has a consumer asking, so
none is on the roadmap.
