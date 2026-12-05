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
            name: "feature/a".into(),
            created: false,
            detached: false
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
            name: "feature/r".into(),
            created: true,
            detached: false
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
            name: "dev".into(),
            created: false,
            detached: false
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

fn head_commit(dir: &std::path::Path) -> String {
    git(dir, &["rev-parse", "HEAD"])
}

fn is_detached(dir: &std::path::Path) -> bool {
    git(dir, &["rev-parse", "--symbolic-full-name", "HEAD"]) == "HEAD"
}

#[test]
fn switches_to_annotated_and_lightweight_tags() {
    let r = repo();
    let first = head_commit(&r.path);
    git(&r.path, &["tag", "-a", "v1", "-m", "one"]);
    let second = commit(&r.path, "second");
    git(&r.path, &["tag", "v2"]);

    let result = switch_branch(&r.path, SwitchTarget::Tag("v1")).unwrap();
    assert_eq!(
        result,
        Switched {
            name: "v1".into(),
            created: false,
            detached: true
        }
    );
    assert!(is_detached(&r.path));
    assert_eq!(head_commit(&r.path), first);

    // From one tag to another, and back to a branch: nothing is left behind.
    switch_branch(&r.path, SwitchTarget::Tag("v2")).unwrap();
    assert_eq!(head_commit(&r.path), second);
    switch_branch(&r.path, SwitchTarget::Local("main")).unwrap();
    assert_eq!(head(&r.path), "main");
}

#[test]
fn a_tag_named_like_a_branch_checks_out_the_tag() {
    let r = repo();
    let first = head_commit(&r.path);
    git(&r.path, &["tag", "same"]);
    commit(&r.path, "second");
    git(&r.path, &["branch", "-q", "same"]);

    switch_branch(&r.path, SwitchTarget::Tag("same")).unwrap();
    assert!(is_detached(&r.path));
    assert_eq!(head_commit(&r.path), first);
}

#[test]
fn unknown_tags_are_rejected_before_running_git() {
    let r = repo();
    assert_eq!(
        switch_branch(&r.path, SwitchTarget::Tag("--orphan")),
        Err(SwitchError::TagNotFound("--orphan".into()))
    );
    // A branch is not a tag.
    assert_eq!(
        switch_branch(&r.path, SwitchTarget::Tag("main")),
        Err(SwitchError::TagNotFound("main".into()))
    );
    assert_eq!(head(&r.path), "main");
}

#[test]
fn keeps_local_changes_when_switching_to_a_tag() {
    let r = repo();
    commit_file(&r.path, "a.txt", "old version", "a");
    git(&r.path, &["tag", "v1"]);
    commit_file(&r.path, "a.txt", "new version", "a again");
    std::fs::write(r.path.join("a.txt"), "unsaved work").unwrap();

    let err = switch_branch(&r.path, SwitchTarget::Tag("v1")).unwrap_err();
    assert_eq!(err, SwitchError::LocalChanges(vec!["a.txt".into()]));
    assert_eq!(head(&r.path), "main");
    assert_eq!(std::fs::read_to_string(r.path.join("a.txt")).unwrap(), "unsaved work");
}

#[test]
fn never_leaves_the_commits_of_a_detached_head_behind() {
    let r = repo();
    git(&r.path, &["tag", "v1"]);
    switch_branch(&r.path, SwitchTarget::Tag("v1")).unwrap();
    commit(&r.path, "work 1");
    let tip = commit(&r.path, "work 2");

    let err = switch_branch(&r.path, SwitchTarget::Local("main")).unwrap_err();
    assert_eq!(err, SwitchError::WouldLeaveCommits(2));
    assert!(
        err.to_string()
            .contains("2 commits que no están en ninguna rama ni tag")
    );
    assert_eq!(
        switch_branch(&r.path, SwitchTarget::Tag("v1")),
        Err(SwitchError::WouldLeaveCommits(2))
    );
    assert_eq!(head_commit(&r.path), tip);

    // Once a branch holds them, switching is allowed again.
    git(&r.path, &["branch", "-q", "rescued"]);
    switch_branch(&r.path, SwitchTarget::Local("main")).unwrap();
    assert_eq!(head(&r.path), "main");
}

#[test]
fn a_detached_head_inside_a_branch_can_leave() {
    let r = repo();
    let first = head_commit(&r.path);
    commit(&r.path, "second");
    git(&r.path, &["switch", "-q", "--detach", &first]);

    // `HEAD` is on no tip, but `main` contains it.
    switch_branch(&r.path, SwitchTarget::Local("main")).unwrap();
    assert_eq!(head(&r.path), "main");
}
