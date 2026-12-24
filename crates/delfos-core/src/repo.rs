use std::collections::HashSet;
use std::path::Path;

use gix::refs::Category;
use serde::Serialize;

use crate::history::History;
use crate::model::{CommitInfo, Head, RefKind, RefLabel};

/// Why reading a repository failed. It reaches the UI as `{ code, detail }`, and the UI writes it in the chosen
/// language (ADR 0015): `Display` is only for logs. The `String`s are what gitoxide said, in English.
#[derive(Debug, thiserror::Error, Serialize)]
#[serde(tag = "code", content = "detail", rename_all = "kebab-case")]
pub enum Error {
    #[error("no git repository at that path: {0}")]
    Discover(String),
    #[error("could not read the references: {0}")]
    References(String),
    #[error("could not walk the history: {0}")]
    Walk(String),
    #[error("could not read commit {id}: {reason}")]
    Commit { id: String, reason: String },
    #[error("could not compare {file} in {id}: {reason}")]
    Diff { file: String, id: String, reason: String },
    /// The file is neither in the commit nor in its first parent.
    #[error("{file} is neither in {id} nor in its first parent")]
    FileNotFound { file: String, id: String },
}

/// Opens the repository containing `path` and lays out the history reachable from all local
/// branches, remote branches, tags and `HEAD`, with its stashes.
///
/// # Errors
///
/// If no repository contains `path`, or if its references or objects cannot be read.
pub fn load(path: impl AsRef<Path>) -> Result<History, Error> {
    let repo = gix::discover(path.as_ref()).map_err(|e| Error::Discover(e.to_string()))?;

    // Taken first: if the references change while the history is read, the next check reads it again.
    let state = crate::watch::of(&repo)?;
    let head = read_head(&repo);
    let refs = read_refs(&repo, head.as_ref())?;

    let mut tips: Vec<gix::ObjectId> = refs
        .iter()
        .filter_map(|r| gix::ObjectId::from_hex(r.target.as_bytes()).ok())
        .collect();
    if let Some(h) = &head {
        tips.extend(gix::ObjectId::from_hex(h.target.as_bytes()).ok());
    }
    let branches = crate::branches::read(&repo);
    // A worktree with a detached HEAD may point at commits no reference reaches.
    tips.extend(
        branches
            .worktrees
            .iter()
            .filter_map(|w| w.target.as_deref())
            .filter_map(|t| gix::ObjectId::from_hex(t.as_bytes()).ok()),
    );
    // The commit a stash was saved on may be in no branch any more, after an amend or a rebase.
    let mut stashes = crate::stash::read(&repo);
    tips.extend(
        stashes
            .iter()
            .flat_map(|s| &s.parents)
            .filter_map(|p| gix::ObjectId::from_hex(p.as_bytes()).ok()),
    );
    tips.sort();
    tips.dedup();

    let mut commits = read_commits(&repo, tips)?;
    if !stashes.is_empty() {
        // One that a branch or a tag points at is already there, as the commit it is.
        let ids: HashSet<&str> = stashes.iter().map(|s| s.id.as_str()).collect();
        let shown: HashSet<String> = commits
            .iter()
            .filter(|c| ids.contains(c.id.as_str()))
            .map(|c| c.id.clone())
            .collect();
        stashes.retain(|s| !shown.contains(&s.id));
        commits.append(&mut stashes);
    }
    let mut history = History::build(commits, refs, head);
    history.place_branches(branches);
    history.refs = state;
    Ok(history)
}

fn read_head(repo: &gix::Repository) -> Option<Head> {
    // An unborn branch (fresh repository without commits) has no head id.
    let target = repo.head_id().ok()?.to_string();
    let branch = repo
        .head_name()
        .ok()
        .flatten()
        .map(|name| name.as_ref().shorten().to_string());
    Some(Head { branch, target })
}

fn read_refs(repo: &gix::Repository, head: Option<&Head>) -> Result<Vec<RefLabel>, Error> {
    let err = |e: &dyn std::fmt::Display| Error::References(e.to_string());
    let platform = repo.references().map_err(|e| err(&e))?;
    let mut labels = Vec::new();

    for reference in platform.all().map_err(|e| err(&e))? {
        let Ok(mut reference) = reference else { continue };
        let Some((category, short)) = reference.name().category_and_short_name() else {
            continue;
        };
        let kind = match category {
            Category::LocalBranch => RefKind::Local,
            Category::RemoteBranch => RefKind::Remote,
            Category::Tag => RefKind::Tag,
            _ => continue,
        };
        let name = short.to_string();
        // `origin/HEAD` is a symbolic pointer to the default branch, not a branch of its own.
        if kind == RefKind::Remote && name.ends_with("/HEAD") {
            continue;
        }
        // Peel annotated tags down to the commit; skip tags pointing at trees or blobs.
        let Ok(commit) = reference.peel_to_commit() else {
            continue;
        };
        let target = commit.id().to_string();
        let current = kind == RefKind::Local && head.and_then(|h| h.branch.as_deref()) == Some(name.as_str());
        labels.push(RefLabel {
            name,
            kind,
            target,
            current,
        });
    }
    Ok(labels)
}

fn read_commits(repo: &gix::Repository, tips: Vec<gix::ObjectId>) -> Result<Vec<CommitInfo>, Error> {
    let err = |e: &dyn std::fmt::Display| Error::Walk(e.to_string());
    if tips.is_empty() {
        return Ok(Vec::new());
    }

    // The walk order does not matter: `History::build` sorts the commits itself.
    let walk = repo.rev_walk(tips).all().map_err(|e| err(&e))?;
    let mut commits = Vec::new();
    for info in walk {
        let info = info.map_err(|e| err(&e))?;
        let commit = info.object().map_err(|e| err(&e))?;
        commits.push(commit_info(&commit).map_err(|e| err(&e))?);
    }
    Ok(commits)
}

pub(crate) fn commit_info(commit: &gix::Commit<'_>) -> Result<CommitInfo, gix::Error> {
    let decoded = commit.decode()?;
    let author = decoded.author()?;
    let committer = decoded.committer()?;
    Ok(CommitInfo {
        id: commit.id.to_string(),
        parents: decoded.parents().map(|p| p.to_string()).collect(),
        author_name: author.name.to_string().trim().to_owned(),
        author_email: author.email.to_string().trim().to_owned(),
        author_time: author.seconds(),
        commit_time: committer.seconds(),
        summary: decoded.message_summary().to_string(),
        stash: None,
    })
}
