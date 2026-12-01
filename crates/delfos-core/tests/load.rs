//! Loads real repositories created with the `git` CLI.

use std::path::Path;
use std::process::Command;

use delfos_core::{RefKind, load};

fn git(dir: &Path, args: &[&str]) {
    let status = Command::new("git")
        .args([
            "-c",
            "user.name=Test",
            "-c",
            "user.email=test@example.com",
            "-c",
            "init.defaultBranch=main",
        ])
        .args(args)
        .current_dir(dir)
        .env("GIT_AUTHOR_DATE", "2024-01-01T00:00:00Z")
        .status()
        .expect("git must be installed to run these tests");
    assert!(status.success(), "git {args:?} failed");
}

fn commit(dir: &Path, msg: &str, date: &str) {
    let status = Command::new("git")
        .args(["-c", "user.name=Test", "-c", "user.email=test@example.com"])
        .args(["commit", "--allow-empty", "-q", "-m", msg])
        .current_dir(dir)
        .env("GIT_AUTHOR_DATE", date)
        .env("GIT_COMMITTER_DATE", date)
        .status()
        .unwrap();
    assert!(status.success());
}

#[test]
fn feature_branch_merged_into_main() {
    let tmp = tempfile::tempdir().unwrap();
    let dir = tmp.path();
    git(dir, &["init", "-q"]);
    commit(dir, "first", "2024-01-01T10:00:00Z");
    git(dir, &["checkout", "-q", "-b", "feature"]);
    commit(dir, "feature work", "2024-01-02T10:00:00Z");
    git(dir, &["checkout", "-q", "main"]);
    commit(dir, "main work", "2024-01-03T10:00:00Z");
    let status = Command::new("git")
        .args(["-c", "user.name=Test", "-c", "user.email=test@example.com"])
        .args(["merge", "-q", "--no-ff", "feature", "-m", "merge feature"])
        .current_dir(dir)
        .env("GIT_COMMITTER_DATE", "2024-01-04T10:00:00Z")
        .env("GIT_AUTHOR_DATE", "2024-01-04T10:00:00Z")
        .status()
        .unwrap();
    assert!(status.success());
    git(dir, &["tag", "v1"]);

    let history = load(dir).unwrap();
    let summaries: Vec<&str> = history.rows.iter().map(|r| r.summary.as_str()).collect();
    assert_eq!(summaries, ["merge feature", "main work", "feature work", "first"]);
    assert_eq!(history.max_lanes, 2);

    let top = &history.rows[0];
    assert!(top.is_head && top.is_merge);
    assert_eq!(top.author, "Test");
    let labels: Vec<(&str, RefKind, bool)> = top.refs.iter().map(|r| (r.name.as_str(), r.kind, r.current)).collect();
    assert_eq!(labels, [("main", RefKind::Local, true), ("v1", RefKind::Tag, false)]);

    let feature = &history.rows[2];
    assert_eq!(feature.lane, 1);
    assert_eq!(feature.refs[0].name, "feature");
    assert_eq!(history.head.as_ref().unwrap().branch.as_deref(), Some("main"));
}

#[test]
fn empty_repository_has_no_rows() {
    let tmp = tempfile::tempdir().unwrap();
    git(tmp.path(), &["init", "-q"]);
    let history = load(tmp.path()).unwrap();
    assert!(history.rows.is_empty());
    assert!(history.head.is_none());
}

#[test]
fn not_a_repository_is_an_error() {
    let tmp = tempfile::tempdir().unwrap();
    assert!(load(tmp.path()).is_err());
}
