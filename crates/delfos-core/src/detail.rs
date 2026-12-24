//! Details of one commit, read on demand for the detail panel: the rows of the graph only carry
//! what the list shows (summary, author, date).

use std::path::Path;

use serde::Serialize;

use crate::branches::Place;
use crate::changes::{Changes, changes};
use crate::history::History;
use crate::repo::Error;
use crate::stash::message;

/// Who and when, as recorded in the commit.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Signature {
    pub name: String,
    pub email: String,
    /// Seconds since the Unix epoch.
    pub time: i64,
    /// Offset from UTC of the time zone it was recorded in, in seconds (`+0100` is 3600).
    pub offset: i32,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Parent {
    pub id: String,
    pub short_id: String,
    pub summary: String,
    /// Row and color of the parent in the graph; `None` when it is not in it (a shallow clone).
    pub place: Option<Place>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CommitDetail {
    pub id: String,
    pub short_id: String,
    /// First paragraph of the message, on one line (what `git log --oneline` shows).
    pub summary: String,
    /// The rest of the message after the blank line, if any.
    pub body: Option<String>,
    /// The whole message, as written.
    pub message: String,
    pub author: Signature,
    pub committer: Signature,
    /// First parent first. For a stash, only the commit it was saved on.
    pub parents: Vec<Parent>,
    /// Files changed against the first parent; `None` when it is not in the repository (a shallow clone).
    pub changes: Option<Changes>,
}

/// Reads the commit `id` (full hexadecimal id) of the repository containing `path`. `history` gives
/// the parents their place in the graph.
///
/// # Errors
///
/// If no repository contains `path`, `id` is not a valid id, or the commit cannot be read.
pub fn commit_detail(path: impl AsRef<Path>, id: &str, history: &History) -> Result<CommitDetail, Error> {
    let repo = gix::discover(path.as_ref()).map_err(|e| Error::Discover(e.to_string()))?;
    let err = |e: &dyn std::fmt::Display| Error::Commit {
        id: id.to_owned(),
        reason: e.to_string(),
    };
    let oid = gix::ObjectId::from_hex(id.as_bytes()).map_err(|e| err(&e))?;
    let commit = repo.find_commit(oid).map_err(|e| err(&e))?;
    let decoded = commit.decode().map_err(|e| err(&e))?;

    let id = oid.to_string();
    let is_stash = history
        .place_of(&id)
        .is_some_and(|place| history.rows[place.row].stash.is_some());
    // The other parents of a stash are how git saves it, not history.
    let parents_shown = if is_stash { 1 } else { usize::MAX };
    let clean = |text: String| if is_stash { message(&text).to_owned() } else { text };

    let body = decoded
        .message()
        .body
        .map(|b| b.to_string().trim_end().to_owned())
        .filter(|b| !b.is_empty());
    let parents = decoded
        .parents()
        .take(parents_shown)
        .map(|parent| {
            let id = parent.to_string();
            let summary = repo
                .find_commit(parent)
                .ok()
                .and_then(|c| c.message().ok().map(|m| m.summary().to_string()))
                .unwrap_or_default();
            Parent {
                short_id: short(&id),
                place: history.place_of(&id),
                summary,
                id,
            }
        })
        .collect();

    Ok(CommitDetail {
        short_id: short(&id),
        id,
        summary: clean(decoded.message_summary().to_string()),
        body,
        message: clean(decoded.message.to_string().trim_end().to_owned()),
        author: signature(decoded.author().map_err(|e| err(&e))?),
        committer: signature(decoded.committer().map_err(|e| err(&e))?),
        parents,
        changes: changes(&repo, &commit).map_err(|e| err(&e))?,
    })
}

fn short(id: &str) -> String {
    id.chars().take(7).collect()
}

fn signature(s: gix::actor::SignatureRef<'_>) -> Signature {
    let time = s.time().unwrap_or_default();
    Signature {
        name: s.name.to_string().trim().to_owned(),
        email: s.email.to_string().trim().to_owned(),
        time: time.seconds,
        offset: time.offset,
    }
}
