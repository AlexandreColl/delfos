//! Files changed by a commit, read from real repositories.

mod common;

use std::path::Path;

use common::{commit, commit_file, git, repo};
use delfos_core::{ChangeKind, Changes, MAX_FILES, commit_detail, load};

/// The files changed by `id`.
fn changes_of(dir: &Path, id: &str) -> Option<Changes> {
    commit_detail(dir, id, &load(dir).unwrap()).unwrap().changes
}

/// The files as `(kind, path, from)`.
fn listed(changes: &Changes) -> Vec<(ChangeKind, &str, Option<&str>)> {
    changes
        .files
        .iter()
        .map(|f| (f.kind, f.path.as_str(), f.from.as_deref()))
        .collect()
}

/// Text long enough for git to tell a renamed file that was also edited from a new one.
fn lines(word: &str) -> String {
    (1..=20)
        .map(|i| format!("{word} line {i}\n"))
        .collect::<Vec<_>>()
        .concat()
}

fn write(dir: &Path, file: &str, content: &str) {
    let path = dir.join(file);
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(path, content).unwrap();
}

#[test]
fn added_modified_deleted_and_renamed_files() {
    let r = repo();
    write(&r.path, "a.txt", "a\n");
    write(&r.path, "b.txt", "b\n");
    write(&r.path, "moved.txt", &lines("moved"));
    write(&r.path, "edited.txt", &lines("edited"));
    git(&r.path, &["add", "."]);
    commit(&r.path, "files");

    write(&r.path, "a.txt", "a, changed\n");
    git(&r.path, &["rm", "-q", "b.txt"]);
    write(&r.path, "src/new.rs", "fn main() {}\n");
    std::fs::create_dir(r.path.join("docs")).unwrap();
    git(&r.path, &["mv", "moved.txt", "docs/moved.txt"]);
    git(&r.path, &["mv", "edited.txt", "renamed.txt"]);
    write(&r.path, "renamed.txt", &(lines("edited") + "one more line\n"));
    git(&r.path, &["add", "."]);
    let id = commit(&r.path, "change them");

    let changes = changes_of(&r.path, &id).unwrap();
    assert_eq!(
        listed(&changes),
        [
            (ChangeKind::Modified, "a.txt", None),
            (ChangeKind::Deleted, "b.txt", None),
            (ChangeKind::Renamed, "docs/moved.txt", Some("moved.txt")),
            (ChangeKind::Renamed, "renamed.txt", Some("edited.txt")),
            (ChangeKind::Added, "src/new.rs", None),
        ]
    );
    assert_eq!(changes.total, 5);
}

#[test]
fn renames_follow_the_repository_configuration() {
    let r = repo();
    commit_file(&r.path, "old.txt", &lines("old"), "add");
    git(&r.path, &["mv", "old.txt", "new.txt"]);
    let id = commit(&r.path, "rename");

    git(&r.path, &["config", "diff.renames", "false"]);
    let changes = changes_of(&r.path, &id).unwrap();
    assert_eq!(
        listed(&changes),
        [
            (ChangeKind::Added, "new.txt", None),
            (ChangeKind::Deleted, "old.txt", None)
        ]
    );

    git(&r.path, &["config", "diff.renames", "copies"]);
    git(&r.path, &["switch", "-q", "-c", "copy"]);
    write(&r.path, "copy.txt", &lines("old"));
    git(&r.path, &["add", "copy.txt"]);
    write(&r.path, "new.txt", &(lines("old") + "edited\n"));
    git(&r.path, &["add", "new.txt"]);
    let id = commit(&r.path, "copy");
    assert_eq!(
        listed(&changes_of(&r.path, &id).unwrap()),
        [
            (ChangeKind::Copied, "copy.txt", Some("new.txt")),
            (ChangeKind::Modified, "new.txt", None),
        ]
    );
}

#[test]
fn a_root_commit_adds_every_file() {
    let r = repo();
    // `repo()` starts with an empty commit: nothing changed.
    let first = git(&r.path, &["rev-list", "--max-parents=0", "HEAD"]);
    assert_eq!(
        changes_of(&r.path, &first).unwrap(),
        Changes {
            files: vec![],
            total: 0
        }
    );

    git(&r.path, &["switch", "-q", "--orphan", "other"]);
    write(&r.path, "README.md", "hi\n");
    write(&r.path, "src/lib.rs", "\n");
    git(&r.path, &["add", "."]);
    let root = commit(&r.path, "another root");
    assert_eq!(
        listed(&changes_of(&r.path, &root).unwrap()),
        [
            (ChangeKind::Added, "README.md", None),
            (ChangeKind::Added, "src/lib.rs", None)
        ]
    );
}

#[test]
fn a_merge_is_compared_with_its_first_parent() {
    let r = repo();
    git(&r.path, &["switch", "-q", "-c", "feature"]);
    commit_file(&r.path, "feature.txt", "feature\n", "feature work");
    git(&r.path, &["switch", "-q", "main"]);
    commit_file(&r.path, "main.txt", "main\n", "main work");
    git(&r.path, &["merge", "-q", "--no-ff", "-m", "Merge feature", "feature"]);
    let merge = git(&r.path, &["rev-parse", "HEAD"]);

    // What the merge brought into `main`, not what `main` had that the branch lacked.
    assert_eq!(
        listed(&changes_of(&r.path, &merge).unwrap()),
        [(ChangeKind::Added, "feature.txt", None)]
    );
}

#[test]
fn a_huge_commit_sends_the_first_files_and_how_many_there_are() {
    let r = repo();
    let count = MAX_FILES + 5;
    for i in 0..count {
        write(&r.path, &format!("f/{i:05}.txt"), &format!("{i}\n"));
    }
    git(&r.path, &["add", "."]);
    let id = commit(&r.path, "import");

    let changes = changes_of(&r.path, &id).unwrap();
    assert_eq!(changes.total, count);
    assert_eq!(changes.files.len(), MAX_FILES);
    assert_eq!(changes.files[0].path, "f/00000.txt");
    assert_eq!(changes.files[MAX_FILES - 1].path, format!("f/{:05}.txt", MAX_FILES - 1));
}

/// A `file://` URL, so that `git clone` honors `--depth` and `--filter` on a local repository.
fn url(dir: &Path) -> String {
    format!(
        "file:///{}",
        dir.display().to_string().replace('\\', "/").trim_start_matches('/')
    )
}

#[test]
fn without_the_first_parent_there_is_nothing_to_compare() {
    let r = repo();
    commit_file(&r.path, "a.txt", "a\n", "second");
    git(&r.root, &["clone", "-q", "--depth", "1", &url(&r.path), "shallow"]);
    let shallow = r.root.join("shallow");
    let head = git(&shallow, &["rev-parse", "HEAD"]);

    assert_eq!(changes_of(&shallow, &head), None);
}

#[test]
fn a_partial_clone_lists_the_files_even_if_it_cannot_detect_renames() {
    let r = repo();
    commit_file(&r.path, "old.txt", &lines("old"), "add");
    git(&r.path, &["mv", "old.txt", "new.txt"]);
    write(&r.path, "new.txt", &(lines("old") + "edited\n"));
    git(&r.path, &["add", "new.txt"]);
    let id = commit(&r.path, "rename and edit");
    git(&r.path, &["config", "uploadpack.allowFilter", "true"]);
    git(
        &r.root,
        &[
            "clone",
            "-q",
            "--no-checkout",
            "--filter=blob:none",
            &url(&r.path),
            "partial",
        ],
    );
    let partial = r.root.join("partial");

    // Comparing the contents needs blobs the clone does not have, and Delfos never fetches.
    assert_eq!(
        listed(&changes_of(&partial, &id).unwrap()),
        [
            (ChangeKind::Added, "new.txt", None),
            (ChangeKind::Deleted, "old.txt", None)
        ]
    );
    // The repository it came from has them.
    assert_eq!(
        listed(&changes_of(&r.path, &id).unwrap()),
        [(ChangeKind::Renamed, "new.txt", Some("old.txt"))]
    );
}
