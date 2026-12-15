//! Diffs of one file of a commit, read from real repositories.

mod common;

use std::path::Path;

use common::{commit, commit_file, git, repo};
use delfos_core::{DiffContent, Error, FileDiff, Hunk, LineKind, MAX_DIFF_LINES, MAX_FILE_BYTES, file_diff};

fn numbered(lines: std::ops::RangeInclusive<u32>) -> String {
    lines.map(|i| format!("line {i}\n")).collect::<Vec<_>>().concat()
}

fn diff_of(dir: &Path, id: &str, file: &str) -> FileDiff {
    file_diff(dir, id, file, None).unwrap()
}

fn hunks(diff: &FileDiff) -> &[Hunk] {
    match &diff.content {
        DiffContent::Text { hunks, .. } => hunks,
        other => panic!("expected a text diff, got {other:?}"),
    }
}

/// Each line as git prints it: ` context`, `-removed`, `+added`, with its numbers before and after.
fn printed(hunk: &Hunk) -> Vec<(Option<u32>, Option<u32>, String)> {
    hunk.lines
        .iter()
        .map(|l| {
            let sign = match l.kind {
                LineKind::Context => ' ',
                LineKind::Added => '+',
                LineKind::Removed => '-',
            };
            (l.old, l.new, format!("{sign}{}", l.text))
        })
        .collect()
}

#[test]
fn a_modified_line_with_three_lines_of_context() {
    let r = repo();
    commit_file(&r.path, "a.txt", &numbered(1..=10), "add");
    let id = commit_file(
        &r.path,
        "a.txt",
        &numbered(1..=10).replace("line 5\n", "line five\n"),
        "edit",
    );

    let diff = diff_of(&r.path, &id, "a.txt");
    assert_eq!(
        (diff.old_mode.as_deref(), diff.new_mode.as_deref()),
        (Some("100644"), Some("100644"))
    );
    let DiffContent::Text {
        hunks,
        added,
        removed,
        truncated,
    } = &diff.content
    else {
        panic!("expected text, got {:?}", diff.content);
    };
    assert_eq!((*added, *removed, *truncated), (1, 1, false));
    assert_eq!(hunks.len(), 1);
    let h = &hunks[0];
    assert_eq!((h.old_start, h.old_lines, h.new_start, h.new_lines), (2, 7, 2, 7));
    assert_eq!(
        printed(h),
        [
            (Some(2), Some(2), " line 2".to_owned()),
            (Some(3), Some(3), " line 3".to_owned()),
            (Some(4), Some(4), " line 4".to_owned()),
            (Some(5), None, "-line 5".to_owned()),
            (None, Some(5), "+line five".to_owned()),
            (Some(6), Some(6), " line 6".to_owned()),
            (Some(7), Some(7), " line 7".to_owned()),
            (Some(8), Some(8), " line 8".to_owned()),
        ]
    );
}

#[test]
fn distant_changes_are_separate_hunks() {
    let r = repo();
    commit_file(&r.path, "a.txt", &numbered(1..=30), "add");
    let edited = numbered(1..=30)
        .replace("line 2\n", "line two\n")
        .replace("line 25\n", "");
    let id = commit_file(&r.path, "a.txt", &edited, "edit");

    let diff = diff_of(&r.path, &id, "a.txt");
    let headers: Vec<_> = hunks(&diff)
        .iter()
        .map(|h| (h.old_start, h.old_lines, h.new_start, h.new_lines))
        .collect();
    assert_eq!(headers, [(1, 5, 1, 5), (22, 7, 22, 6)]);
}

#[test]
fn an_added_and_a_deleted_file() {
    let r = repo();
    let added = commit_file(&r.path, "new.txt", "one\ntwo\n", "add");
    let diff = diff_of(&r.path, &added, "new.txt");
    assert_eq!(
        (diff.old_mode.as_deref(), diff.new_mode.as_deref()),
        (None, Some("100644"))
    );
    let h = &hunks(&diff)[0];
    assert_eq!((h.old_start, h.old_lines, h.new_start, h.new_lines), (0, 0, 1, 2));
    assert_eq!(
        printed(h),
        [(None, Some(1), "+one".to_owned()), (None, Some(2), "+two".to_owned())]
    );

    git(&r.path, &["rm", "-q", "new.txt"]);
    let deleted = commit(&r.path, "delete");
    let diff = diff_of(&r.path, &deleted, "new.txt");
    assert_eq!(
        (diff.old_mode.as_deref(), diff.new_mode.as_deref()),
        (Some("100644"), None)
    );
    let h = &hunks(&diff)[0];
    assert_eq!((h.old_start, h.old_lines, h.new_start, h.new_lines), (1, 2, 0, 0));
    assert!(h.lines.iter().all(|l| l.kind == LineKind::Removed));
}

#[test]
fn a_renamed_file_is_compared_with_where_it_came_from() {
    let r = repo();
    commit_file(&r.path, "old.txt", &numbered(1..=20), "add");
    git(&r.path, &["mv", "old.txt", "new.txt"]);
    std::fs::write(r.path.join("new.txt"), numbered(1..=21)).unwrap();
    git(&r.path, &["add", "new.txt"]);
    let id = commit(&r.path, "rename and edit");

    let diff = file_diff(&r.path, &id, "new.txt", Some("old.txt")).unwrap();
    assert!(matches!(
        diff.content,
        DiffContent::Text {
            added: 1,
            removed: 0,
            ..
        }
    ));
    // Without where it came from, it is a new file.
    assert!(matches!(
        diff_of(&r.path, &id, "new.txt").content,
        DiffContent::Text {
            added: 21,
            removed: 0,
            ..
        }
    ));
}

#[test]
fn binary_files_by_content_or_by_attributes() {
    let r = repo();
    let id = commit_file(&r.path, "image.bin", "\u{0}\u{1}\u{2}", "add a binary");
    assert_eq!(
        diff_of(&r.path, &id, "image.bin").content,
        DiffContent::Binary {
            old_size: None,
            new_size: Some(3),
        }
    );

    commit_file(&r.path, ".gitattributes", "*.dat binary\n", "attributes");
    commit_file(&r.path, "data.dat", "text\n", "add");
    let id = commit_file(&r.path, "data.dat", "more text\n", "edit");
    assert_eq!(
        diff_of(&r.path, &id, "data.dat").content,
        DiffContent::Binary {
            old_size: Some(5),
            new_size: Some(10),
        }
    );
}

#[test]
fn files_too_large_are_not_compared() {
    let r = repo();
    let size = usize::try_from(MAX_FILE_BYTES).unwrap() + 1;
    let id = commit_file(&r.path, "big.txt", &"x\n".repeat(size / 2 + 1), "add");
    assert!(matches!(
        diff_of(&r.path, &id, "big.txt").content,
        DiffContent::TooLarge { old_size: None, new_size: Some(s) } if s > MAX_FILE_BYTES
    ));
}

#[test]
fn long_diffs_stop_at_the_limit() {
    let r = repo();
    let count = u32::try_from(MAX_DIFF_LINES).unwrap() + 5;
    let id = commit_file(&r.path, "long.txt", &numbered(1..=count), "add");

    let DiffContent::Text {
        hunks,
        added,
        truncated,
        ..
    } = diff_of(&r.path, &id, "long.txt").content
    else {
        panic!("expected text");
    };
    assert!(truncated);
    assert_eq!(added, count);
    assert_eq!(hunks.iter().map(|h| h.lines.len()).sum::<usize>(), MAX_DIFF_LINES);
}

#[test]
fn only_the_line_endings_or_only_the_mode() {
    let r = repo();
    git(&r.path, &["config", "core.autocrlf", "false"]);
    commit_file(&r.path, "a.txt", "one\r\ntwo\r\n", "crlf");
    let id = commit_file(&r.path, "a.txt", "one\ntwo\n", "lf");
    assert!(matches!(
        diff_of(&r.path, &id, "a.txt").content,
        DiffContent::Text { ref hunks, added: 0, removed: 0, .. } if hunks.is_empty()
    ));

    git(&r.path, &["update-index", "--chmod=+x", "a.txt"]);
    let id = commit(&r.path, "make it executable");
    let diff = diff_of(&r.path, &id, "a.txt");
    assert_eq!(
        (diff.old_mode.as_deref(), diff.new_mode.as_deref(), diff.content),
        (Some("100644"), Some("100755"), DiffContent::Unchanged)
    );
}

#[test]
fn a_submodule_shows_the_commits_it_points_to() {
    let r = repo();
    let first = git(&r.path, &["rev-parse", "HEAD"]);
    git(
        &r.path,
        &["update-index", "--add", "--cacheinfo", &format!("160000,{first},sub")],
    );
    let id = commit(&r.path, "add a submodule");

    let diff = diff_of(&r.path, &id, "sub");
    assert_eq!(diff.new_mode.as_deref(), Some("160000"));
    assert_eq!(
        diff.content,
        DiffContent::Submodule {
            old: None,
            new: Some(first),
        }
    );
}

#[test]
fn a_partial_clone_without_the_contents() {
    let r = repo();
    let id = commit_file(&r.path, "a.txt", "a\n", "add");
    git(&r.path, &["config", "uploadpack.allowFilter", "true"]);
    let url = format!(
        "file:///{}",
        r.path.display().to_string().replace('\\', "/").trim_start_matches('/')
    );
    git(
        &r.root,
        &["clone", "-q", "--no-checkout", "--filter=blob:none", &url, "partial"],
    );

    assert_eq!(
        diff_of(&r.root.join("partial"), &id, "a.txt").content,
        DiffContent::Missing
    );
}

#[test]
fn a_file_in_neither_side_is_an_error() {
    let r = repo();
    let id = commit_file(&r.path, "a.txt", "a\n", "add");
    assert!(matches!(
        file_diff(&r.path, &id, "nope.txt", None),
        Err(Error::FileNotFound { .. })
    ));
    assert!(matches!(
        file_diff(&r.path, "not-an-id", "a.txt", None),
        Err(Error::Diff { .. })
    ));
}
