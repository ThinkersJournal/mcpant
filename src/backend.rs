//! A transport-free tool backend, served over rmcp.
//!
//! Implement [`ToolBackend`] as plain functions over your own state, `(name, arguments) -> Result<ToolReply, ToolFailure>`, and
//! test it without a transport; [`BackendServer`] is the thin rmcp wiring (list the definitions, run the call, report a
//! failure as an MCP error result with a stable `code`). DESIGN.md section 4b, "Tool registry + dispatch": rmcp's own
//! `ToolRouter` stays the choice when tools are plain methods; this is for a backend that already exists as a library.
//!
//! The shape is lifted from the `sageant-mcp` crate (sageant, MIT OR Apache-2.0, credit the sageant project; DESIGN.md
//! section 7 has the per-file provenance trace). The trait, [`ToolFailure`], [`ToolReply`] and the async signature are new here.

use std::borrow::Cow;
use std::collections::BTreeMap;
use std::future::Future;
use std::sync::Arc;

use rmcp::model::{
    CallToolRequestParams, CallToolResponse, CallToolResult, ContentBlock, ListToolsResult,
    PaginatedRequestParams, ServerCapabilities, ServerConfig, Tool,
};
use rmcp::service::{NotificationContext, Peer, RequestContext, ServerInitializeError};
use rmcp::transport::async_rw::AsyncRwTransport;
use rmcp::{ErrorData as McpError, RoleServer, ServerHandler};

use crate::stdio::DrainOnEof;

/// rmcp's protocol version type, re-exported for [`BackendServer::with_protocol_cap`].
pub use rmcp::model::ProtocolVersion;
/// rmcp's tool definition, re-exported so a backend needs no direct `rmcp` dependency.
pub use rmcp::model::Tool as ToolDefinition;
use serde_json::{Map, Value, json};
use tokio::io::{AsyncRead, AsyncWrite};

/// Why a tool call failed: a short stable `code` for the client and a human `message`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ToolFailure {
    /// Stable, machine-readable (`unknown_tool`, `bad_request`, ...).
    pub code: String,
    /// For a person; never put untrusted stored text here.
    pub message: String,
}

impl ToolFailure {
    /// A failure with this `code` and `message`.
    #[must_use]
    pub fn new(code: impl Into<String>, message: impl Into<String>) -> Self {
        Self {
            code: code.into(),
            message: message.into(),
        }
    }

    /// The tool is not one the backend offers.
    #[must_use]
    pub fn unknown_tool(name: &str) -> Self {
        Self::new("unknown_tool", format!("no tool named {name}"))
    }

    /// A missing, mistyped or malformed argument.
    #[must_use]
    pub fn bad_request(message: impl Into<String>) -> Self {
        Self::new("bad_request", message)
    }

    /// The JSON the client gets: `{"error": {"code", "message"}}`.
    #[must_use]
    pub fn to_json(&self) -> Value {
        json!({"error": {"code": self.code, "message": self.message}})
    }
}

/// What a tool call answers: the text the client shows, and optionally the same answer as data.
///
/// `ToolReply::from(value)` makes the JSON itself the text. Use [`ToolReply::text`] for prose, which is sent as written.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct ToolReply {
    /// The text content block of the result.
    pub text: String,
    /// The result's `structuredContent`. Make it a JSON object (revisions up to 2025-11-25 require one) matching the
    /// tool's `outputSchema`, if it declares one; neither is checked here.
    pub structured: Option<Value>,
    /// Whether the result is marked `isError`. For a failure with a stable code, return [`ToolFailure`] instead.
    pub is_error: bool,
}

impl ToolReply {
    /// A successful reply with this text, sent as written.
    #[must_use]
    pub fn text(text: impl Into<String>) -> Self {
        Self {
            text: text.into(),
            structured: None,
            is_error: false,
        }
    }

    /// An error result (`isError: true`) with this text, sent as written.
    #[must_use]
    pub fn error(text: impl Into<String>) -> Self {
        Self {
            is_error: true,
            ..Self::text(text)
        }
    }

    /// Send `structured` as `structuredContent` beside the text.
    #[must_use]
    pub fn with_structured(mut self, structured: Value) -> Self {
        self.structured = Some(structured);
        self
    }
}

impl From<Value> for ToolReply {
    fn from(value: Value) -> Self {
        Self::text(value.to_string())
    }
}

/// Tools as plain functions over your own state.
pub trait ToolBackend: Send + Sync + 'static {
    /// The tools offered, with their JSON Schemas.
    fn definitions(&self) -> Vec<Tool>;

    /// Run one tool. An `Err` becomes an MCP error result (`isError: true`), not a protocol error.
    fn call(
        &self,
        name: &str,
        arguments: Value,
    ) -> impl Future<Output = Result<ToolReply, ToolFailure>> + Send;
}

type PeerHook = Arc<dyn Fn(Peer<RoleServer>) + Send + Sync>;

/// Serves a [`ToolBackend`] as an rmcp server.
pub struct BackendServer<B> {
    backend: Arc<B>,
    instructions: Option<String>,
    server_info: Option<(String, String)>,
    peer_hook: Option<PeerHook>,
    experimental: BTreeMap<String, Map<String, Value>>,
    protocol_cap: Option<ProtocolVersion>,
}

impl<B> Clone for BackendServer<B> {
    fn clone(&self) -> Self {
        Self {
            backend: Arc::clone(&self.backend),
            instructions: self.instructions.clone(),
            server_info: self.server_info.clone(),
            peer_hook: self.peer_hook.clone(),
            experimental: self.experimental.clone(),
            protocol_cap: self.protocol_cap.clone(),
        }
    }
}

impl<B: ToolBackend> BackendServer<B> {
    /// Serve `backend`.
    #[must_use]
    pub fn new(backend: B) -> Self {
        Self {
            backend: Arc::new(backend),
            instructions: None,
            server_info: None,
            peer_hook: None,
            experimental: BTreeMap::new(),
            protocol_cap: None,
        }
    }

    /// The server name and version a client sees at initialisation (otherwise it sees rmcp's own). Pass
    /// `env!("CARGO_PKG_NAME")` and `env!("CARGO_PKG_VERSION")`.
    #[must_use]
    pub fn with_server_info(mut self, name: impl Into<String>, version: impl Into<String>) -> Self {
        self.server_info = Some((name.into(), version.into()));
        self
    }

    /// Declare an experimental capability next to `tools` in the `initialize` result: `key` with `value` (use an empty map
    /// for a bare flag). Call it again for another key. With none declared the result has no `experimental` entry.
    #[must_use]
    pub fn with_experimental_capability(
        mut self,
        key: impl Into<String>,
        value: Map<String, Value>,
    ) -> Self {
        self.experimental.insert(key.into(), value);
        self
    }

    /// Cap the protocol version: the server answers `initialize` with at most `cap`, and grants a client's older request
    /// as asked. Without a cap rmcp grants the newest version it knows that the client asks for.
    #[must_use]
    pub fn with_protocol_cap(mut self, cap: ProtocolVersion) -> Self {
        self.protocol_cap = Some(cap);
        self
    }

    /// Call `hook` with the connection's [`Peer`], once per connection, when the client has sent
    /// `notifications/initialized`. Not before: a connection that never completes the handshake never calls it.
    ///
    /// The `Peer` is cloneable and outlives the call. `Peer::send_notification` is async and pushes to this client
    /// (the `channel::notify` function of the `channel` feature takes one), and `Peer::is_transport_closed` turns `true`
    /// once the connection has ended. Over HTTP each session is a connection, so the hook runs once per session. The
    /// hook is synchronous: store the `Peer` (or send it down a channel) and return.
    #[must_use]
    pub fn with_peer_hook(
        mut self,
        hook: impl Fn(Peer<RoleServer>) + Send + Sync + 'static,
    ) -> Self {
        self.peer_hook = Some(Arc::new(hook));
        self
    }

    /// The `instructions` text shown to the client at initialisation.
    #[must_use]
    pub fn with_instructions(mut self, text: impl Into<String>) -> Self {
        self.instructions = Some(text.into());
        self
    }

    /// Serve over this process's stdin and stdout until the client disconnects. stdout carries only the protocol, so
    /// send logs to stderr. Needs a tokio runtime in the caller (`#[tokio::main]`).
    ///
    /// # Errors
    /// As [`serve_io`](Self::serve_io).
    pub async fn serve_stdio(self) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
        self.serve_io(tokio::io::stdin(), tokio::io::stdout()).await
    }

    /// Serve newline-delimited JSON-RPC over any byte streams until `read` ends.
    ///
    /// The end of input is a normal disconnect, before the handshake too. Calls still running at that point are
    /// answered before this returns; the wait is capped at 60 seconds.
    ///
    /// # Errors
    /// The handshake failed or the connection ended abnormally; the message says which.
    pub async fn serve_io<R, W>(
        self,
        read: R,
        write: W,
    ) -> Result<(), Box<dyn std::error::Error + Send + Sync>>
    where
        R: AsyncRead + Send + Unpin + 'static,
        W: AsyncWrite + Send + Unpin + 'static,
    {
        use rmcp::ServiceExt;
        let transport = DrainOnEof::new(AsyncRwTransport::new_server(read, write));
        let running = match self.serve(transport).await {
            Ok(running) => running,
            Err(ServerInitializeError::ConnectionClosed(_)) => return Ok(()),
            Err(e) => return Err(e.into()),
        };
        running.waiting().await?;
        Ok(())
    }
}

#[cfg(feature = "http")]
impl<B: ToolBackend> BackendServer<B> {
    /// Add the MCP Streamable HTTP routes (POST, GET, DELETE) for this backend at `path` and hand the server back, so
    /// the host still owns binding, shutdown, limits and its other routes.
    ///
    /// rmcp's `Host` and origin checks stay at their defaults (loopback hosts only). **Nothing here authenticates**: a
    /// server reachable from elsewhere is open unless the host puts something in front of it. Sessions are held in
    /// memory, so they belong to one process.
    #[must_use]
    pub fn mount_http(self, server: httpant::Server, path: &str) -> httpant::Server {
        use rmcp::transport::streamable_http_server::{
            StreamableHttpServerConfig, StreamableHttpService, session::local::LocalSessionManager,
        };
        let service = StreamableHttpService::new(
            move || Ok(self.clone()),
            Arc::new(LocalSessionManager::default()),
            StreamableHttpServerConfig::default(),
        );
        let handle = move |request: httpant::Request| {
            let service = service.clone();
            async move { service.handle(request).await.map(httpant::Body::new) }
        };
        server
            .post(path, handle.clone())
            .get(path, handle.clone())
            .delete(path, handle)
    }
}

/// A tool definition from a name, a description and its JSON Schema (`{"type":"object","properties":{..}}`).
///
/// # Panics
/// If `input_schema` is not a JSON object; that is a programming error caught the first time the server starts.
#[must_use]
pub fn tool(name: &'static str, description: &'static str, input_schema: Value) -> Tool {
    let Value::Object(schema) = input_schema else {
        panic!("input_schema for tool {name} must be a JSON object");
    };
    Tool::new(name, description, Arc::new(schema))
}

impl<B: ToolBackend> ServerHandler for BackendServer<B> {
    fn get_info(&self) -> ServerConfig {
        let tools = ServerCapabilities::builder().enable_tools();
        let capabilities = if self.experimental.is_empty() {
            tools.build()
        } else {
            tools
                .enable_experimental_with(self.experimental.clone())
                .build()
        };
        let mut info = ServerConfig::new(capabilities);
        if let Some(cap) = &self.protocol_cap {
            info.protocol_version = cap.clone();
        }
        if let Some((name, version)) = &self.server_info {
            info = info.with_server_info(rmcp::model::Implementation::new(
                name.clone(),
                version.clone(),
            ));
        }
        match &self.instructions {
            Some(text) => info.with_instructions(text.clone()),
            None => info,
        }
    }

    fn supported_protocol_versions(&self) -> Cow<'static, [ProtocolVersion]> {
        match &self.protocol_cap {
            Some(cap) => Cow::Borrowed(ProtocolVersion::known_up_to(cap)),
            None => Cow::Borrowed(ProtocolVersion::KNOWN_VERSIONS),
        }
    }

    async fn on_initialized(&self, context: NotificationContext<RoleServer>) {
        if let Some(hook) = &self.peer_hook {
            hook(context.peer);
        }
    }

    async fn list_tools(
        &self,
        _request: Option<PaginatedRequestParams>,
        _context: RequestContext<RoleServer>,
    ) -> Result<ListToolsResult, McpError> {
        Ok(ListToolsResult::with_all_items(self.backend.definitions()))
    }

    async fn call_tool(
        &self,
        request: CallToolRequestParams,
        _context: RequestContext<RoleServer>,
    ) -> Result<CallToolResponse, McpError> {
        let arguments = Value::Object(request.arguments.unwrap_or_default());
        let reply = self
            .backend
            .call(&request.name, arguments)
            .await
            .unwrap_or_else(|e| ToolReply::error(e.to_json().to_string()));
        let content = vec![ContentBlock::text(reply.text)];
        let mut result = if reply.is_error {
            CallToolResult::error(content)
        } else {
            CallToolResult::success(content)
        };
        result.structured_content = reply.structured;
        Ok(result.into())
    }
}
