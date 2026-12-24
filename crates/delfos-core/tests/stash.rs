//! The stashes of real repositories in the graph, their files and their diffs (spec 0018).

mod common;

use std::io::Write;
use std::path::Path;

use common::{Repo, commit, commit_file, git, repo};
use delfos_core::{ChangeKind, DiffContent, History, commit_detail, file_diff, load};

/// Changes `a.txt` and stashes it, with `args` after `git stash push`. Returns the id of the stash.
fn stash(dir: &Path, content: &str, args: &[&str]) -> String {
    std::fs::write(dir.join("a.txt"), content).unwrap();
    git(dir, &[&["stash", "push", "-q"], args].concat());
    git(dir, &["rev-parse", "refs/stash"])
}

/// A repository with `a.txt` and `b.txt` in the latest commit of `main`, «files».
fn with_files() -> Repo {
    let r = repo();
    std::fs::write(r.path.join("b.txt"), "b\n").unwrap();
    git(&r.path, &["add", "b.txt"]);
    commit_file(&r.path, "a.txt", "a\n", "files");
    r
}

fn summaries(history: &History) -> Vec<&str> {
    history.rows.iter().map(|r| r.summary.as_str()).collect()
}

fn stashes(history: &History) -> Vec<(usize, &str)> {
    let rows = history.rows.iter();
    rows.filter_map(|r| Some((r.stash?, r.summary.as_str()))).collect()
}

#[test]
fn every_stash_is_a_row_and_its_inner_commits_are_not() {
    let r = with_files();
    let base = git(&r.path, &["rev-parse", "--short=7", "HEAD"]);
    let first = stash(&r.path, "one\n", &[]);
    commit(&r.path, "later");
    std::fs::write(r.path.join("new.txt"), "new\n").unwrap();
    stash(&r.path, "two\n", &["-u", "-m", "half: a form"]);

    let history = load(&r.path).unwrap();
    let wip = format!("WIP on main: {base} files");
    // By date, each one before the commit it was saved on.
    assert_eq!(summaries(&history), ["half: a form", "later", &wip, "files", "first"]);
    assert_eq!(stashes(&history), [(0, "half: a form"), (1, wip.as_str())]);

    let row = &history.rows[2];
    assert_eq!((row.id.as_str(), row.author.as_str()), (first.as_str(), "Test"));
    assert!(!row.is_merge && !row.is_head && row.refs.is_empty());
    let lanes: Vec<u16> = history.rows.iter().map(|r| r.lane).collect();
    assert_eq!(lanes, [1, 0, 1, 0, 0]);
}

#[test]
fn stashes_are_not_counted_as_commits() {
    let r = with_files();
    assert_eq!(load(&r.path).unwrap().commits, 2);
    stash(&r.path, "one\n", &[]);
    let history = load(&r.path).unwrap();
    assert_eq!((history.commits, history.rows.len()), (2, 3));
}

#[test]
fn every_worktree_shows_the_stashes() {
    let r = with_files();
    git(&r.path, &["worktree", "add", "-q", "../other", "-b", "other"]);
    stash(&r.path, "one\n", &["-m", "saved in main"]);
    let history = load(r.root.join("other")).unwrap();
    assert_eq!(stashes(&history), [(0, "saved in main")]);
}

#[test]
fn a_stash_keeps_its_commit_in_the_graph_after_an_amend() {
    let r = with_files();
    stash(&r.path, "one\n", &["-m", "saved"]);
    git(&r.path, &["commit", "-q", "--amend", "-m", "files, again"]);

    let history = load(&r.path).unwrap();
    assert_eq!(summaries(&history), ["files, again", "saved", "files", "first"]);
    assert_eq!(history.rows[2].refs, []);

    git(&r.path, &["stash", "drop", "-q"]);
    assert_eq!(summaries(&load(&r.path).unwrap()), ["files, again", "first"]);
}

#[test]
fn a_stash_with_a_branch_is_shown_once() {
    let r = with_files();
    let id = stash(&r.path, "one\n", &["-m", "saved"]);
    git(&r.path, &["branch", "kept", "refs/stash"]);
    let history = load(&r.path).unwrap();
    assert_eq!(history.rows.iter().filter(|r| r.id == id).count(), 1);
    // The branch makes it a commit like the others.
    assert_eq!(stashes(&history), []);
}

#[test]
fn a_stash_that_cannot_be_read_is_left_out() {
    let r = with_files();
    stash(&r.path, "one\n", &["-m", "older"]);
    let mut log = std::fs::OpenOptions::new()
        .append(true)
        .open(r.path.join(".git/logs/refs/stash"))
        .unwrap();
    let (none, lost) = ("0".repeat(40), "1".repeat(40));
    writeln!(
        log,
        "{none} {lost} Test <test@example.com> 1700000000 +0000\tOn main: lost"
    )
    .unwrap();
    writeln!(log, "not a line of a reflog").unwrap();
    drop(log);

    let history = load(&r.path).unwrap();
    // The number is the one git gives it, counting the lines that cannot be read.
    assert_eq!(stashes(&history), [(2, "older")]);
    assert_eq!(history.commits, 2);
}

#[test]
fn a_search_finds_a_stash() {
    let r = with_files();
    let id = stash(&r.path, "one\n", &["-m", "half a form"]);
    let history = load(&r.path).unwrap();
    for query in ["A FORM", &id[..8]] {
        let search = history.search(query, 0, true);
        assert_eq!((search.total, search.hit.map(|h| h.row)), (1, Some(0)), "{query}");
    }
    // What git puts before the message is not shown, so it is not found either.
    assert_eq!(history.search("on main", 0, true).total, 0);
}

#[test]
fn the_detail_of_a_stash_has_only_the_commit_it_was_saved_on() {
    let r = with_files();
    let base = git(&r.path, &["rev-parse", "HEAD"]);
    let id = stash(&r.path, "one\n", &["-m", "half a form\n\nStill to do."]);
    let detail = commit_detail(&r.path, &id, &load(&r.path).unwrap()).unwrap();

    assert_eq!(detail.summary, "half a form");
    assert_eq!(detail.body.as_deref(), Some("Still to do."));
    assert_eq!(detail.message, "half a form\n\nStill to do.");
    let parents: Vec<_> = detail.parents.iter().map(|p| p.id.as_str()).collect();
    assert_eq!(parents, [base.as_str()]);
    assert_eq!(detail.parents[0].place.unwrap().row, 1);
}

#[test]
fn lists_the_new_files_of_a_stash_once() {
    let r = with_files();
    std::fs::create_dir(r.path.join("dir")).unwrap();
    std::fs::write(r.path.join("dir/new.txt"), "new\n").unwrap();
    // Out of the index but still in the folder: git saves it with the new files too, changed or not.
    git(&r.path, &["rm", "-q", "--cached", "a.txt", "b.txt"]);
    let id = stash(&r.path, "changed\n", &["-u"]);

    let changes = commit_detail(&r.path, &id, &load(&r.path).unwrap())
        .unwrap()
        .changes
        .unwrap();
    let files: Vec<_> = changes.files.iter().map(|f| (f.kind, f.path.as_str())).collect();
    assert_eq!(
        files,
        [(ChangeKind::Modified, "a.txt"), (ChangeKind::Added, "dir/new.txt")]
    );
    assert_eq!(changes.total, 2);
}

#[test]
fn diffs_a_new_file_of_a_stash() {
    let r = with_files();
    std::fs::write(r.path.join("new.txt"), "one\ntwo\n").unwrap();
    let id = stash(&r.path, "changed\n", &["-u"]);

    let diff = file_diff(&r.path, &id, "new.txt", None).unwrap();
    assert_eq!(
        (diff.old_mode.as_deref(), diff.new_mode.as_deref()),
        (None, Some("100644"))
    );
    let DiffContent::Text { added, removed, .. } = diff.content else {
        panic!("a text file: {:?}", diff.content);
    };
    assert_eq!((added, removed), (2, 0));
    assert!(file_diff(&r.path, &id, "missing.txt", None).is_err());
}
