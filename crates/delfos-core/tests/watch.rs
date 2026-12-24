//! Watching real repositories for changes, and the fingerprint that tells a real change from a rewrite (spec 0016).

mod common;

use std::path::Path;
use std::sync::mpsc::{self, Receiver};
use std::time::Duration;

use common::{commit, commit_file, git, repo};
use delfos_core::{RepoWatcher, load, refs_state, watch};

/// Long enough for the slowest CI machine to tell a change; the watcher itself waits 300 ms of quiet.
const NOTICED: Duration = Duration::from_secs(10);
/// How long to wait to be sure nothing was told.
const SILENCE: Duration = Duration::from_millis(1500);

fn watching(path: &Path) -> (RepoWatcher, Receiver<()>) {
    let (tx, rx) = mpsc::channel();
    let watcher = watch(path, move || {
        let _ = tx.send(());
    })
    .unwrap();
    (watcher, rx)
}

#[test]
fn a_commit_from_outside_is_noticed() {
    let r = repo();
    let (_watcher, changes) = watching(&r.path);
    commit(&r.path, "second");
    assert!(changes.recv_timeout(NOTICED).is_ok(), "the commit was not noticed");
}

#[test]
fn many_references_written_at_once_are_noticed_once() {
    let r = repo();
    let tip = git(&r.path, &["rev-parse", "HEAD"]);
    let (_watcher, changes) = watching(&r.path);

    let mut names: Vec<String> = (0..40).map(|i| format!("refs/tags/t{i}")).collect();
    names.push("refs/heads/many".into());
    let stdin: Vec<String> = names.iter().map(|name| format!("create {name} {tip}")).collect();
    let script = r.root.join("refs.txt");
    std::fs::write(&script, stdin.join("\n") + "\n").unwrap();
    // One transaction, as a fetch writes them. The `git` helper gives no input, so this one reads it from the file.
    let written = std::process::Command::new("git")
        .args(["update-ref", "--stdin"])
        .current_dir(&r.path)
        .stdin(std::fs::File::open(&script).unwrap())
        .status()
        .unwrap();
    assert!(written.success());

    assert!(changes.recv_timeout(NOTICED).is_ok(), "the references were not noticed");
    assert!(
        changes.recv_timeout(SILENCE).is_err(),
        "one write was told more than once"
    );
}

#[test]
fn a_switch_in_another_worktree_is_noticed() {
    let r = repo();
    let wt = r.root.join("wt");
    git(
        &r.path,
        &["worktree", "add", "-q", "-b", "feature/wt", wt.to_str().unwrap()],
    );
    let before = refs_state(&r.path).unwrap();
    let (_watcher, changes) = watching(&r.path);

    git(&wt, &["switch", "-q", "--detach"]);
    assert!(
        changes.recv_timeout(NOTICED).is_ok(),
        "the switch in the worktree was not noticed"
    );
    assert_ne!(refs_state(&r.path).unwrap(), before);
}

#[test]
fn a_linked_worktree_is_watched_through_the_common_folder() {
    let r = repo();
    let wt = r.root.join("wt");
    git(
        &r.path,
        &["worktree", "add", "-q", "-b", "feature/wt", wt.to_str().unwrap()],
    );
    let (_watcher, changes) = watching(&wt);

    commit(&r.path, "in the main worktree");
    assert!(
        changes.recv_timeout(NOTICED).is_ok(),
        "a commit on main was not noticed from the worktree"
    );
}

#[test]
fn the_index_and_the_working_tree_are_not_noticed() {
    let r = repo();
    let (_watcher, changes) = watching(&r.path);

    std::fs::write(r.path.join("new.txt"), "new").unwrap();
    git(&r.path, &["add", "new.txt"]);
    git(&r.path, &["status", "--short"]);
    assert!(
        changes.recv_timeout(SILENCE).is_err(),
        "the index was taken for a change"
    );
}

#[test]
fn the_history_keeps_the_fingerprint_it_was_read_with() {
    let r = repo();
    let history = load(&r.path).unwrap();
    assert_eq!(history.refs, refs_state(&r.path).unwrap());

    commit(&r.path, "second");
    assert_ne!(history.refs, refs_state(&r.path).unwrap());
}

#[test]
fn packing_the_references_keeps_the_fingerprint() {
    let r = repo();
    git(&r.path, &["branch", "-q", "dev"]);
    git(&r.path, &["tag", "v1"]);
    commit_file(&r.path, "a.txt", "one", "add a");
    std::fs::write(r.path.join("a.txt"), "two").unwrap();
    git(&r.path, &["stash", "-q"]);
    let before = refs_state(&r.path).unwrap();

    git(&r.path, &["pack-refs", "--all"]);
    git(&r.path, &["gc", "-q"]);
    assert_eq!(refs_state(&r.path).unwrap(), before);
}

#[test]
fn a_stash_is_noticed() {
    let r = repo();
    commit_file(&r.path, "a.txt", "one", "add a");
    let before = refs_state(&r.path).unwrap();
    let (_watcher, changes) = watching(&r.path);

    std::fs::write(r.path.join("a.txt"), "two").unwrap();
    git(&r.path, &["stash", "-q"]);
    assert!(changes.recv_timeout(NOTICED).is_ok(), "the stash was not noticed");
    assert_ne!(refs_state(&r.path).unwrap(), before);

    git(&r.path, &["stash", "pop", "-q"]);
    assert!(changes.recv_timeout(NOTICED).is_ok(), "the pop was not noticed");
    assert_eq!(refs_state(&r.path).unwrap(), before);
}

#[test]
fn dropping_an_older_stash_is_noticed() {
    let r = repo();
    commit_file(&r.path, "a.txt", "one", "add a");
    for content in ["two", "three"] {
        std::fs::write(r.path.join("a.txt"), content).unwrap();
        git(&r.path, &["stash", "-q"]);
    }
    let latest = git(&r.path, &["rev-parse", "refs/stash"]);
    let before = refs_state(&r.path).unwrap();
    let (_watcher, changes) = watching(&r.path);

    git(&r.path, &["stash", "drop", "-q", "stash@{1}"]);
    assert_eq!(git(&r.path, &["rev-parse", "refs/stash"]), latest);
    assert!(changes.recv_timeout(NOTICED).is_ok(), "the drop was not noticed");
    assert_ne!(refs_state(&r.path).unwrap(), before);
}

#[test]
fn the_configuration_changes_the_fingerprint() {
    let r = repo();
    let before = refs_state(&r.path).unwrap();
    git(&r.path, &["config", "branch.main.description", "the main line"]);
    assert_ne!(refs_state(&r.path).unwrap(), before);
}
