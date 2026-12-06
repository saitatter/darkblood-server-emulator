// SPDX-License-Identifier: AGPL-3.0-only
//! Repository and client locations, matching the Python tools.

use std::{
    env, io,
    path::{Path, PathBuf},
};

#[derive(Clone, Debug)]
pub struct Paths {
    pub root: PathBuf,
    pub client_dir: PathBuf,
    pub client_exe: PathBuf,
    pub client_dll: PathBuf,
    pub hook_build: PathBuf,
    pub hook_dll: PathBuf,
    pub options_ini: PathBuf,
    pub options_schema: PathBuf,
    pub gm_doc: PathBuf,
    pub gm_pins: PathBuf,
    pub icon: PathBuf,
    pub emblem: PathBuf,
    pub server_log: PathBuf,
}

impl Paths {
    /// Finds the repository (or portable install) root: the nearest ancestor
    /// of the working directory or executable that holds `run_server.py` or
    /// `assets/launcher/options.json`.
    pub fn discover() -> io::Result<Self> {
        let is_root = |dir: &Path| {
            dir.join("Cargo.toml").is_file() || dir.join("assets/launcher/options.json").is_file()
        };
        let mut starts = vec![env::current_dir()?];
        if let Some(dir) = env::current_exe()?.parent() {
            starts.push(dir.to_path_buf());
        }
        let root = starts
            .iter()
            .find_map(|start| {
                start
                    .ancestors()
                    .find(|dir| is_root(dir))
                    .map(Path::to_path_buf)
            })
            .ok_or_else(|| {
                io::Error::new(
                    io::ErrorKind::NotFound,
                    "Run the launcher from the darkblood-server-emulator folder.",
                )
            })?;
        Ok(Self::at(root))
    }

    pub fn at(root: PathBuf) -> Self {
        let client_dir = root.join("research").join("client");
        let options_ini = env::var_os("DARKBLOOD_OPTIONS")
            .map(PathBuf::from)
            .unwrap_or_else(|| client_dir.join("darkblood_options.ini"));
        Self {
            client_exe: client_dir.join("DarkBlood.exe"),
            client_dll: client_dir.join("steam_api.dll"),
            hook_build: root.join("client_hook").join("build.bat"),
            hook_dll: root.join("client_hook").join("steam_api.dll"),
            options_schema: root.join("assets").join("launcher").join("options.json"),
            gm_doc: root.join("docs").join("GM_COMMANDS.md"),
            gm_pins: root.join("data").join("gm_pins.json"),
            icon: root.join("assets").join("ui").join("darkblood.ico"),
            emblem: root.join("assets").join("ui").join("darkblood.png"),
            server_log: root.join("logs").join("launcher_server.log"),
            options_ini,
            client_dir,
            root,
        }
    }

    /// `path` relative to the root, with forward slashes, for display.
    pub fn display(&self, path: &Path) -> String {
        path.strip_prefix(&self.root)
            .unwrap_or(path)
            .to_string_lossy()
            .replace('\\', "/")
    }
}
