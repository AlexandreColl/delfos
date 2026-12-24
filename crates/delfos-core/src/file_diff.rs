//! The diff of one file of a commit against its first parent, to read it (ADR 0013).

use std::path::Path;

use gix::ObjectId;
use gix::diff::blob::platform::prepare_diff::Operation;
use gix::diff::blob::unified_diff::{ConsumeHunk, ContextSize, DiffLineKind, HunkHeader};
use gix::diff::blob::{ResourceKind, UnifiedDiff, pipeline};
use gix::object::tree::EntryKind;
use serde::Serialize;

use crate::repo::Error;
use crate::stash::new_files;

/// Files bigger than this on either side are not compared: diffing them is slow and nobody reads it in a window.
pub const MAX_FILE_BYTES: u64 = 2 * 1024 * 1024;

/// Most lines of a diff sent to the UI, counting the context.
pub const MAX_DIFF_LINES: usize = 10_000;

/// Lines of context around each change, as `git diff`.
const CONTEXT: u32 = 3;

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct FileDiff {
    /// Mode before the change (`100644`, `100755` for an executable, `120000` for a link, `160000` for a submodule);
    /// `None` when the file did not exist.
    pub old_mode: Option<String>,
    /// Mode after the change; `None` when the file was deleted.
    pub new_mode: Option<String>,
    pub content: DiffContent,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(tag = "type", rename_all = "camelCase", rename_all_fields = "camelCase")]
pub enum DiffContent {
    /// The lines that changed, with their context. No hunks means that only the line endings changed (CRLF or LF, or
    /// the newline at the end of the file).
    Text {
        hunks: Vec<Hunk>,
        /// Lines added and removed in the whole file, also those left out of `hunks`.
        added: u32,
        removed: u32,
        /// Whether `hunks` stops at [`MAX_DIFF_LINES`].
        truncated: bool,
    },
    /// The same content: only the mode changed.
    Unchanged,
    /// git considers it binary, by its content or by `.gitattributes`. Sizes in bytes.
    Binary {
        old_size: Option<u64>,
        new_size: Option<u64>,
    },
    /// One side is bigger than [`MAX_FILE_BYTES`].
    TooLarge {
        old_size: Option<u64>,
        new_size: Option<u64>,
    },
    /// A submodule: the commit of the other repository it pointed to, before and after.
    Submodule { old: Option<String>, new: Option<String> },
    /// The content is not in the repository (a partial clone), and Delfos never fetches it.
    Missing,
}

/// A block of changes with its context, like the `@@ -12,7 +12,9 @@` blocks of `git diff`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Hunk {
    pub old_start: u32,
    pub old_lines: u32,
    pub new_start: u32,
    pub new_lines: u32,
    pub lines: Vec<Line>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Line {
    pub kind: LineKind,
    /// Line number before the change; `None` for an added line.
    pub old: Option<u32>,
    /// Line number after the change; `None` for a removed line.
    pub new: Option<u32>,
    /// Without the line ending. Bytes that are not UTF-8 show as `�`.
    pub text: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum LineKind {
    Context,
    Added,
    Removed,
}

/// One side of the diff: what the tree had at the path.
#[derive(Clone, Copy)]
struct Side {
    id: ObjectId,
    kind: EntryKind,
}

/// The diff of `file` in the commit `id` (full hexadecimal id) against its first parent, or against nothing for a
/// root commit. `from` is where the file was in the parent when it was renamed or copied (`file` otherwise), as the
/// list of changed files gives it.
///
/// # Errors
///
/// If no repository contains `path`, the commit or its first parent cannot be read, or the file is in neither.
pub fn file_diff(path: impl AsRef<Path>, id: &str, file: &str, from: Option<&str>) -> Result<FileDiff, Error> {
    let repo = gix::discover(path.as_ref()).map_err(|e| Error::Discover(e.to_string()))?;
    let err = |e: &dyn std::fmt::Display| Error::Diff {
        file: file.to_owned(),
        id: id.to_owned(),
        reason: e.to_string(),
    };
    let oid = ObjectId::from_hex(id.as_bytes()).map_err(|e| err(&e))?;
    let commit = repo.find_commit(oid).map_err(|e| err(&e))?;
    let mut new = lookup(&commit.tree().map_err(|e| err(&e))?, file).map_err(|e| err(&e))?;
    let old = match commit.parent_ids().next() {
        None => None,
        Some(parent) => {
            let parent = repo.find_commit(parent).map_err(|e| err(&e))?;
            let tree = parent.tree().map_err(|e| err(&e))?;
            lookup(&tree, from.unwrap_or(file)).map_err(|e| err(&e))?
        }
    };
    if old.is_none() && new.is_none() {
        // A new file of a stash is in a tree of its own.
        if let Some(tree) = new_files(&commit) {
            new = lookup(&tree, file).map_err(|e| err(&e))?;
        }
    }
    if old.is_none() && new.is_none() {
        return Err(Error::FileNotFound {
            file: file.to_owned(),
            id: id.to_owned(),
        });
    }

    let mode = |side: Option<Side>| side.map(|s| s.kind.as_octal_str().to_string());
    Ok(FileDiff {
        old_mode: mode(old),
        new_mode: mode(new),
        content: content(&repo, old, new, from.unwrap_or(file), file).map_err(|e| err(&e))?,
    })
}

fn lookup(tree: &gix::Tree<'_>, path: &str) -> Result<Option<Side>, gix::Error> {
    Ok(tree.lookup_entry(path.split('/'))?.map(|entry| Side {
        id: entry.object_id(),
        kind: entry.mode().kind(),
    }))
}

fn content(
    repo: &gix::Repository,
    old: Option<Side>,
    new: Option<Side>,
    old_path: &str,
    new_path: &str,
) -> Result<DiffContent, String> {
    let is_submodule = |side: Option<Side>| side.is_some_and(|s| s.kind == EntryKind::Commit);
    if is_submodule(old) || is_submodule(new) {
        let commit = |side: Option<Side>| side.filter(|s| s.kind == EntryKind::Commit).map(|s| s.id.to_string());
        return Ok(DiffContent::Submodule {
            old: commit(old),
            new: commit(new),
        });
    }
    if let (Some(o), Some(n)) = (old, new)
        && o.id == n.id
    {
        return Ok(DiffContent::Unchanged);
    }

    // Sizes first: from the object headers, without reading or decompressing the contents.
    let size = |side: Option<Side>| -> Result<Option<Option<u64>>, String> {
        match side {
            None => Ok(Some(None)),
            Some(s) => Ok(repo
                .try_find_header(s.id)
                .map_err(|e| e.to_string())?
                .map(|h| Some(h.size()))),
        }
    };
    let (Some(old_size), Some(new_size)) = (size(old)?, size(new)?) else {
        return Ok(DiffContent::Missing);
    };
    if old_size.max(new_size).unwrap_or(0) > MAX_FILE_BYTES {
        return Ok(DiffContent::TooLarge { old_size, new_size });
    }

    // Compare what git stores: never through the external programs a repository may configure.
    let mut cache = repo
        .diff_resource_cache(pipeline::Mode::ToGit, pipeline::WorktreeRoots::default())
        .map_err(|e| e.to_string())?;
    for (side, path, kind) in [
        (old, old_path, ResourceKind::OldOrSource),
        (new, new_path, ResourceKind::NewOrDestination),
    ] {
        cache
            .set_resource(
                side.map(|s| s.id),
                side.map_or(EntryKind::Blob, |s| s.kind),
                path.into(),
                kind,
                &repo.objects,
            )
            .map_err(|e| e.to_string())?;
    }
    let prepared = cache.prepare_diff().map_err(|e| e.to_string())?;
    let (algorithm, change) = match prepared.operation {
        Operation::InternalDiff { algorithm, change } => (algorithm, change),
        Operation::ExternalCommand { change, .. } => (gix::diff::blob::Algorithm::default(), change),
        Operation::SourceOrDestinationIsBinary => return Ok(DiffContent::Binary { old_size, new_size }),
        Operation::NeitherExists => return Err("nothing to compare".into()),
    };

    let input = change.patch_input();
    let diff = gix::diff::blob::diff_with_slider_heuristics(algorithm, &input);
    let (hunks, truncated) = UnifiedDiff::new(&diff, &input, Collector::default(), ContextSize::symmetrical(CONTEXT))
        .consume()
        .map_err(|e| e.to_string())?;
    Ok(DiffContent::Text {
        hunks,
        added: diff.count_additions(),
        removed: diff.count_removals(),
        truncated,
    })
}

/// Collects the hunks of a unified diff, up to [`MAX_DIFF_LINES`] lines.
#[derive(Default)]
struct Collector {
    hunks: Vec<Hunk>,
    lines: usize,
    truncated: bool,
}

impl ConsumeHunk for Collector {
    type Out = (Vec<Hunk>, bool);

    fn consume_hunk(&mut self, header: HunkHeader, lines: &[(DiffLineKind, &[u8])]) -> std::io::Result<()> {
        let room = MAX_DIFF_LINES - self.lines;
        if self.truncated || room == 0 {
            self.truncated = true;
            return Ok(());
        }
        if lines.len() > room {
            self.truncated = true;
        }
        // An empty side starts at line 0, as git writes it (`@@ -0,0 +1,3 @@`).
        let start = |start: u32, len: u32| if len == 0 { start.saturating_sub(1) } else { start };
        let (mut old, mut new) = (header.before_hunk_start, header.after_hunk_start);
        let lines: Vec<Line> = lines
            .iter()
            .take(room)
            .map(|&(kind, text)| {
                let (kind, o, n) = match kind {
                    DiffLineKind::Context => (LineKind::Context, Some(old), Some(new)),
                    DiffLineKind::Remove => (LineKind::Removed, Some(old), None),
                    DiffLineKind::Add => (LineKind::Added, None, Some(new)),
                };
                old += u32::from(o.is_some());
                new += u32::from(n.is_some());
                Line {
                    kind,
                    old: o,
                    new: n,
                    text: String::from_utf8_lossy(text).into_owned(),
                }
            })
            .collect();
        self.lines += lines.len();
        self.hunks.push(Hunk {
            old_start: start(header.before_hunk_start, header.before_hunk_len),
            old_lines: header.before_hunk_len,
            new_start: start(header.after_hunk_start, header.after_hunk_len),
            new_lines: header.after_hunk_len,
            lines,
        });
        Ok(())
    }

    fn finish(self) -> Self::Out {
        (self.hunks, self.truncated)
    }
}
