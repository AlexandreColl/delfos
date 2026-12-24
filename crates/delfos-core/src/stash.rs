//! The stashes of a repository, to draw them hanging from their commit (spec 0018).
//!
//! `git stash` saves the changes as a commit with two or three parents: the commit it was saved on, another one with the
//! index and, with `-u`, a third one, without parents, that holds only the new files. `refs/stash` points at the latest
//! stash; the others are only in its reflog.

use std::collections::HashSet;

use gix::ObjectId;

use crate::model::CommitInfo;
use crate::repo::commit_info;

/// Every stash `git stash list` shows, latest first, with the commit it was saved on as its only parent. One that cannot
/// be read is left out.
pub(crate) fn read(repo: &gix::Repository) -> Vec<CommitInfo> {
    let Ok(Some(reference)) = repo.try_find_reference("refs/stash") else {
        return Vec::new();
    };
    let mut log = reference.log_iter();
    let Ok(Some(lines)) = log.all() else {
        return Vec::new();
    };
    let ids: Vec<Option<ObjectId>> = lines.map(|line| line.ok().map(|l| l.new_oid())).collect();
    let mut seen = HashSet::new();
    ids.into_iter()
        .rev()
        .enumerate()
        .filter_map(|(number, id)| stash(repo, id?, number))
        .filter(|s| seen.insert(s.id.clone()))
        .collect()
}

fn stash(repo: &gix::Repository, id: ObjectId, number: usize) -> Option<CommitInfo> {
    let commit = repo.find_commit(id).ok()?;
    let mut info = commit_info(&commit).ok()?;
    info.parents.truncate(1);
    // Without its commit there is nothing to hang it from.
    let base = ObjectId::from_hex(info.parents.first()?.as_bytes()).ok()?;
    repo.find_commit(base).ok()?;
    info.summary = message(&info.summary).to_owned();
    info.stash = Some(number);
    Some(info)
}

/// The message of a stash without the «On main: » git puts before it. One saved without a message keeps what git wrote:
/// «WIP on main: 1a2b3c4 …».
pub(crate) fn message(written: &str) -> &str {
    written
        .strip_prefix("On ")
        .and_then(|rest| rest.split_once(": "))
        .map_or(written, |(_branch, message)| message)
}

/// The new files a stash saved with `git stash -u`, as a tree; `None` for any other stash or commit. A merge of three
/// parents whose third one is a root commit looks the same, but its files are already in the merge.
pub(crate) fn new_files<'repo>(commit: &gix::Commit<'repo>) -> Option<gix::Tree<'repo>> {
    let mut parents = commit.parent_ids().skip(2);
    let (Some(third), None) = (parents.next(), parents.next()) else {
        return None;
    };
    let third = third.object().ok()?.try_into_commit().ok()?;
    if third.parent_ids().next().is_some() {
        return None;
    }
    third.tree().ok()
}

#[cfg(test)]
mod tests {
    use super::message;

    #[test]
    fn drops_what_git_puts_before_the_message() {
        assert_eq!(message("On main: Formulario: a medias"), "Formulario: a medias");
        assert_eq!(message("On feature/pagos: probar"), "probar");
        assert_eq!(message("On (no branch): sin rama"), "sin rama");
        assert_eq!(
            message("WIP on main: 1a2b3c4 On hold: later"),
            "WIP on main: 1a2b3c4 On hold: later"
        );
        assert_eq!(message("On hold"), "On hold");
    }
}
