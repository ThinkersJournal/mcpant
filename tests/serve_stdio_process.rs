//! `serve_stdio` over a real process's stdin and stdout. The test re-runs its own binary as the server (env switch), so
//! it needs no example binary and no knowledge of where cargo puts build output.
#![cfg(feature = "backend")]

use std::io::{BufRead, BufReader, Write};
use std::process::{Command, Stdio};
use std::sync::mpsc;
use std::time::Duration;

use mcpant::backend::{BackendServer, ToolBackend, ToolDefinition, ToolFailure, ToolReply};
use serde_json::Value;

const CHILD: &str = "MCPANT_SERVE_STDIO_CHILD";
const TEST: &str = "serve_stdio_answers_initialize_on_stdout_and_ends_when_stdin_closes";

struct Nothing;

impl ToolBackend for Nothing {
    fn definitions(&self) -> Vec<ToolDefinition> {
        Vec::new()
    }
    async fn call(&self, name: &str, _args: Value) -> Result<ToolReply, ToolFailure> {
        Err(ToolFailure::unknown_tool(name))
    }
}

#[test]
fn serve_stdio_answers_initialize_on_stdout_and_ends_when_stdin_closes() {
    if std::env::var_os(CHILD).is_some() {
        // Child mode: be the server.
        let rt = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .unwrap();
        rt.block_on(
            BackendServer::new(Nothing)
                .with_server_info("stdio-child", "0")
                .serve_stdio(),
        )
        .unwrap();
        return;
    }
    let mut child = Command::new(std::env::current_exe().unwrap())
        .args([TEST, "--exact", "--nocapture", "--test-threads=1"])
        .env(CHILD, "1")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .unwrap();
    let mut stdin = child.stdin.take().unwrap();
    let stdout = child.stdout.take().unwrap();
    let (tx, rx) = mpsc::channel();
    std::thread::spawn(move || {
        // The libtest harness prints `test <name> ... ` before the server's first line, on the same line.
        // It keeps reading to the end, so the server never meets a closed pipe.
        let mut sent = false;
        for line in BufReader::new(stdout).lines() {
            let Ok(line) = line else { return };
            if !sent && let Some(at) = line.find(r#"{"jsonrpc""#) {
                let _ = tx.send(line[at..].to_owned());
                sent = true;
            }
        }
    });
    writeln!(
        stdin,
        r#"{{"jsonrpc":"2.0","id":1,"method":"initialize","params":{{"protocolVersion":"2025-11-25","capabilities":{{}},"clientInfo":{{"name":"t","version":"0"}}}}}}"#
    )
    .unwrap();
    stdin.flush().unwrap();
    let line = rx.recv_timeout(Duration::from_secs(30));
    drop(stdin);
    let reply: Value = match line {
        Ok(l) => serde_json::from_str(&l).unwrap_or_else(|e| panic!("not JSON ({e}): {l:?}")),
        Err(e) => {
            let _ = child.kill();
            panic!("no reply on stdout: {e}");
        }
    };
    assert_eq!(reply["id"], 1);
    assert_eq!(reply["result"]["serverInfo"]["name"], "stdio-child");
    let status = child.wait().unwrap();
    assert!(status.success(), "{status:?}");
}
