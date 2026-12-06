//! Files a commit changed against its first parent, as `git diff --name-status <commit>^ <commit>` lists them.

use gix::bstr::BStr;
use gix::object::tree::diff::ChangeDetached;
use serde::Serialize;

/// Most files sent to the UI for one commit. Importing a whole project can touch tens of thousands of files,
/// and the panel only needs to show the first ones and how many there are (the list does not cross the bridge
/// whole, as with the history in ADR 0006).
pub const MAX_FILES: usize = 1000;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum ChangeKind {
    Added,
    Modified,
    Deleted,
    Renamed,
    /// Only when the repository asks for copies to be detected (`diff.renames = copies`).
    Copied,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ChangedFile {
    pub kind: ChangeKind,
    /// Path from the root of the repository, with `/` between folders. For a deletion, where the file was.
    pub path: String,
    /// Where a renamed or copied file came from.
    pub from: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Changes {
    /// Sorted by path, and at most [`MAX_FILES`].
    pub files: Vec<ChangedFile>,
    /// How many files changed, counting those left out of `files`.
    pub total: usize,
}

/// Diffs the tree of `commit` against the one of its first parent, or against the empty tree for a root commit.
/// Renames are detected as the repository configures them (`diff.renames`), as `git` does; if that fails, for
/// instance because a partial clone lacks the contents to compare, the files are listed without detecting them.
///
/// Returns `None` when the first parent is not in the repository (the edge of a shallow clone).
pub(crate) fn changes(repo: &gix::Repository, commit: &gix::Commit<'_>) -> Result<Option<Changes>, String> {
    let text = |e: gix::Error| e.to_string();
    let new = commit.tree().map_err(text)?;
    let old = match commit.parent_ids().next() {
        None => None,
        Some(parent) => match repo.try_find_object(parent).map_err(text)? {
            None => return Ok(None),
            Some(object) => Some(
                object
                    .try_into_commit()
                    .map_err(|e| e.to_string())?
                    .tree()
                    .map_err(text)?,
            ),
        },
    };

    let diff = repo
        .diff_tree_to_tree(old.as_ref(), &new, None)
        .or_else(|_| repo.diff_tree_to_tree(old.as_ref(), &new, gix::diff::Options::default()))
        .map_err(text)?;

    let mut files: Vec<ChangedFile> = diff.iter().filter_map(file).collect();
    files.sort_by(|a, b| a.path.cmp(&b.path));
    let total = files.len();
    files.truncate(MAX_FILES);
    Ok(Some(Changes { files, total }))
}

/// The file a change is about; `None` for the folders, which the diff also reports.
fn file(change: &ChangeDetached) -> Option<ChangedFile> {
    let path = |p: &BStr| p.to_string();
    let (kind, mode, location, from) = match change {
        ChangeDetached::Addition {
            location, entry_mode, ..
        } => (ChangeKind::Added, entry_mode, location, None),
        ChangeDetached::Deletion {
            location, entry_mode, ..
        } => (ChangeKind::Deleted, entry_mode, location, None),
        ChangeDetached::Modification {
            location, entry_mode, ..
        } => (ChangeKind::Modified, entry_mode, location, None),
        ChangeDetached::Rewrite {
            source_location,
            location,
            entry_mode,
            copy,
            ..
        } => (
            if *copy { ChangeKind::Copied } else { ChangeKind::Renamed },
            entry_mode,
            location,
            Some(path(source_location.as_ref())),
        ),
    };
    (!mode.is_tree()).then(|| ChangedFile {
        kind,
        path: path(location.as_ref()),
        from,
    })
}
