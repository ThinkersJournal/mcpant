# MCPAnt

A host layer for [Model Context Protocol](https://modelcontextprotocol.io) servers in Rust, over a pinned
[`rmcp`](https://crates.io/crates/rmcp) (3.17 at this writing; MSRV **1.89**, the floor of `uuid`, which rmcp's `server` feature pulls). Each layer is an
opt-in cargo feature, none on by default. MCPAnt does not reimplement the protocol: rmcp is a correct implementation
of all five spec revisions (2024-11-05, 2025-03-26, 2025-06-18, 2025-11-25, 2026-07-28) on the tools path (our conformance suite, `tests/conformance_rmcp_oracle*.rs`, validates
it against each revision's schema), so MCPAnt adds what rmcp lacks and our servers keep rewriting.

## Hello, world

A stdio MCP server with one tool (this is `examples/hello.rs`, built by CI):

```sh
cargo new greeter && cd greeter
cargo add mcpant --features backend
cargo add tokio --features macros,rt-multi-thread
cargo add serde_json
```

```rust
use mcpant::backend::{BackendServer, ToolBackend, ToolDefinition, ToolFailure, ToolReply, tool};
use serde_json::{Value, json};

struct Greeter;

impl ToolBackend for Greeter {
    fn definitions(&self) -> Vec<ToolDefinition> {
        vec![tool(
            "greet",
            "Say hello to someone",
            json!({
                "type": "object",
                "properties": {"name": {"type": "string", "description": "Who to greet"}},
                "required": ["name"]
            }),
        )]
    }

    async fn call(&self, name: &str, args: Value) -> Result<ToolReply, ToolFailure> {
        match name {
            "greet" => {
                let who = args["name"]
                    .as_str()
                    .ok_or_else(|| ToolFailure::bad_request("name must be a string"))?;
                Ok(ToolReply::text(format!("Hello, {who}!")))
            }
            other => Err(ToolFailure::unknown_tool(other)),
        }
    }
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    BackendServer::new(Greeter)
        .with_server_info("greeter", env!("CARGO_PKG_VERSION"))
        .serve_stdio()
        .await
}
```

`cargo run`, then point an MCP client at the binary. A backend implements `ToolBackend`: `definitions()` lists the tools
and one async `call(name, args)` answers them. A tool answers with a `ToolReply`: `ToolReply::text` for prose,
`.with_structured(value)` to add `structuredContent`, or `value.into()` to send JSON as the text. A failure is a
`ToolFailure` and comes back as an `isError` result with a stable `code`: `unknown_tool` and `bad_request` from the
constructors above, `busy` and `timeout` from `limits`, or any code of your own via `ToolFailure::new(code, message)`.
`ToolBackend` is `Send + Sync + 'static`, so keep state in the struct (behind a lock if it changes). `serve_stdio` returns
`Ok(())` when the client closes stdin (calls still running are answered first, for up to 60 seconds) and an error if the
handshake fails. stdout carries only the protocol, so log to stderr. API docs: <https://docs.rs/mcpant>.

## Features

Each is an opt-in cargo feature, none on by default (with none, the crate exposes nothing). They are independent of each
other, except that `http`, `limits` and `client` imply `backend`; `truncate`, `channel`, `namespace` and `protocol` do not need it (`channel` pushes need an rmcp `Peer`, which `BackendServer::with_peer_hook` hands you with `backend`). Enable only
what a snippet below names. For a basic server, enable `backend` alone.

| Feature | What |
|---|---|
| `backend` | `ToolBackend` and `BackendServer`: serve your tools over rmcp, stdio in one call (`serve_stdio`), or over any byte streams (`serve_io`). |
| `truncate` | Budgeted output with an honest `truncated` flag (adapted from the sageant project; credit in [`docs/DESIGN.md`](https://github.com/ThinkersJournal/mcpant/blob/main/docs/DESIGN.md) section 7). |
| `channel` | Declare `claude/channel` and push escaped, untrusted-labelled events to Claude Code. |
| `http` | `BackendServer::mount_http`: the backend over Streamable HTTP on your HTTPAnt `Server` (implies `backend`). |
| `limits` | `Limited`: a per-call timeout that cancels the call, and a concurrency cap (implies `backend`). |
| `namespace` | `<server>__<tool>` names for hosts that aggregate servers. |
| `client` | `client::Client`: connect to an MCP server over a read/write pair, list its tools and call them (implies `backend`). |
| `protocol` | The first slice of an own protocol core: spec revisions, version negotiation and JSON-RPC message parsing (needs only `serde_json`). |

The snippets below are fragments, and the `http` one is a whole program only once the `Greeter` backend of the hello-world
is in scope: they assume the `use` lines and `Greeter` backend
from the hello-world and run inside an async function.

### `truncate`

```rust
use mcpant::truncate::{estimate_tokens, fit_reported, within_budget_reported, Truncated};
use serde_json::{json, Value};

let t: Truncated<&str> = fit_reported("a long answer...", 4096); // text: &str, budget: usize
let rows: Vec<Value> = vec![json!({"id": 1}), json!({"id": 2})];
let r: Truncated<Vec<Value>> = within_budget_reported(rows, 4096);
println!("{} {} {}", t.kept, r.kept.len(), r.truncated); // `truncated` is true if anything was dropped
let tokens: usize = estimate_tokens(4096); // 1024: four bytes to the token, rounded up
```

Budgets are bytes of the JSON encoding, quotes and escapes included. `fit_reported` keeps the longest prefix that fits,
never cut inside a character. `within_budget_reported` keeps the leading values that fit (each costs its encoded size plus
one separator byte). `fit` and `within_budget` are the same without the flag. To tell the model, put the notice in the reply text:

```rust
use mcpant::backend::ToolReply;

let r = fit_reported("a long answer...", 4096);
let reply = if r.truncated {
    ToolReply::text(format!("{}\n[truncated: ask for a narrower query]", r.kept))
} else {
    ToolReply::text(r.kept)
};
```

### `limits`

```rust
use std::time::Duration;
use mcpant::limits::{Limited, Limits};

let limits = Limits { call_timeout: Some(Duration::from_secs(30)), max_concurrent: Some(8) }; // None = no limit
let server = BackendServer::new(Limited::new(Greeter, limits)); // `Limited` is itself a `ToolBackend`
server.serve_stdio().await?; // or `.mount_http(...)` as in the `http` section
```

`Limits` implements `Default` (no limits). A call past the timeout is cancelled (its future is dropped) and fails with
code `timeout`; a call that arrives when all slots are taken fails at once with code `busy`. Both are `ToolFailure`s, so
the client sees them as `isError` results. `limits` composes with `http`: wrap first, then `.mount_http(...)`.

### `namespace`

```rust
use mcpant::namespace::{qualify, split, Table};

assert_eq!(qualify("files", "read").as_deref(), Some("files__read")); // None if a part sanitises to nothing
assert_eq!(split("files__read"), Some(("files", "read")));
let mut table = Table::new();
let offered: String = table.register("files", "read").expect("usable and not taken"); // Err(RegisterError::Collision(name)) if taken, Err(RegisterError::Unusable) if a part sanitises to nothing
assert_eq!(table.resolve(&offered), Some(("files", "read"))); // back to the server's own names
```

`RegisterError` is `Debug` but not `std::error::Error`, so handle the `Err` (`use mcpant::namespace::RegisterError` to match its variants) rather than using `?` into a boxed error. Each part is sanitised: ASCII letters, digits and `-` are kept, every other character becomes `_`, runs of `_` collapse
and a trailing `_` is dropped, so `__` only ever appears as the separator. This module
only computes and tracks names; applying them to the tool list you offer is your aggregating host's job.

### `channel`

The `channel` feature already depends on rmcp, so a project that uses it has rmcp in its lockfile. `notify` takes an rmcp
`Peer<RoleServer>`. With the `backend` feature too, `BackendServer::with_peer_hook` hands you the connection's `Peer`
(add `cargo add rmcp@3.17 --features server`, the line mcpant pins, to name its type). The hook runs once per connection,
after the client has sent `notifications/initialized` and not before; over HTTP each session is a connection. The `Peer` is
cloneable, `Peer::send_notification` pushes to that client, and `Peer::is_transport_closed` is `false` while the client is
connected and `true` after its input ends. `BackendServer::with_experimental_capability(key, map)` puts a capability next to
`tools` in the `initialize` result (with none declared there is no `experimental` entry), so declare `claude/channel` with
it. `with_instructions(text)` sets the `instructions` the client reads, and `with_protocol_cap(ProtocolVersion::V_2025_06_18)`
(`mcpant::backend::ProtocolVersion`) makes the server answer a newer request with that version and grant an older one as asked.

```rust
use std::sync::{Arc, Mutex};
use mcpant::channel;
use rmcp::{RoleServer, service::Peer};

// Keep the connection's Peer when the client has initialised (the hook is synchronous: store it and return).
let slot: Arc<Mutex<Option<Peer<RoleServer>>>> = Arc::default();
let keep = Arc::clone(&slot);
let (key, value) = channel::capability(); // (String, serde_json::Map<String, Value>) = ("claude/channel", {})
let server = BackendServer::new(Greeter)
    .with_experimental_capability(key, value) // declared in the initialize result, next to `tools`
    .with_peer_hook(move |peer| *keep.lock().unwrap() = Some(peer));

// Push one event (from: &str, body: &str, meta: &[(&str, &str)]) to the connected client:
let peer = slot.lock().unwrap().clone().expect("a client has initialised");
channel::notify(&peer, "pm", "build finished", &[("room", "ci")]).await?;
```

`meta` keys must be identifiers (Claude Code turns them into tag attributes). The body and `meta` values are escaped so they cannot close the `<channel>` tag or hide control characters. A server
built directly on rmcp that declares the capability and pushes is [`tests/channel_wire.rs`](https://github.com/ThinkersJournal/mcpant/blob/main/tests/channel_wire.rs).

### `client`

```sh
cargo add mcpant --features client
```

`client::Client::connect_io(read, write)` connects to an MCP server over a read/write pair (the server's output, then its input) and
completes the handshake. `list_tools()` returns its tools; `call(name, args)` returns a `ToolReply` (text, `structured`, `is_error`),
or `CallError::Failed(ToolFailure)` when the server answered with the `{"error": {"code", "message"}}` text a `BackendServer` sends for a
coded failure. Tested against a `BackendServer` over a duplex pipe: [`tests/client_wire.rs`](https://github.com/ThinkersJournal/mcpant/blob/main/tests/client_wire.rs).

### `protocol`

```sh
cargo add mcpant --features protocol
```

The first slice of mcpant's own protocol core, which depends only on `serde_json`: `protocol::Revision` (the five dated spec revisions, `ALL` oldest first, `latest()`, `as_str()`, `parse("2025-11-25")`), `protocol::negotiate(requested)` (the same revision when it is one of the five, otherwise the latest), and `protocol::Message::parse(&value)`, which sorts a JSON-RPC 2.0 value into `Request`, `Notification`, `Result` or `Error` and refuses anything else. Checked in [`tests/protocol_core.rs`](https://github.com/ThinkersJournal/mcpant/blob/main/tests/protocol_core.rs), including that rmcp lists the same five revisions. There is no server or client on this layer yet.

### `http`

```sh
cargo add mcpant --features http
cargo add httpant@0.10 # mcpant does not re-export HTTPAnt: `mount_http` takes your `httpant::Server`, so add the same 0.10 line
```

```rust
use httpant::Server;
use mcpant::backend::BackendServer;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    // `Greeter` is the backend from the hello-world above.
    let server = BackendServer::new(Greeter)
        .mount_http(Server::new(), "/mcp") // POST, GET and DELETE at /mcp
        .bind("127.0.0.1:0") // HTTPAnt's `bind` returns a running server (`addr()`, `shutdown()`); port 0: the OS picks a free port; binds and starts serving
        .await?;
    println!("MCP at http://{}/mcp", server.addr());
    std::future::pending::<()>().await; // keep the process alive; `server.shutdown().await?` stops it
    Ok(())
}
```

`mount_http` returns the HTTPAnt `Server`, so you keep binding, shutdown, TLS and your other routes (see the
[httpant docs](https://docs.rs/httpant)). **Nothing authenticates**: rmcp's `Host` and origin checks stay at their defaults
(loopback hosts only), so put your own authentication in front before exposing it elsewhere. Sessions are held in memory,
so they belong to one process. In the repository: [`docs/SERVE-HTTP.md`](https://github.com/ThinkersJournal/mcpant/blob/main/docs/SERVE-HTTP.md), and the tests [`http_mount.rs`](https://github.com/ThinkersJournal/mcpant/blob/main/tests/http_mount.rs),
[`channel_over_http.rs`](https://github.com/ThinkersJournal/mcpant/blob/main/tests/channel_over_http.rs) and [`http_rate_limit.rs`](https://github.com/ThinkersJournal/mcpant/blob/main/tests/http_rate_limit.rs) (a keyed rate limit).

Other transports: `serve_io(read, write)` takes any tokio `AsyncRead` and `AsyncWrite` pair (a socket, or
`tokio::io::duplex` in a test) and ends normally when `read` ends. Feature combinations are plain cargo features, for
example `features = ["http", "limits", "truncate"]`.

## Not built (deferred)

- **The rest of an own protocol core** (per-spec-version modules; the `protocol` feature is its first slice). The maintainers chose a host layer over rmcp on 2026-11-20; the core
  waits for a consumer that needs something rmcp cannot do ([`docs/DESIGN.md`](https://github.com/ThinkersJournal/mcpant/blob/main/docs/DESIGN.md) 4b).
- **A one-call HTTP server** (`serve_http`; `mount_http` above is the built form): not started. The `client` feature covers tools only (no resources, prompts or HTTP transport).
- **A real Claude Code client on the channel, minutes-long SSE streams**: unexercised ([`docs/DESIGN.md`](https://github.com/ThinkersJournal/mcpant/blob/main/docs/DESIGN.md) 4c).
- **`inputRequests`** (the spec's multi-round-trip input requests): rmcp sends them even to a client that did not declare
  the capability; check it yourself.

The `docs/` files and the tests named above are in the repository, not in the crates.io package: <https://github.com/ThinkersJournal/mcpant>.

## Releases

Published releases are on crates.io; see the
[CHANGELOG](https://github.com/ThinkersJournal/mcpant/blob/main/CHANGELOG.md).

Dual-licensed MIT OR Apache-2.0.
