//! Knowing when the repository changes what Delfos shows (spec 0016, ADR 0016): a look every 300 ms at the date and
//! size of the files git keeps its references in, and a fingerprint of the references themselves to tell a real change
//! from a rewrite.

use std::collections::hash_map::DefaultHasher;
use std::hash::{Hash, Hasher};
use std::path::Path;
use std::sync::mpsc::{self, RecvTimeoutError};
use std::thread;
use std::time::Duration;

use gix::refs::Category;

use crate::repo::Error;

/// How often the reference files are looked at. A change is told once they stay the same for one more look, so a
/// rebase or a fetch, which write many references in a row, is told once.
const EVERY: Duration = Duration::from_millis(300);

/// Watches while it lives; dropping it stops the watch.
pub struct RepoWatcher {
    /// Nothing is sent: dropping it disconnects the channel, which ends the thread.
    _stop: mpsc::Sender<()>,
}

/// Watches the repository containing `path` and calls `on_change`, from a thread of its own, once its references, its
/// worktrees or its configuration have changed and settled. A call means "check": the change may leave the references
/// as they were, which [`refs_state`] tells.
///
/// It keeps no file or folder open, unlike the change notifications of the system: on Windows those would stop the
/// repository folder from being renamed, moved or deleted while Delfos shows it.
///
/// # Errors
///
/// If no repository contains `path`.
pub fn watch(path: impl AsRef<Path>, on_change: impl Fn() + Send + 'static) -> Result<RepoWatcher, Error> {
    let repo = gix::discover(path.as_ref()).map_err(|e| Error::Discover(e.to_string()))?;
    // The common folder holds the references of every worktree, and the `HEAD` of each one.
    let root = repo.common_dir().to_path_buf();
    let (stop, stopped) = mpsc::channel::<()>();

    thread::spawn(move || {
        let mut last = files_state(&root);
        let mut settling = false;
        while let Err(RecvTimeoutError::Timeout) = stopped.recv_timeout(EVERY) {
            let now = files_state(&root);
            if now != last {
                last = now;
                settling = true;
            } else if settling {
                settling = false;
                on_change();
            }
        }
    });
    Ok(RepoWatcher { _stop: stop })
}

/// The list of stashes. `refs/stash` only says which one is the latest: it stays the same when an older one is dropped.
const STASHES: &str = "logs/refs/stash";

/// When and how big the files that change what Delfos shows were last written: `HEAD`, the packed references, the
/// configuration (upstreams, git flow), local and remote branches and tags, the list of stashes, and the `HEAD` of each
/// worktree. Not the index, the objects, the other reflogs or the `.lock` files git writes first. Reading it opens no
/// file.
fn files_state(root: &Path) -> u64 {
    let mut hasher = DefaultHasher::new();
    for file in ["HEAD", "packed-refs", "config", STASHES] {
        stamp(&root.join(file), &mut hasher);
    }
    for kind in ["heads", "remotes", "tags"] {
        walk(&root.join("refs").join(kind), &mut hasher);
    }
    for worktree in sorted_entries(&root.join("worktrees")) {
        let dir = worktree.path();
        stamp(&dir.join("HEAD"), &mut hasher);
        stamp(&dir.join("gitdir"), &mut hasher);
    }
    hasher.finish()
}

fn stamp(path: &Path, hasher: &mut DefaultHasher) {
    path.hash(hasher);
    std::fs::metadata(path)
        .ok()
        .map(|m| (m.modified().ok(), m.len()))
        .hash(hasher);
}

/// Every loose reference under `dir`, and its folders, by name, date and size.
fn walk(dir: &Path, hasher: &mut DefaultHasher) {
    for entry in sorted_entries(dir) {
        let path = entry.path();
        if path.extension().is_some_and(|e| e == "lock") {
            continue;
        }
        if entry.file_type().is_ok_and(|t| t.is_dir()) {
            walk(&path, hasher);
        } else {
            path.hash(hasher);
            // On Windows the listing already brings the date and size: no file is opened.
            entry.metadata().ok().map(|m| (m.modified().ok(), m.len())).hash(hasher);
        }
    }
}

fn sorted_entries(dir: &Path) -> Vec<std::fs::DirEntry> {
    let mut entries: Vec<_> = std::fs::read_dir(dir).map_or_else(|_| Vec::new(), |e| e.flatten().collect());
    entries.sort_by_key(std::fs::DirEntry::file_name);
    entries
}

/// A fingerprint of what [`watch`] looks at: branches, tags and their targets, stashes, the `HEAD` of every worktree,
/// and the configuration. The same fingerprint means the history read with it is still what the repository holds.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct RefsState(u64);

/// The fingerprint of the repository containing `path` now.
///
/// # Errors
///
/// If no repository contains `path`, or if its references cannot be read.
pub fn refs_state(path: impl AsRef<Path>) -> Result<RefsState, Error> {
    let repo = gix::discover(path.as_ref()).map_err(|e| Error::Discover(e.to_string()))?;
    of(&repo)
}

/// The fingerprint of an open repository.
pub(crate) fn of(repo: &gix::Repository) -> Result<RefsState, Error> {
    let err = |e: &dyn std::fmt::Display| Error::References(e.to_string());
    let mut refs = Vec::new();
    for reference in repo.references().map_err(|e| err(&e))?.all().map_err(|e| err(&e))? {
        let Ok(reference) = reference else { continue };
        if matches!(
            reference.name().category(),
            Some(Category::LocalBranch | Category::RemoteBranch | Category::Tag)
        ) {
            // Loose or packed, a reference is the same name and target: `git gc` changes neither.
            let target = match reference.target() {
                gix::refs::TargetRef::Object(id) => id.to_string(),
                gix::refs::TargetRef::Symbolic(name) => name.as_bstr().to_string(),
            };
            refs.push((reference.name().as_bstr().to_string(), target));
        }
    }
    refs.sort();

    let common = repo.common_dir();
    let mut heads = vec![(String::new(), read(&common.join("HEAD")))];
    for worktree in sorted_entries(&common.join("worktrees")) {
        let dir = worktree.path();
        let mut both = read(&dir.join("HEAD"));
        both.extend(read(&dir.join("gitdir")));
        heads.push((worktree.file_name().to_string_lossy().into_owned(), both));
    }

    let mut hasher = DefaultHasher::new();
    refs.hash(&mut hasher);
    heads.hash(&mut hasher);
    read(&common.join("config")).hash(&mut hasher);
    read(&common.join(STASHES)).hash(&mut hasher);
    Ok(RefsState(hasher.finish()))
}

/// A file's bytes, or nothing when it is not there.
fn read(path: &Path) -> Vec<u8> {
    std::fs::read(path).unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::files_state;
    use std::fs;
    use std::path::Path;

    fn write(root: &Path, file: &str, content: &str) {
        let path = root.join(file);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, content).unwrap();
    }

    #[test]
    fn watches_only_what_changes_the_view() {
        let tmp = tempfile::tempdir().unwrap();
        let root = tmp.path();
        write(root, "HEAD", "ref: refs/heads/main\n");
        write(root, "refs/heads/main", "1111\n");
        write(root, "worktrees/wt/HEAD", "ref: refs/heads/other\n");
        let before = files_state(root);

        for file in [
            "index",
            "HEAD.lock",
            "refs/heads/main.lock",
            "refs/stash",
            "refs/notes/commits",
            "objects/ab/cdef",
            "logs/HEAD",
            "logs/refs/stash.lock",
            "FETCH_HEAD",
            "ORIG_HEAD",
            "worktrees/wt/index",
        ] {
            write(root, file, "x");
            assert_eq!(files_state(root), before, "{file} should not count");
        }

        let mut seen = files_state(root);
        for file in [
            "refs/heads/feature/a",
            "refs/remotes/origin/main",
            "refs/tags/v1",
            "logs/refs/stash",
            "packed-refs",
            "config",
            "worktrees/wt/HEAD",
            "worktrees/wt/gitdir",
            "refs/heads/main",
            "HEAD",
        ] {
            write(root, file, "a longer content than before\n");
            let now = files_state(root);
            assert_ne!(now, seen, "{file} should count");
            seen = now;
        }
    }
}
