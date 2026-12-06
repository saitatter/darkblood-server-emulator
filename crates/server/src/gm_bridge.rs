// SPDX-License-Identifier: AGPL-3.0-only
//! Local TCP GM command bridge (`:9402`) used by `darkblood-launcher`.
//!
//! Speaks both the launcher's structured protocol:
//! - `{"action": "status"}` -> `{"ok": true, "players": [{"char_id", "name", "client_port"}], "live_commands": [...]}`
//! - `{"action": "exec", "command": "...", "char_id": ...}` -> `{"ok": true/false, "message": "..."}`
//!
//! Also accepts the simple `{"cmd": "...", "target": "..."}` format used by CLI probes/tests.

use std::sync::Arc;

use serde::{Deserialize, Serialize};
use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};
use tokio::net::TcpStream;

use crate::handlers::gm::execute_gm_command;
use crate::state::ServerState;

const LIVE_COMMANDS: &[&str] = &[
    "gold",
    "ar",
    "exp",
    "level",
    "lv",
    "item",
    "give",
    "clear_tutorial",
    "info",
    "dualskill",
];

#[derive(Deserialize)]
struct GmBridgeRequest {
    #[serde(default)]
    action: String,
    #[serde(default)]
    command: String,
    #[serde(default)]
    char_id: Option<i64>,
    #[serde(default)]
    cmd: String,
    #[serde(default)]
    target: String,
}

#[derive(Serialize)]
struct BridgePlayer {
    char_id: i64,
    name: String,
    client_port: u16,
}

#[derive(Serialize)]
struct GmBridgeResponse {
    ok: bool,
    message: String,
    output: String,
    online: Vec<String>,
    players: Vec<BridgePlayer>,
    live_commands: Vec<String>,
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
        let players: Vec<BridgePlayer> = state
            .online
            .read()
            .values()
            .map(|p| BridgePlayer {
                char_id: p.char_id,
                name: p.name.clone(),
                client_port: p.client_port,
            })
            .collect();
        let online: Vec<String> = players.iter().map(|p| p.name.clone()).collect();
        let live_commands: Vec<String> = LIVE_COMMANDS.iter().map(|s| (*s).to_owned()).collect();

        let (ok, message) = if trimmed.starts_with('{') {
            match serde_json::from_str::<GmBridgeRequest>(trimmed) {
                Ok(req) => {
                    if req.action == "status"
                        || (req.action.is_empty()
                            && (req.cmd.is_empty() || req.cmd == "status" || req.cmd == "online"))
                    {
                        (true, format!("Online players: {}", online.join(", ")))
                    } else {
                        let cmd = if !req.command.is_empty() {
                            req.command
                        } else {
                            req.cmd
                        };
                        let target = if let Some(cid) = req.char_id {
                            players
                                .iter()
                                .find(|p| p.char_id == cid)
                                .map(|p| p.name.clone())
                                .unwrap_or_default()
                        } else {
                            req.target
                        };
                        execute_gm_command(&state, &target, &cmd)
                    }
                }
                Err(_) => execute_gm_command(&state, "", trimmed),
            }
        } else if trimmed.is_empty() || trimmed == "status" || trimmed == "online" {
            (true, format!("Online players: {}", online.join(", ")))
        } else {
            execute_gm_command(&state, "", trimmed)
        };

        let resp = GmBridgeResponse {
            ok,
            output: message.clone(),
            message,
            online,
            players,
            live_commands,
        };
        if let Ok(mut json) = serde_json::to_string(&resp) {
            json.push('\n');
            if write_half.write_all(json.as_bytes()).await.is_err() {
                break;
            }
        }
        line.clear();
    }
}
