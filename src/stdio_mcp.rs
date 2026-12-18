use std::io;
use std::path::Path;
use std::process::{Command, Stdio};
use std::time::Duration;

use serde_json::{json, Value};
use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};
use tokio::process::{Child, ChildStdin, ChildStdout};
use tokio::time::timeout;

use crate::isolation::IsolatedEnv;

pub(crate) struct StdioMcp {
    child: Child,
    input: ChildStdin,
    output: BufReader<ChildStdout>,
    next_id: u64,
}

impl StdioMcp {
    pub(crate) async fn start(
        binary: &Path,
        project: &Path,
        iso: &IsolatedEnv,
        initialization_timeout: Duration,
    ) -> Result<Self, String> {
        let mut command = Command::new(binary);
        iso.configure_command(&mut command);
        command
            .args(["serve", "--path"])
            .arg(project)
            .arg("--timings")
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null());
        let mut child = tokio::process::Command::from(command)
            .kill_on_drop(true)
            .spawn()
            .map_err(|e| format!("spawn {} serve: {e}", binary.display()))?;
        let input = child.stdin.take().ok_or("child stdin unavailable")?;
        let output = child.stdout.take().ok_or("child stdout unavailable")?;
        let mut client = Self {
            child,
            input,
            output: BufReader::new(output),
            next_id: 1,
        };
        timeout(initialization_timeout, async {
            let response = client
                .request(
                    "initialize",
                    json!({
                        "protocolVersion": "2025-03-26",
                        "capabilities": {},
                        "clientInfo": {"name": "tokensave-bench", "version": env!("CARGO_PKG_VERSION")}
                    }),
                )
                .await?;
            if let Some(error) = response_error(&response) {
                return Err(format!("initialize: {error}"));
            }
            client
                .send(json!({"jsonrpc": "2.0", "method": "notifications/initialized", "params": {}}))
                .await
                .map_err(|e| e.to_string())
        })
        .await
        .map_err(|_| "MCP initialization timed out".to_string())??;
        Ok(client)
    }

    async fn send(&mut self, payload: Value) -> io::Result<()> {
        let mut data = payload.to_string();
        data.push('\n');
        self.input.write_all(data.as_bytes()).await?;
        self.input.flush().await
    }

    async fn request(&mut self, method: &str, params: Value) -> Result<Value, String> {
        let id = self.next_id;
        self.next_id += 1;
        self.send(json!({"jsonrpc": "2.0", "id": id, "method": method, "params": params}))
            .await
            .map_err(|e| format!("write MCP request: {e}"))?;

        // Notifications and other frames can arrive before the call's reply.
        let mut line = Vec::new();
        loop {
            let size = self
                .output
                .read_until(b'\n', &mut line)
                .await
                .map_err(|e| format!("read MCP response: {e}"))?;
            if size == 0 {
                return Err("stdio server closed stdout unexpectedly".into());
            }
            if let Ok(value) = serde_json::from_slice::<Value>(&line) {
                if value["id"].as_u64() == Some(id) {
                    return Ok(value);
                }
            }
            line.clear();
        }
    }

    pub(crate) async fn call(&mut self, tool: &str, args: &Value) -> Result<Value, String> {
        match timeout(
            Duration::from_secs(120),
            self.request("tools/call", json!({"name": tool, "arguments": args})),
        )
        .await
        {
            Ok(response) => response,
            Err(_) => {
                // A canceled write may have sent a partial JSON-RPC frame.
                // Close this session so later trials report a transport error.
                let _ = self.child.kill().await;
                Err(format!("{tool}: MCP request timed out"))
            }
        }
    }

    pub(crate) async fn close(self) {
        let Self {
            mut child, input, ..
        } = self;
        drop(input);
        if timeout(Duration::from_secs(3), child.wait()).await.is_err() {
            let _ = child.kill().await;
        }
    }
}

pub(crate) fn response_error(response: &Value) -> Option<Value> {
    if let Some(error) = response.get("error") {
        return Some(error.clone());
    }
    match response.get("result") {
        Some(result) if result["isError"] == true => Some(result.clone()),
        Some(result) if result.is_object() => None,
        _ => Some(json!("MCP response has no result object")),
    }
}
