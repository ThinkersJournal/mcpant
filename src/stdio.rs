//! A transport wrapper that holds back the end of input until every request read has been answered.
//!
//! rmcp 3.12 gives in-flight responses 5 seconds once its transport reports end of input, then drops them. A client that
//! writes its requests and closes stdin would lose the reply to any slower call.

use std::collections::HashSet;
use std::future::Future;
use std::sync::Arc;
use std::time::Duration;

use rmcp::RoleServer;
use rmcp::model::{ClientNotification, JsonRpcMessage, RequestId};
use rmcp::service::{RxJsonRpcMessage, TxJsonRpcMessage};
use rmcp::transport::Transport;
use tokio::sync::watch;
use tokio::time::Instant;

/// Longest wait for unanswered requests after the input ends.
const GRACE: Duration = Duration::from_secs(60);

pub(crate) struct DrainOnEof<T> {
    inner: T,
    /// Requests received and neither answered nor cancelled.
    pending: Arc<watch::Sender<HashSet<RequestId>>>,
    /// Set when the input has ended: when to stop waiting.
    give_up: Option<Instant>,
}

impl<T> DrainOnEof<T> {
    pub(crate) fn new(inner: T) -> Self {
        Self {
            inner,
            pending: Arc::new(watch::Sender::new(HashSet::new())),
            give_up: None,
        }
    }
}

impl<T: Transport<RoleServer>> Transport<RoleServer> for DrainOnEof<T> {
    type Error = T::Error;

    fn send(
        &mut self,
        item: TxJsonRpcMessage<RoleServer>,
    ) -> impl Future<Output = Result<(), Self::Error>> + Send + 'static {
        let answered = match &item {
            JsonRpcMessage::Response(r) => Some(r.id.clone()),
            JsonRpcMessage::Error(e) => e.id.clone(),
            _ => None,
        };
        let sending = self.inner.send(item);
        let pending = Arc::clone(&self.pending);
        async move {
            let sent = sending.await;
            if let Some(id) = answered {
                pending.send_modify(|p| {
                    p.remove(&id);
                });
            }
            sent
        }
    }

    // rmcp drops and recreates this future on every other event, so the state lives in `self`.
    async fn receive(&mut self) -> Option<RxJsonRpcMessage<RoleServer>> {
        if self.give_up.is_none()
            && let Some(message) = self.inner.receive().await
        {
            match &message {
                JsonRpcMessage::Request(r) => self.pending.send_modify(|p| {
                    p.insert(r.id.clone());
                }),
                // rmcp sends no response to a cancelled request.
                JsonRpcMessage::Notification(n) => {
                    if let ClientNotification::CancelledNotification(c) = &n.notification
                        && let Some(id) = &c.params.request_id
                    {
                        self.pending.send_modify(|p| {
                            p.remove(id);
                        });
                    }
                }
                _ => {}
            }
            return Some(message);
        }
        let give_up = *self.give_up.get_or_insert_with(|| Instant::now() + GRACE);
        let mut pending = self.pending.subscribe();
        let _ = tokio::time::timeout_at(give_up, pending.wait_for(HashSet::is_empty)).await;
        None
    }

    fn close(&mut self) -> impl Future<Output = Result<(), Self::Error>> + Send {
        self.inner.close()
    }
}
