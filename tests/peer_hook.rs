//! `BackendServer::with_peer_hook`: the connection's `Peer` is handed over once, when the client has sent
//! `notifications/initialized`, and it reports a closed transport and sends notifications afterwards.
#![cfg(feature = "backend")]

use std::sync::{Arc, Mutex};
use std::time::Duration;

use mcpant::backend::{BackendServer, ToolBackend, ToolDefinition, ToolFailure, ToolReply};
use rmcp::RoleServer;
use rmcp::model::{CustomNotification, ServerNotification};
use rmcp::service::Peer;
use serde_json::{Value, json};
use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader, DuplexStream, duplex};

struct Nothing;

impl ToolBackend for Nothing {
    fn definitions(&self) -> Vec<ToolDefinition> {
        Vec::new()
    }
    async fn call(&self, name: &str, _args: Value) -> Result<ToolReply, ToolFailure> {
        Err(ToolFailure::unknown_tool(name))
    }
}

type Peers = Arc<Mutex<Vec<Peer<RoleServer>>>>;

/// A server whose hook collects every `Peer` it is given, and the client's two ends.
struct Fixture {
    peers: Peers,
    to_server: DuplexStream,
    from_server: BufReader<DuplexStream>,
    server: tokio::task::JoinHandle<()>,
}

fn fixture() -> Fixture {
    let peers: Peers = Arc::default();
    let collected = Arc::clone(&peers);
    let (to_server, server_in) = duplex(1 << 16);
    let (server_out, from_server) = duplex(1 << 16);
    let server = BackendServer::new(Nothing).with_peer_hook(move |peer| {
        collected.lock().unwrap().push(peer);
    });
    let server = tokio::spawn(async move {
        let _ = server.serve_io(server_in, server_out).await;
    });
    Fixture {
        peers,
        to_server,
        from_server: BufReader::new(from_server),
        server,
    }
}

impl Fixture {
    async fn send(&mut self, message: Value) {
        self.to_server
            .write_all(format!("{message}\n").as_bytes())
            .await
            .unwrap();
    }

    async fn read(&mut self) -> Value {
        let mut line = String::new();
        let read = tokio::time::timeout(
            Duration::from_secs(5),
            self.from_server.read_line(&mut line),
        )
        .await
        .expect("a line within 5 s")
        .unwrap();
        assert!(read > 0, "the server closed its output");
        serde_json::from_str(&line).unwrap()
    }

    async fn handshake_without_initialized(&mut self) {
        self.send(json!({"jsonrpc":"2.0","id":1,"method":"initialize","params":{
            "protocolVersion":"2025-11-25","capabilities":{},"clientInfo":{"name":"t","version":"0"}}}))
            .await;
        assert_eq!(self.read().await["id"], 1);
    }

    async fn send_initialized(&mut self) {
        self.send(json!({"jsonrpc":"2.0","method":"notifications/initialized"}))
            .await;
    }

    fn count(&self) -> usize {
        self.peers.lock().unwrap().len()
    }

    async fn wait_for_peers(&self, n: usize) {
        for _ in 0..500 {
            if self.count() >= n {
                return;
            }
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
        panic!("expected {n} peer(s), have {}", self.count());
    }
}

#[tokio::test]
async fn the_peer_arrives_once_after_the_client_says_initialized_and_not_before() {
    let mut f = fixture();
    f.handshake_without_initialized().await;
    tokio::time::sleep(Duration::from_millis(150)).await;
    assert_eq!(
        f.count(),
        0,
        "the hook ran before notifications/initialized"
    );
    f.send_initialized().await;
    f.wait_for_peers(1).await;
    tokio::time::sleep(Duration::from_millis(150)).await;
    assert_eq!(f.count(), 1, "the hook must run once per connection");
}

#[tokio::test]
async fn the_peer_reports_open_then_closed_when_the_client_goes_away() {
    let mut f = fixture();
    f.handshake_without_initialized().await;
    f.send_initialized().await;
    f.wait_for_peers(1).await;
    let peer = f.peers.lock().unwrap()[0].clone();
    assert!(!peer.is_transport_closed());
    let Fixture {
        to_server, server, ..
    } = f;
    drop(to_server); // the client's input to the server ends
    tokio::time::timeout(Duration::from_secs(10), server)
        .await
        .expect("the server ends when its input ends")
        .unwrap();
    assert!(peer.is_transport_closed());
}

#[tokio::test]
async fn the_handed_over_peer_can_push_a_notification_the_client_reads() {
    let mut f = fixture();
    f.handshake_without_initialized().await;
    f.send_initialized().await;
    f.wait_for_peers(1).await;
    let peer = f.peers.lock().unwrap()[0].clone();
    let n = CustomNotification::new(
        "notifications/claude/channel",
        Some(json!({"content": "hi"})),
    );
    peer.send_notification(ServerNotification::CustomNotification(n))
        .await
        .expect("send");
    let got = f.read().await;
    assert_eq!(got["method"], "notifications/claude/channel");
    assert_eq!(got["params"]["content"], "hi");
}
