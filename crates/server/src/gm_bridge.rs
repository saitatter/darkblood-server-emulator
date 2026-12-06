// SPDX-License-Identifier: AGPL-3.0-only
//! Local TCP GM command bridge (`:9402`) used by `darkblood-launcher`.
//!
//! Accepts newline-delimited JSON requests `{"cmd": "...", "target": "..."}` or plain command lines,
//! and returns a JSON response `{"ok": true/false, "output": "...", "online": [...]}`.

use std::sync::Arc;

use serde::{Deserialize, Serialize};
use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};
use tokio::net::TcpStream;

use crate::handlers::gm::execute_gm_command;
use crate::state::ServerState;

#[derive(Deserialize)]
struct GmBridgeRequest {
    #[serde(default)]
    cmd: String,
    #[serde(default)]
    target: String,
}

#[derive(Serialize)]
struct GmBridgeResponse {
    ok: bool,
    output: String,
    online: Vec<String>,
}

pub async fn handle_gm_connection(stream: TcpStream, state: Arc<ServerState>) {
    let (read_half, mut write_half) = stream.into_split();
    let mut reader = BufReader::new(read_half);
    let mut line = String::new();

    while let Ok(n) = reader.read_line(&mut line).await {
        if n == 0 {
            break;
        }
        let trimmed = line.trim();
        let (cmd, target) = if trimmed.starts_with('{') {
            match serde_json::from_str::<GmBridgeRequest>(trimmed) {
                Ok(req) => (req.cmd, req.target),
                Err(_) => (trimmed.to_owned(), String::new()),
            }
        } else {
            (trimmed.to_owned(), String::new())
        };

        let online: Vec<String> = state
            .online
            .read()
            .values()
            .map(|p| p.name.clone())
            .collect();

        let (ok, output) = if cmd.is_empty() || cmd == "status" || cmd == "online" {
            (true, format!("Online players: {}", online.join(", ")))
        } else {
            execute_gm_command(&state, &target, &cmd)
        };

        let resp = GmBridgeResponse { ok, output, online };
        if let Ok(mut json) = serde_json::to_string(&resp) {
            json.push('\n');
            if write_half.write_all(json.as_bytes()).await.is_err() {
                break;
            }
        }
        line.clear();
    }
}
