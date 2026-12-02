//! Switching branches on real repositories.

mod common;

use common::{commit, commit_file, fake_remote_branch, git, repo};
use delfos_core::{SwitchError, SwitchTarget, Switched, switch_branch};

fn head(dir: &std::path::Path) -> String {
    git(dir, &["symbolic-ref", "--short", "HEAD"])
}

#[test]
fn switches_to_a_local_branch() {
    let r = repo();
    git(&r.path, &["branch", "-q", "feature/a"]);
    let result = switch_branch(&r.path, SwitchTarget::Local("feature/a")).unwrap();
    assert_eq!(
        result,
        Switched {
            branch: "feature/a".into(),
            created: false
        }
    );
    assert_eq!(head(&r.path), "feature/a");
}

#[test]
fn remote_branch_creates_a_tracking_branch() {
    let r = repo();
    let tip = commit(&r.path, "remote work");
    git(&r.path, &["reset", "-q", "--hard", "HEAD~1"]);
    fake_remote_branch(&r.path, "feature/r", &tip);

    let result = switch_branch(&r.path, SwitchTarget::Remote("origin/feature/r")).unwrap();
    assert_eq!(
        result,
        Switched {
            branch: "feature/r".into(),
            created: true
        }
    );
    assert_eq!(head(&r.path), "feature/r");
    assert_eq!(git(&r.path, &["rev-parse", "HEAD"]), tip);
    assert_eq!(
        git(&r.path, &["config", "branch.feature/r.merge"]),
        "refs/heads/feature/r"
    );
}

#[test]
fn remote_branch_with_a_local_one_switches_to_the_local_one() {
    let r = repo();
    let tip = git(&r.path, &["rev-parse", "HEAD"]);
    git(&r.path, &["branch", "-q", "dev"]);
    fake_remote_branch(&r.path, "dev", &tip);
    let result = switch_branch(&r.path, SwitchTarget::Remote("origin/dev")).unwrap();
    assert_eq!(
        result,
        Switched {
            branch: "dev".into(),
            created: false
        }
    );
    assert_eq!(head(&r.path), "dev");
}

#[test]
fn refuses_a_branch_open_in_another_worktree() {
    let r = repo();
    let wt = r.root.join("other");
    git(&r.path, &["worktree", "add", "-q", "-b", "busy", wt.to_str().unwrap()]);
    match switch_branch(&r.path, SwitchTarget::Local("busy")) {
        Err(SwitchError::InOtherWorktree { branch, path }) => {
            assert_eq!(branch, "busy");
            assert!(path.ends_with("other"));
        }
        other => panic!("expected InOtherWorktree, got {other:?}"),
    }
    assert_eq!(head(&r.path), "main");
}

#[test]
fn keeps_local_changes_that_would_be_overwritten() {
    let r = repo();
    commit_file(&r.path, "a.txt", "main version", "a on main");
    git(&r.path, &["switch", "-q", "-c", "other"]);
    commit_file(&r.path, "a.txt", "other version", "a on other");
    git(&r.path, &["switch", "-q", "main"]);
    std::fs::write(r.path.join("a.txt"), "unsaved work").unwrap();

    let err = switch_branch(&r.path, SwitchTarget::Local("other")).unwrap_err();
    assert_eq!(err, SwitchError::LocalChanges(vec!["a.txt".into()]));
    assert_eq!(head(&r.path), "main");
    assert_eq!(std::fs::read_to_string(r.path.join("a.txt")).unwrap(), "unsaved work");
}

#[test]
fn carries_over_changes_that_do_not_conflict() {
    let r = repo();
    commit_file(&r.path, "a.txt", "same", "a");
    git(&r.path, &["branch", "-q", "other"]);
    std::fs::write(r.path.join("a.txt"), "edited").unwrap();

    switch_branch(&r.path, SwitchTarget::Local("other")).unwrap();
    assert_eq!(head(&r.path), "other");
    assert_eq!(std::fs::read_to_string(r.path.join("a.txt")).unwrap(), "edited");
}

#[test]
fn unknown_branches_are_rejected_before_running_git() {
    let r = repo();
    assert_eq!(
        switch_branch(&r.path, SwitchTarget::Local("--orphan")),
        Err(SwitchError::NotFound("--orphan".into()))
    );
    assert_eq!(
        switch_branch(&r.path, SwitchTarget::Remote("origin/nope")),
        Err(SwitchError::NotFound("origin/nope".into()))
    );
}
