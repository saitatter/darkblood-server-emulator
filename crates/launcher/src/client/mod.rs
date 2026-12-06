// SPDX-License-Identifier: AGPL-3.0-only
//! Client staging, hook deployment and multibox launching.

pub mod win;

use crate::paths::Paths;
use emu_launcher_core::{ClientLauncher, LaunchRequest, process::hide_console};
use sha2::{Digest, Sha256};
use std::{
    fs, io,
    path::Path,
    process::{Child, Command},
    sync::{Arc, Mutex},
    thread,
    time::Duration,
};

/// SHA-256 of the supported client, Steam build 1.6.5#0.
pub const CLIENT_SHA256: &str = "a82ae3d71b596418c1f3593cb63d3f9746318d452143c2e88f6ebbaff339c931";
const CLIENT_EXE: &str = "DarkBlood.exe";
const LAUNCH_GAP: Duration = Duration::from_millis(2500);

pub fn sha256_hex(path: &Path) -> io::Result<String> {
    let digest = Sha256::digest(fs::read(path)?);
    Ok(digest.iter().map(|b| format!("{b:02x}")).collect())
}

/// The header badge: text and whether it is a warning.
pub enum ClientState {
    Missing,
    HookMissing,
    HashMismatch,
    Ready,
}

pub fn client_state(paths: &Paths) -> ClientState {
    if !paths.client_exe.is_file() {
        ClientState::Missing
    } else if !paths.client_dll.is_file() {
        ClientState::HookMissing
    } else if sha256_hex(&paths.client_exe).is_ok_and(|hash| hash != CLIENT_SHA256) {
        ClientState::HashMismatch
    } else {
        ClientState::Ready
    }
}

/// Installs `client_hook/steam_api.dll` in the client folder, backing up the
/// original once. Returns whether a new copy was written.
pub fn ensure_hook_deployed(paths: &Paths) -> io::Result<bool> {
    if !paths.hook_dll.is_file() || !paths.client_dir.is_dir() {
        return Ok(false);
    }
    let fresh = fs::read(&paths.hook_dll)?;
    if fs::read(&paths.client_dll).is_ok_and(|current| current == fresh) {
        return Ok(false);
    }
    let backup = paths.client_dir.join("steam_api.dll.bak");
    if paths.client_dll.is_file() && !backup.exists() {
        let _ = fs::copy(&paths.client_dll, &backup);
    }
    match fs::write(&paths.client_dll, fresh) {
        Ok(()) => Ok(true),
        // A running client keeps steam_api.dll mapped; the deployed copy still works.
        Err(e) if e.kind() == io::ErrorKind::PermissionDenied && paths.client_dll.is_file() => {
            Ok(false)
        }
        Err(e) => Err(e),
    }
}

/// Copies the game's root files into `research/client`, links `Data` with a
/// directory junction and deploys the hook. The original folder is untouched.
pub fn stage_client(paths: &Paths, exe: &Path) -> io::Result<()> {
    let exe = exe.canonicalize()?;
    let hash = sha256_hex(&exe)?;
    if hash != CLIENT_SHA256 {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            format!(
                "Unsupported DarkBlood.exe SHA-256 ({}...). Expected {}... (Steam build 1.6.5#0).",
                &hash[..12],
                &CLIENT_SHA256[..12]
            ),
        ));
    }
    let source = exe
        .parent()
        .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidInput, "Invalid client path"))?;
    fs::create_dir_all(&paths.client_dir)?;
    let target = paths.client_dir.canonicalize()?;
    if source == target {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "That folder is already the staged client folder.",
        ));
    }
    for entry in fs::read_dir(source)? {
        let entry = entry?;
        if !entry.file_type()?.is_file() {
            continue;
        }
        let name = entry.file_name();
        if name.to_string_lossy().eq_ignore_ascii_case("steam_api.dll") {
            let backup = target.join("steam_api.dll.bak");
            if !backup.exists() {
                fs::copy(entry.path(), backup)?;
            }
        } else {
            fs::copy(entry.path(), target.join(name))?;
        }
    }
    let data = source.join("Data");
    let link = target.join("Data");
    if data.is_dir() && !link.exists() {
        let mut command = Command::new("cmd.exe");
        command.args(["/c", "mklink", "/J"]).arg(&link).arg(&data);
        hide_console(&mut command);
        let output = command.output()?;
        if !output.status.success() {
            return Err(io::Error::other(format!(
                "Failed to link the Data junction: {}",
                String::from_utf8_lossy(&output.stderr).trim()
            )));
        }
    }
    ensure_hook_deployed(paths).map(|_| ())
}

/// Builds the hook with `client_hook/build.bat` when present, then deploys it.
pub fn build_and_deploy_hook(paths: &Paths) -> io::Result<String> {
    if paths.hook_build.is_file() {
        let mut command = Command::new("cmd.exe");
        command
            .arg("/c")
            .arg(&paths.hook_build)
            .current_dir(paths.hook_build.parent().unwrap_or(&paths.root));
        hide_console(&mut command);
        let output = command.output()?;
        if !output.status.success() {
            let text = String::from_utf8_lossy(if output.stderr.is_empty() {
                &output.stdout
            } else {
                &output.stderr
            })
            .into_owned();
            let last = text.lines().last().unwrap_or("Build failed").to_string();
            return Err(io::Error::other(format!("Build failed: {last}")));
        }
    } else if !paths.hook_dll.is_file() {
        return Err(io::Error::new(
            io::ErrorKind::NotFound,
            "No hook build script or prebuilt hook DLL.",
        ));
    }
    fs::create_dir_all(&paths.client_dir)?;
    fs::copy(&paths.hook_dll, &paths.client_dll).map_err(|e| {
        io::Error::new(
            e.kind(),
            format!("Could not copy the hook (close the running game first): {e}"),
        )
    })?;
    Ok(format!(
        "Built and deployed {}",
        paths.display(&paths.client_dll)
    ))
}

/// Launched clients. Clones share the same process list, so a clone can
/// launch on a background thread while the window polls `running`.
#[derive(Clone)]
pub struct Clients {
    paths: Paths,
    children: Arc<Mutex<Vec<Child>>>,
}

impl Clients {
    pub fn new(paths: Paths) -> Self {
        Self {
            paths,
            children: Arc::default(),
        }
    }

    fn release_running(&self) {
        for pid in win::processes_named(CLIENT_EXE) {
            let _ = win::release_instance_mutexes(pid);
        }
    }
}

impl ClientLauncher for Clients {
    /// Launches one client per account, tiling them when there are several.
    /// Blocks for 2.5 s between clients while each creates its mutexes.
    fn launch(&mut self, request: &LaunchRequest) -> io::Result<Vec<u32>> {
        let exe = &self.paths.client_exe;
        if !exe.is_file() {
            return Err(io::Error::new(
                io::ErrorKind::NotFound,
                format!("Client executable not found: {}", self.paths.display(exe)),
            ));
        }
        ensure_hook_deployed(&self.paths)?;
        if !self.paths.client_dll.is_file() {
            return Err(io::Error::new(
                io::ErrorKind::NotFound,
                "Hook DLL not deployed; use Build & Deploy Hook.",
            ));
        }
        self.release_running();
        let count = request.accounts.len();
        let rects = (count > 1).then(|| win::tile_rects(win::work_area(), count));
        let mut ids = Vec::with_capacity(count);
        for (index, account) in request.accounts.iter().enumerate() {
            let mut command = Command::new(exe);
            command
                .current_dir(&self.paths.client_dir)
                .args(&request.args)
                .env("__COMPAT_LAYER", "RunAsInvoker")
                .env("DARKBLOOD_ACCOUNT", account);
            if let Some((x, y, w, h)) = rects.as_ref().map(|r| r[index]) {
                command.env("DARKBLOOD_WINDOW_RECT", format!("{x},{y},{w},{h}"));
            }
            let child = command.spawn()?;
            let pid = child.id();
            self.children.lock().unwrap().push(child);
            ids.push(pid);
            if index + 1 < count {
                thread::sleep(LAUNCH_GAP);
                let _ = win::release_instance_mutexes(pid);
            }
        }
        Ok(ids)
    }

    fn running(&mut self) -> usize {
        let mut children = self.children.lock().unwrap();
        children.retain_mut(|child| matches!(child.try_wait(), Ok(None)));
        children.len()
    }

    fn stop_all(&mut self) -> io::Result<()> {
        let mut last_error = None;
        for child in self.children.lock().unwrap().iter_mut() {
            if let Err(error) = child.kill()
                && !matches!(child.try_wait(), Ok(Some(_)))
            {
                last_error = Some(error);
            }
        }
        last_error.map_or(Ok(()), Err)
    }
}
