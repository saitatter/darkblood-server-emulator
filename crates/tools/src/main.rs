// SPDX-License-Identifier: AGPL-3.0-only
//! `darkblood-tools` CLI: JPK archive extractor, JPK cipher, `jhash`, asset verification, and headless server probe.

mod jpk;

use std::env;
use std::fs;
use std::net::SocketAddr;
use std::path::PathBuf;
use std::process;

use darkblood_assets::GameData;
use darkblood_crypto::{decrypt_jpk_blob, encrypt_jpk_blob};
use darkblood_protocol::jhash;
use darkblood_protocol::messages::lobby::AuthenticateGameUserAck;
use darkblood_server::handlers::lobby::OPCODE_AUTH_REQ;
use darkblood_server::headless::HeadlessClient;

#[tokio::main]
async fn main() {
    let args: Vec<String> = env::args().skip(1).collect();
    if args.is_empty() {
        print_usage();
        process::exit(1);
    }

    match args[0].as_str() {
        "jhash" => {
            for text in &args[1..] {
                let h = jhash(text);
                println!("{text}\t0x{h:08X}\t{h}\t{}", h as i32);
            }
        }
        "verify-assets" => {
            let dir = args
                .get(1)
                .map(PathBuf::from)
                .unwrap_or_else(|| PathBuf::from("assets"));
            match GameData::load(&dir) {
                Ok(gd) => {
                    println!(
                        "OK {}: opcodes={}, results={}, items={}, quests={}, skills={}, monsters={}, maps={}",
                        dir.display(),
                        gd.opcodes.len(),
                        gd.result_codes.len(),
                        gd.items.fields.len(),
                        gd.quests.quests.len(),
                        gd.skills.skills.len(),
                        gd.world.monsters.len(),
                        gd.world.dungeon_maps.len()
                    );
                }
                Err(e) => {
                    eprintln!("Asset verification failed: {e}");
                    process::exit(1);
                }
            }
        }
        "jpk-list" => {
            let Some(path) = args.get(1) else {
                eprintln!("Usage: darkblood-tools jpk-list <archive.jpk>");
                process::exit(1);
            };
            let arc = jpk::JpkArchive::open(path).unwrap_or_else(|e| {
                eprintln!("open {path}: {e}");
                process::exit(1);
            });
            println!(
                "{path}: {} entries (encrypted={})",
                arc.entries.len(),
                arc.encrypted
            );
            for e in &arc.entries {
                println!("  {}\t{} bytes", e.name, e.size);
            }
        }
        "jpk-extract" => {
            if args.len() < 3 {
                eprintln!("Usage: darkblood-tools jpk-extract <archive.jpk> <out_dir>");
                process::exit(1);
            }
            let arc = jpk::JpkArchive::open(&args[1]).unwrap_or_else(|e| {
                eprintln!("open {}: {e}", args[1]);
                process::exit(1);
            });
            let out_dir = PathBuf::from(&args[2]);
            let mut ok = 0usize;
            for e in &arc.entries {
                if let Ok(data) = arc.extract_entry(e) {
                    let rel = e.name.replace('\\', "/");
                    let dest = out_dir.join(rel.trim_start_matches('/'));
                    if let Some(p) = dest.parent() {
                        let _ = fs::create_dir_all(p);
                    }
                    if fs::write(&dest, data).is_ok() {
                        ok += 1;
                    }
                }
            }
            println!(
                "Extracted {ok}/{} entries into {}",
                arc.entries.len(),
                args[2]
            );
        }
        "jpk-decrypt" | "jpk-encrypt" => {
            if args.len() < 3 {
                eprintln!("Usage: darkblood-tools {} <input> <output>", args[0]);
                process::exit(1);
            }
            let data = fs::read(&args[1]).unwrap_or_else(|e| {
                eprintln!("read {}: {e}", args[1]);
                process::exit(1);
            });
            let out = if args[0] == "jpk-decrypt" {
                decrypt_jpk_blob(&data)
            } else {
                encrypt_jpk_blob(&data)
            };
            fs::write(&args[2], out).unwrap_or_else(|e| {
                eprintln!("write {}: {e}", args[2]);
                process::exit(1);
            });
            println!("Wrote {} ({} bytes)", args[2], data.len());
        }
        "probe" => {
            let addr_str = args.get(1).map(String::as_str).unwrap_or("127.0.0.1:9400");
            let addr: SocketAddr = addr_str.parse().unwrap_or_else(|e| {
                eprintln!("invalid addr {addr_str}: {e}");
                process::exit(1);
            });
            if let Err(e) = run_probe(addr).await {
                eprintln!("Probe failed: {e}");
                process::exit(1);
            }
        }
        _ => {
            print_usage();
            process::exit(1);
        }
    }
}

async fn run_probe(addr: SocketAddr) -> Result<(), String> {
    let mut client = HeadlessClient::connect(addr).await?;
    let host_id = client.host_id;
    let accept = client.recv_opcode(2).await?;
    client
        .send_event(OPCODE_AUTH_REQ, b"DBACC:ProbeUser;", 1)
        .await?;
    let welcome = client.recv_opcode(AuthenticateGameUserAck::OPCODE).await?;
    let ack = AuthenticateGameUserAck::from_bytes(&welcome.body).map_err(|e| e.to_string())?;
    println!(
        "OK {addr}: host_id={host_id}, accept_opcode={}, auth_result={}, account={}",
        accept.opcode, ack.result, ack.account
    );
    Ok(())
}

fn print_usage() {
    eprintln!(
        "darkblood-tools <subcommand>\n\
         Subcommands:\n\
           jhash <text>...              Compute JHashString values\n\
           verify-assets [assets_dir]   Load and validate all bundled TSV tables\n\
           jpk-decrypt <in> <out>       Decrypt a JPK entry blob\n\
           jpk-encrypt <in> <out>       Encrypt a JPK entry blob\n\
           probe [host:port]            Verify live ProudNet handshake + auth"
    );
}
