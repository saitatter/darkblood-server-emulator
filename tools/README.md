# Tools

The server, launcher and tools are Rust crates (`crates/`). This folder keeps the
scripts that are not part of the workspace.

| Folder | Contents |
| --- | --- |
| `release/` | `package.ps1`: builds the portable release package from `target/release` and `client_hook/steam_api.dll`. The release workflow runs it; it works in Windows PowerShell 5.1 and PowerShell 7. |
| `reverse/` | Binary analysis: `decomp.ps1` + `ghidra/` scripts, `export_citadel_rewards.py`, `export_socket_tables.py` (`luadata.py` reads the Lua 5.1 data files), `debug_client.c` (`build_debugger.bat`). |

## Release packaging

Build the binaries (`cargo build --release --workspace --locked`) and the hook DLL, then run
`powershell -File tools/release/package.ps1 -Tag v<version> -OutDir dist` from the repository root.
The tag must match the workspace version in `Cargo.toml`. The script writes:

- `DarkBlood-Emulator-<version>-windows-x64-portable.zip`: every file under one
  `DarkBlood-Emulator-v<version>/` folder. The launcher is shipped as `DarkBloodLauncher.exe`.
- `SHA256SUMS.txt` and `<zip>.sha256` with the zip's digest.

Two updaters read this package:

- **Rust launcher** (`emu-launcher-core`): looks up the package by name for its version and
  checks it against `SHA256SUMS.txt`. Replaced files are renamed to `*.old` and removed on the
  next start. `data/`, `research/` and `logs/` are never written.
- **Python launcher, v0.7.0-alpha and earlier**: no `manifest.json`, so it falls back to the
  GitHub API, takes the release's only zip and its `.sha256`, strips the top-level folder and
  restarts `DarkBloodLauncher.exe`, which is now the Rust launcher. Keep a single `.zip` per
  release and the top-level folder, or those installs break.

The Rust server sets a Python-era `data/darkblood.db` aside as
`darkblood.db.python-legacy.bak` and starts a fresh database. Characters are not migrated.
