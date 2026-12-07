// SPDX-License-Identifier: AGPL-3.0-only

use std::{fs, path::Path};

use emu_launcher_core::changelog::{CommitEntry, load_git_log, parse_log};

pub fn load(root: &Path, limit: usize) -> (String, Vec<CommitEntry>) {
    if root.join(".git").exists() {
        return load_git_log(root, limit);
    }

    let Ok(file) = fs::read_to_string(root.join("release_changelog.txt")) else {
        return ("release".to_owned(), Vec::new());
    };
    let (release, log) = file.split_once('\n').unwrap_or((&file, ""));
    let entries = parse_log(log).into_iter().take(limit).collect();
    (release.trim().to_owned(), entries)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::process::Command;

    fn git(root: &Path, args: &[&str]) {
        let output = Command::new("git")
            .current_dir(root)
            .args(args)
            .output()
            .unwrap();
        assert!(
            output.status.success(),
            "git {args:?}: {}",
            String::from_utf8_lossy(&output.stderr)
        );
    }

    #[test]
    fn portable_installation_uses_only_its_bundled_changelog() {
        let temp = tempfile::tempdir().unwrap();
        let checkout = temp.path();
        git(checkout, &["init", "-q"]);
        git(
            checkout,
            &[
                "-c",
                "user.name=Test Author",
                "-c",
                "user.email=author@example.com",
                "-c",
                "commit.gpgsign=false",
                "commit",
                "--allow-empty",
                "-qm",
                "fix: parent repository entry",
            ],
        );
        let (_, local) = load(checkout, 1);
        assert_eq!(local[0].summary, "parent repository entry");

        let portable = checkout.join("portable");
        fs::create_dir(&portable).unwrap();
        assert!(load(&portable, 1).1.is_empty());

        fs::write(
            portable.join("release_changelog.txt"),
            concat!(
                "v0.2.0\r\n",
                "aabbccd\x1f2026-12-07\x1fTest Author\x1ffix(launcher): bundle notes\r\n",
                "1122334\x1f2026-12-06\x1fTest Author\x1fdocs: update guide\r\n",
            ),
        )
        .unwrap();
        let (version, bundled) = load(&portable, 1);
        assert_eq!(version, "v0.2.0");
        assert_eq!(bundled.len(), 1);
        assert_eq!(bundled[0].kind, "fix");
        assert_eq!(bundled[0].scope, "launcher");
        assert_eq!(bundled[0].summary, "bundle notes");
    }
}
