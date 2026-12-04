// SPDX-License-Identifier: AGPL-3.0-only
//! GM commands: the catalog from `docs/GM_COMMANDS.md`, the server's GM
//! bridge (JSON lines on 127.0.0.1:9402) and the hook's in-client channel.

use crate::win;
use emu_launcher_core::gm::{Delivery, GmCommand};
use serde::Deserialize;
use serde_json::{Value, json};
use std::{
    io::{self, BufRead, BufReader, Write},
    net::{SocketAddr, TcpStream},
    path::Path,
    time::Duration,
};

const BRIDGE: ([u8; 4], u16) = ([127, 0, 0, 1], 9402);
const BRIDGE_TIMEOUT: Duration = Duration::from_millis(2500);
/// Commands the client console does not know; only the GM bridge runs them.
const BRIDGE_ONLY: [&str; 1] = ["dualskill"];

fn strip_markdown(text: &str) -> String {
    let mut out = String::new();
    let mut rest = text;
    // `[label](url)` -> `label`
    while let Some(start) = rest.find('[') {
        out.push_str(&rest[..start]);
        let after = &rest[start + 1..];
        match after
            .find("](")
            .and_then(|mid| after[mid..].find(')').map(|end| (mid, mid + end)))
        {
            Some((mid, end)) => {
                out.push_str(&after[..mid]);
                rest = &after[end + 1..];
            }
            None => {
                out.push('[');
                rest = after;
            }
        }
    }
    out.push_str(rest);
    out.replace('`', "").replace("\\|", "|").trim().to_string()
}

/// Splits a Markdown table row on `|`, keeping escaped `\|` inside cells.
fn cells(line: &str) -> Vec<String> {
    let mut cells = Vec::new();
    let mut cell = String::new();
    let mut chars = line.trim().trim_matches('|').chars().peekable();
    while let Some(c) = chars.next() {
        match c {
            '\\' if chars.peek() == Some(&'|') => {
                cell.push_str("\\|");
                chars.next();
            }
            '|' => cells.push(std::mem::take(&mut cell)),
            _ => cell.push(c),
        }
    }
    cells.push(cell);
    cells.into_iter().map(|c| c.trim().to_string()).collect()
}

/// Parses the command tables: `| \`name\` | description | params | example |`
/// under `### Category` headings.
pub fn parse_catalog(markdown: &str) -> Vec<GmCommand> {
    let mut commands = Vec::new();
    let mut category = "General".to_string();
    for line in markdown.lines() {
        let line = line.trim();
        if let Some(title) = line.strip_prefix("### ") {
            category = title.trim().to_string();
            continue;
        }
        if !line.starts_with("| `") {
            continue;
        }
        let cols = cells(line);
        if cols.len() < 4 {
            continue;
        }
        let name = cols[0].trim_matches('`').trim();
        if name.is_empty() {
            continue;
        }
        let params = strip_markdown(&cols[2]);
        let summary = if params.is_empty() || params == "-" || params == "\u{2014}" {
            strip_markdown(&cols[1])
        } else {
            format!(
                "{}. Params: {params}",
                strip_markdown(&cols[1]).trim_end_matches('.')
            )
        };
        let example = strip_markdown(&cols[3]);
        let example = example
            .split(" / ")
            .next()
            .unwrap_or_default()
            .trim()
            .to_string();
        commands.push(
            GmCommand::new(&format!("%{name}"), &category, &summary, Delivery::Remote)
                .example(&example),
        );
    }
    if !commands.iter().any(|c| c.name == "%dualskill") {
        commands.push(
            GmCommand::new(
                "%dualskill",
                "Skills & Buffs",
                "Activate or extend the Dual Skill duration directly. Params: [days=30]",
                Delivery::Remote,
            )
            .example("%dualskill 30"),
        );
    }
    commands
}

pub fn load_catalog(path: &Path) -> Vec<GmCommand> {
    std::fs::read_to_string(path)
        .map(|text| parse_catalog(&text))
        .unwrap_or_default()
}

#[derive(Clone, Debug, Deserialize)]
pub struct BridgePlayer {
    pub char_id: i64,
    pub name: String,
    #[serde(default)]
    pub client_port: u16,
}

#[derive(Debug, Default, Deserialize)]
pub struct BridgeStatus {
    #[serde(default)]
    pub ok: bool,
    #[serde(default)]
    pub players: Vec<BridgePlayer>,
    #[serde(default)]
    pub live_commands: Vec<String>,
}

#[derive(Debug, Deserialize)]
pub struct Reply {
    #[serde(default)]
    pub ok: bool,
    #[serde(default)]
    pub message: String,
}

fn bridge(payload: &Value) -> io::Result<String> {
    let mut stream = TcpStream::connect_timeout(&SocketAddr::from(BRIDGE), BRIDGE_TIMEOUT)?;
    stream.set_read_timeout(Some(BRIDGE_TIMEOUT))?;
    stream.write_all(format!("{payload}\n").as_bytes())?;
    let mut line = String::new();
    BufReader::new(stream).read_line(&mut line)?;
    if line.trim().is_empty() {
        return Err(io::Error::other("Empty response from the server."));
    }
    Ok(line)
}

pub fn status() -> io::Result<BridgeStatus> {
    serde_json::from_str(&bridge(&json!({ "action": "status" }))?).map_err(io::Error::from)
}

fn bridge_exec(command: &str, char_id: Option<i64>) -> Reply {
    match bridge(&json!({ "action": "exec", "command": command, "char_id": char_id })) {
        Ok(line) => serde_json::from_str(&line).unwrap_or_else(|e| Reply {
            ok: false,
            message: e.to_string(),
        }),
        Err(e) => Reply {
            ok: false,
            message: format!("Server GM bridge offline ({e})."),
        },
    }
}

fn channel_message(code: usize) -> &'static str {
    match code {
        1 => "Executed in the client.",
        2 => {
            "GM mode is off for this client (enable the GM console in Patches & Hacks, then relog)."
        }
        3 => "The character is not in the game yet.",
        4 => "The client hook could not resolve its runtime functions (see hook_log.txt).",
        5 => "The command raised an exception in the client (see hook_log.txt).",
        _ => "The client rejected the message.",
    }
}

/// Runs one command for `target` (a character name, or the only online
/// character). Console commands go through the client's GM channel, exactly
/// as if typed in chat; the bridge runs launcher-only commands and stands in
/// when the client has no channel.
pub fn run(command: &str, target: Option<&str>) -> Reply {
    let text = command.trim().trim_start_matches('%').trim();
    let Some(name) = text.split_whitespace().next().map(str::to_ascii_lowercase) else {
        return Reply {
            ok: false,
            message: "Empty command.".into(),
        };
    };
    let status = status().unwrap_or_default();
    let player = match target {
        Some(target) => status.players.iter().find(|p| p.name == target),
        None if status.players.len() == 1 => status.players.first(),
        None => None,
    };
    let char_id = player.map(|p| p.char_id);
    if BRIDGE_ONLY.contains(&name.as_str()) {
        return bridge_exec(text, char_id);
    }
    let live = status
        .live_commands
        .iter()
        .any(|c| c.eq_ignore_ascii_case(&name));
    if target.is_none() && status.players.len() > 1 {
        return Reply {
            ok: false,
            message: "Several characters are online; select the target character.".into(),
        };
    }
    let channels = win::gm_channels();
    let pid = player
        .and_then(|p| win::pid_for_local_port(p.client_port))
        .filter(|pid| channels.contains_key(pid))
        .or_else(|| {
            (player.is_none() && channels.len() == 1).then(|| *channels.keys().next().unwrap())
        });
    let Some(hwnd) = pid.and_then(|pid| channels.get(&pid)) else {
        if live {
            return bridge_exec(text, char_id);
        }
        return Reply {
            ok: false,
            message: if channels.is_empty() {
                "No running client with the GM channel (start the game; rebuild the hook if it is old).".into()
            } else {
                "The selected character has no client with the GM channel.".into()
            },
        };
    };
    match win::send_gm_channel(*hwnd, text) {
        Ok(code) => Reply {
            ok: code == 1,
            message: channel_message(code).into(),
        },
        Err(error) if error.raw_os_error() == Some(5) => Reply {
            ok: false,
            message: "Windows blocked the command because the client runs as administrator. Rebuild and deploy the hook, then restart the client.".into(),
        },
        Err(_) => Reply {
            ok: false,
            message: "The client did not answer in time.".into(),
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn catalog_rows_parse() {
        let doc = "### Economy\n| Command | Description | Params | Example |\n|---|---|---|---|\n\
            | `lv` | Change character level | `<level>` (`1`\u{2013}`60`) | `%lv 20` |\n\
            | `attack` | Override attack | `<value \\| off>` | `%attack 9999` / `%attack off` |\n\
            | `help` | Show [help](x.md) | \u{2014} | [`%help`](x.md) |\n";
        let catalog = parse_catalog(doc);
        assert_eq!(catalog[0].name, "%lv");
        assert_eq!(catalog[0].category, "Economy");
        assert_eq!(catalog[0].example, "%lv 20");
        assert!(
            catalog[0]
                .summary
                .ends_with("Params: <level> (1\u{2013}60)")
        );
        assert!(catalog[1].summary.contains("<value | off>"));
        assert_eq!(catalog[1].example, "%attack 9999");
        assert_eq!(catalog[2].summary, "Show help");
        assert_eq!(catalog[2].example, "%help");
        assert!(catalog.iter().any(|c| c.name == "%dualskill"));
    }

    #[test]
    fn repository_catalog_loads() {
        let doc = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../docs/GM_COMMANDS.md");
        assert!(load_catalog(&doc).len() > 100);
    }
}
