//! The client half of `backend`: connect to an MCP server over a read/write pair, list its tools, call one.
//!
//! A call comes back in the backend's own types: [`ToolReply`] for an answer, [`ToolFailure`] for a failure the server
//! reported with a stable code (the `{"error": {"code", "message"}}` text a [`BackendServer`](crate::backend::BackendServer)
//! sends for one).

use rmcp::model::{CallToolRequestParams, ClientConfig};
use rmcp::service::{RoleClient, RunningService};
use rmcp::transport::async_rw::AsyncRwTransport;
use serde_json::Value;
use tokio::io::{AsyncRead, AsyncWrite};

use crate::backend::{ToolDefinition, ToolFailure, ToolReply};

/// Why a call produced no [`ToolReply`].
#[derive(Debug)]
#[non_exhaustive]
pub enum CallError {
    /// The server answered with a failure that carries a code.
    Failed(ToolFailure),
    /// The request or the connection failed; the message says which.
    Transport(String),
}

/// A connected MCP client.
pub struct Client {
    running: RunningService<RoleClient, ClientConfig>,
}

impl Client {
    /// Connect over `read`/`write` (the server's output and input) and complete the handshake.
    ///
    /// # Errors
    /// The handshake failed; the message says why.
    pub async fn connect_io<R, W>(
        read: R,
        write: W,
    ) -> Result<Self, Box<dyn std::error::Error + Send + Sync>>
    where
        R: AsyncRead + Send + Unpin + 'static,
        W: AsyncWrite + Send + Unpin + 'static,
    {
        use rmcp::ServiceExt;
        let running = ClientConfig::default()
            .serve(AsyncRwTransport::new_client(read, write))
            .await?;
        Ok(Self { running })
    }

    /// Every tool the server offers.
    ///
    /// # Errors
    /// The request or the connection failed.
    pub async fn list_tools(&self) -> Result<Vec<ToolDefinition>, CallError> {
        self.running
            .peer()
            .list_all_tools()
            .await
            .map_err(|e| CallError::Transport(e.to_string()))
    }

    /// Call `name` with `args` (a JSON object, or `Value::Null` for none).
    ///
    /// # Errors
    /// [`CallError::Failed`] when the server answered with a coded failure, [`CallError::Transport`] otherwise.
    pub async fn call(&self, name: &str, args: Value) -> Result<ToolReply, CallError> {
        let mut params = CallToolRequestParams::new(name.to_owned());
        if let Value::Object(map) = args {
            params = params.with_arguments(map);
        }
        let result = self
            .running
            .peer()
            .call_tool(params)
            .await
            .map_err(|e| CallError::Transport(e.to_string()))?;
        let text = result
            .content
            .iter()
            .filter_map(|c| c.as_text().map(|t| t.text.as_str()))
            .collect::<Vec<_>>()
            .join("\n");
        let is_error = result.is_error.unwrap_or(false);
        if is_error && let Some(failure) = coded_failure(&text) {
            return Err(CallError::Failed(failure));
        }
        let mut reply = if is_error {
            ToolReply::error(text)
        } else {
            ToolReply::text(text)
        };
        reply.structured = result.structured_content;
        Ok(reply)
    }

    /// Close the connection and wait for it to end.
    pub async fn close(self) {
        let _ = self.running.cancel().await;
    }
}

fn coded_failure(text: &str) -> Option<ToolFailure> {
    let v: Value = serde_json::from_str(text).ok()?;
    let e = v.get("error")?;
    Some(ToolFailure::new(
        e.get("code")?.as_str()?,
        e.get("message")?.as_str()?,
    ))
}
