//! Helpers to build real repositories with the `git` CLI in tests.

#![allow(dead_code, reason = "each test file uses a different subset")]

use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicU32, Ordering};

static CLOCK: AtomicU32 = AtomicU32::new(0);

/// Runs git in `dir` with a fixed identity, English messages and increasing dates, and returns stdout.
pub fn git(dir: &Path, args: &[&str]) -> String {
    let date = format!("@{} +0000", 1_700_000_000 + CLOCK.fetch_add(60, Ordering::Relaxed));
    let output = Command::new("git")
        .args([
            "-c",
            "user.name=Test",
            "-c",
            "user.email=test@example.com",
            "-c",
            "init.defaultBranch=main",
        ])
        .args(["-c", "advice.detachedHead=false"])
        .args(args)
        .current_dir(dir)
        .env("GIT_AUTHOR_DATE", &date)
        .env("GIT_COMMITTER_DATE", &date)
        .env("LC_ALL", "C")
        .env("LANGUAGE", "C")
        .output()
        .expect("git must be installed to run these tests");
    assert!(
        output.status.success(),
        "git {args:?} failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    String::from_utf8_lossy(&output.stdout).trim().to_owned()
}

pub fn commit(dir: &Path, message: &str) -> String {
    git(dir, &["commit", "-q", "--allow-empty", "-m", message]);
    git(dir, &["rev-parse", "HEAD"])
}

/// Commits a file with the given content.
pub fn commit_file(dir: &Path, file: &str, content: &str, message: &str) -> String {
    std::fs::write(dir.join(file), content).unwrap();
    git(dir, &["add", file]);
    commit(dir, message)
}

/// A new repository with one commit on `main`, inside its own temporary folder.
pub struct Repo {
    _tmp: tempfile::TempDir,
    pub root: PathBuf,
    pub path: PathBuf,
}

pub fn repo() -> Repo {
    let tmp = tempfile::tempdir().unwrap();
    let root = tmp.path().to_path_buf();
    let path = root.join("repo");
    std::fs::create_dir(&path).unwrap();
    git(&path, &["init", "-q"]);
    commit(&path, "first");
    Repo { _tmp: tmp, root, path }
}

/// Adds a remote named `origin` (never fetched) and sets `refs/remotes/origin/<branch>` to `commit`,
/// as a fetch would.
pub fn fake_remote_branch(dir: &Path, branch: &str, commit: &str) {
    if git(dir, &["remote"]).lines().all(|r| r != "origin") {
        git(dir, &["remote", "add", "origin", "https://example.invalid/repo.git"]);
    }
    git(dir, &["update-ref", &format!("refs/remotes/origin/{branch}"), commit]);
}
