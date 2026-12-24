use serde::Serialize;

use crate::graph::Segment;

/// A commit as read from the repository, before any layout.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CommitInfo {
    /// Full hexadecimal object id.
    pub id: String,
    /// Full hexadecimal ids of the parents, first parent first.
    pub parents: Vec<String>,
    pub author_name: String,
    pub author_email: String,
    /// Author timestamp, seconds since the Unix epoch. Shown in the UI.
    pub author_time: i64,
    /// Committer timestamp, seconds since the Unix epoch. Used for ordering.
    pub commit_time: i64,
    /// First line of the commit message.
    pub summary: String,
    /// For a stash, its number: the 1 of `stash@{1}`. Its only parent is then the commit it was saved on.
    pub stash: Option<usize>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum RefKind {
    Local,
    Remote,
    Tag,
}

/// A branch or tag pointing at a commit.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RefLabel {
    /// Short name, e.g. `master`, `origin/master` or `v1.0.0`.
    pub name: String,
    pub kind: RefKind,
    /// Full hexadecimal id of the commit the reference points at (tags are peeled).
    #[serde(skip)]
    pub target: String,
    /// True for the local branch currently checked out.
    pub current: bool,
}

/// Where `HEAD` points.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Head {
    /// Checked-out branch short name, or `None` when `HEAD` is detached.
    pub branch: Option<String>,
    /// Full hexadecimal id of the commit `HEAD` resolves to.
    pub target: String,
}

/// One row of the graph, ready to be sent to the UI.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Row {
    pub id: String,
    pub short_id: String,
    pub summary: String,
    pub author: String,
    pub email: String,
    pub time: i64,
    /// Lane (column) of the commit node.
    pub lane: u16,
    /// Color index of the commit node; the UI maps it onto its palette.
    pub color: u16,
    /// Graph segments crossing this row.
    pub segments: Vec<Segment>,
    pub refs: Vec<RefLabel>,
    pub is_head: bool,
    pub is_merge: bool,
    /// For a stash, its number: the 1 of `stash@{1}`.
    pub stash: Option<usize>,
}
