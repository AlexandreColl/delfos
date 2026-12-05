//! The branch sidebar read from real repositories.

mod common;

use common::{commit, commit_file, fake_remote_branch, git, repo};
use delfos_core::branches::{FlowKind, FlowSource};
use delfos_core::load;

#[test]
fn upstream_ahead_behind_and_gone() {
    let r = repo();
    let base = git(&r.path, &["rev-parse", "HEAD"]);
    // origin/main has one commit that main does not have...
    git(&r.path, &["switch", "-q", "-c", "tmp"]);
    let theirs = commit(&r.path, "theirs");
    git(&r.path, &["switch", "-q", "main"]);
    git(&r.path, &["branch", "-q", "-D", "tmp"]);
    fake_remote_branch(&r.path, "main", &theirs);
    git(&r.path, &["branch", "-q", "--set-upstream-to=origin/main", "main"]);
    // ...and main has two that origin/main does not have.
    commit(&r.path, "ours 1");
    commit(&r.path, "ours 2");
    // feature/gone tracks a remote branch that was deleted (`git fetch --prune` removed it).
    git(&r.path, &["branch", "-q", "feature/gone", &base]);
    git(&r.path, &["config", "branch.feature/gone.remote", "origin"]);
    git(
        &r.path,
        &["config", "branch.feature/gone.merge", "refs/heads/feature/gone"],
    );

    let b = load(&r.path).unwrap().branches;
    let main = b.local.iter().find(|l| l.name == "main").unwrap();
    let up = main.upstream.as_ref().unwrap();
    assert_eq!(
        (up.name.as_str(), up.ahead, up.behind, up.gone),
        ("origin/main", 2, 1, false)
    );
    assert!(main.current);

    let gone = b.local.iter().find(|l| l.name == "feature/gone").unwrap();
    assert!(gone.upstream.as_ref().unwrap().gone);
    assert_eq!((gone.folder.as_deref(), gone.short.as_str()), (Some("feature"), "gone"));

    let origin = &b.remotes[0];
    assert_eq!(origin.name, "origin");
    assert_eq!(origin.branches[0].short, "main");
    assert!(origin.branches[0].has_local);
}

#[test]
fn gitflow_from_config() {
    let r = repo();
    git(&r.path, &["branch", "-q", "trunk"]);
    git(&r.path, &["branch", "-q", "integration"]);
    git(&r.path, &["branch", "-q", "feat-login"]);
    git(&r.path, &["config", "gitflow.branch.master", "trunk"]);
    git(&r.path, &["config", "gitflow.branch.develop", "integration"]);
    git(&r.path, &["config", "gitflow.prefix.feature", "feat-"]);

    let b = load(&r.path).unwrap().branches;
    assert_eq!(b.flow.source, FlowSource::Config);
    let kind = |name: &str| b.local.iter().find(|l| l.name == name).unwrap().flow;
    assert_eq!(kind("trunk"), Some(FlowKind::Main));
    assert_eq!(kind("integration"), Some(FlowKind::Develop));
    assert_eq!(kind("feat-login"), Some(FlowKind::Feature));
    assert_eq!(kind("main"), None);
    // main and develop come first.
    assert_eq!(b.local[0].name, "trunk");
    assert_eq!(b.local[1].name, "integration");
}

#[test]
fn gitflow_by_convention_and_sorting() {
    let r = repo();
    for name in [
        "develop",
        "zeta",
        "release/1.0",
        "feature/b",
        "feature/a",
        "hotfix/1.0.1",
        "fix/typo",
    ] {
        git(&r.path, &["branch", "-q", name]);
    }
    let b = load(&r.path).unwrap().branches;
    assert_eq!(b.flow.source, FlowSource::Convention);
    let names: Vec<&str> = b.local.iter().map(|l| l.name.as_str()).collect();
    assert_eq!(
        names,
        [
            "main",
            "develop",
            "zeta",
            "feature/a",
            "feature/b",
            "fix/typo",
            "hotfix/1.0.1",
            "release/1.0"
        ]
    );
    let kinds: Vec<Option<FlowKind>> = b.local.iter().map(|l| l.flow).collect();
    assert_eq!(kinds[0], Some(FlowKind::Main));
    assert_eq!(kinds[3], Some(FlowKind::Feature));
    assert_eq!(kinds[5], None, "fix/ is not a gitflow prefix");
    assert_eq!(kinds[6], Some(FlowKind::Hotfix));
}

#[test]
fn no_develop_means_no_gitflow() {
    let r = repo();
    git(&r.path, &["branch", "-q", "feature/x"]);
    let b = load(&r.path).unwrap().branches;
    assert_eq!(b.flow.source, FlowSource::None);
    assert!(b.local.iter().all(|l| l.flow.is_none()));
    // Folders still group the branches.
    assert_eq!(b.local[1].folder.as_deref(), Some("feature"));
}

#[test]
fn worktrees_and_branches_checked_out_elsewhere() {
    let r = repo();
    let wt = r.root.join("second");
    git(
        &r.path,
        &["worktree", "add", "-q", "-b", "feature/wt", wt.to_str().unwrap()],
    );
    commit(&wt, "only in the worktree");

    let from_main = load(&r.path).unwrap();
    let b = &from_main.branches;
    assert_eq!(b.worktrees.len(), 2);
    assert!(b.worktrees[0].main && b.worktrees[0].current);
    assert_eq!(b.worktrees[1].branch.as_deref(), Some("feature/wt"));
    assert_eq!(b.worktrees[1].name, "second");
    let in_wt = b.local.iter().find(|l| l.name == "feature/wt").unwrap();
    assert!(in_wt.worktree.as_deref().unwrap().ends_with("second"));
    assert!(b.local.iter().find(|l| l.name == "main").unwrap().worktree.is_none());
    // The worktree's commit is in the graph.
    assert!(from_main.rows.iter().any(|row| row.summary == "only in the worktree"));

    // Opened from the worktree, main is the branch checked out elsewhere.
    let from_wt = load(&wt).unwrap().branches;
    assert!(from_wt.worktrees[1].current && !from_wt.worktrees[0].current);
    assert!(
        from_wt
            .local
            .iter()
            .find(|l| l.name == "main")
            .unwrap()
            .worktree
            .is_some()
    );
    assert!(from_wt.local.iter().find(|l| l.name == "feature/wt").unwrap().current);
}

#[test]
fn tags_annotated_lightweight_and_by_version() {
    let r = repo();
    git(&r.path, &["tag", "-a", "v0.9.0", "-m", "Release 0.9\n\nlong notes"]);
    commit(&r.path, "second");
    git(&r.path, &["tag", "v0.10.0"]);
    git(&r.path, &["tag", "-a", "v0.10.1", "-m", "Patch"]);

    let b = load(&r.path).unwrap().branches;
    let names: Vec<&str> = b.tags.iter().map(|t| t.name.as_str()).collect();
    assert_eq!(names, ["v0.10.1", "v0.10.0", "v0.9.0"]);
    assert!(b.tags[0].annotated && !b.tags[1].annotated);
    assert_eq!(b.tags[2].message.as_deref(), Some("Release 0.9"));
    assert_eq!(b.tags[1].message, None);
}

#[test]
fn detached_head_and_places() {
    let r = repo();
    let first = git(&r.path, &["rev-parse", "HEAD"]);
    git(&r.path, &["tag", "v1"]);
    commit_file(&r.path, "a.txt", "a", "second");
    git(&r.path, &["tag", "v2"]);
    git(&r.path, &["switch", "-q", "--detach", &first]);

    let history = load(&r.path).unwrap();
    let b = &history.branches;
    assert_eq!(b.detached.as_deref(), Some(first.as_str()));
    assert!(b.local.iter().all(|l| !l.current));
    // The tag HEAD is detached at is the current one.
    let current: Vec<(&str, bool)> = b.tags.iter().map(|t| (t.name.as_str(), t.current)).collect();
    assert_eq!(current, [("v2", false), ("v1", true)]);

    // Every entry knows its row in the graph: main is the newest commit, HEAD the first one.
    let main = b.local.iter().find(|l| l.name == "main").unwrap();
    assert_eq!(main.place.unwrap().row, 0);
    assert_eq!(history.place_of(&first).unwrap().row, 1);
}
