use std::collections::HashMap;

use crate::branches::{Branches, Place};
use crate::graph;
use crate::model::{CommitInfo, Head, RefLabel, Row};
use crate::order::date_order;
use crate::watch::RefsState;

/// The laid-out history of a repository.
#[derive(Debug, Clone)]
pub struct History {
    pub rows: Vec<Row>,
    /// How many rows are commits: the rest are stashes.
    pub commits: usize,
    pub max_lanes: usize,
    pub head: Option<Head>,
    /// Branch sidebar; empty unless the history was read with [`crate::load`].
    pub branches: Branches,
    /// What the references were when the history was read with [`crate::load`]: a different [`crate::refs_state`]
    /// means it has to be read again.
    pub refs: RefsState,
}

impl History {
    /// Row and color of a commit in the graph, by full id. Linear in the number of rows: meant for
    /// a single lookup, such as `HEAD`.
    #[must_use]
    pub fn place_of(&self, id: &str) -> Option<Place> {
        self.rows.iter().position(|r| r.id == id).map(|row| Place {
            row,
            color: self.rows[row].color,
        })
    }

    /// Fills the graph position of every sidebar entry.
    pub(crate) fn place_branches(&mut self, mut branches: Branches) {
        let index: HashMap<&str, Place> = self
            .rows
            .iter()
            .enumerate()
            .map(|(row, r)| (r.id.as_str(), Place { row, color: r.color }))
            .collect();
        branches.place(|id| index.get(id).copied());
        self.branches = branches;
    }

    /// Orders the commits, computes the lane layout and attaches references to their rows.
    ///
    /// Parents missing from `commits` (e.g. in a shallow clone) are ignored.
    #[must_use]
    pub fn build(commits: Vec<CommitInfo>, refs: Vec<RefLabel>, head: Option<Head>) -> Self {
        let index: HashMap<&str, usize> = commits.iter().enumerate().map(|(i, c)| (c.id.as_str(), i)).collect();
        let parents: Vec<Vec<usize>> = commits
            .iter()
            .map(|c| {
                c.parents
                    .iter()
                    .filter_map(|p| index.get(p.as_str()).copied())
                    .collect()
            })
            .collect();
        let times: Vec<i64> = commits.iter().map(|c| c.commit_time).collect();

        let order = date_order(&parents, &times);
        let mut row_of = vec![0usize; commits.len()];
        for (row, &i) in order.iter().enumerate() {
            row_of[i] = row;
        }
        let row_parents: Vec<Vec<usize>> = order
            .iter()
            .map(|&i| parents[i].iter().map(|&p| row_of[p]).collect())
            .collect();
        let stashes: Vec<usize> = (0..order.len())
            .filter(|&row| commits[order[row]].stash.is_some())
            .collect();
        let layout = graph::layout(&row_parents, &stashes);

        let mut refs_by_target: HashMap<String, Vec<RefLabel>> = HashMap::new();
        for r in refs {
            refs_by_target.entry(r.target.clone()).or_default().push(r);
        }
        let head_target = head.as_ref().map(|h| h.target.as_str());

        let mut by_row: Vec<(usize, CommitInfo)> =
            commits.into_iter().enumerate().map(|(i, c)| (row_of[i], c)).collect();
        by_row.sort_unstable_by_key(|&(row, _)| row);
        let rows: Vec<Row> = by_row
            .into_iter()
            .zip(layout.rows)
            .map(|((_, c), g)| {
                let mut refs = refs_by_target.remove(&c.id).unwrap_or_default();
                // Current branch first, then local branches, remotes and tags.
                refs.sort_by(|a, b| (!a.current, a.kind as u8, &a.name).cmp(&(!b.current, b.kind as u8, &b.name)));
                Row {
                    short_id: c.id.chars().take(7).collect(),
                    is_head: head_target == Some(c.id.as_str()),
                    is_merge: c.parents.len() > 1,
                    stash: c.stash,
                    id: c.id,
                    summary: c.summary,
                    author: c.author_name,
                    email: c.author_email,
                    time: c.author_time,
                    lane: g.lane,
                    color: g.color,
                    segments: g.segments,
                    refs,
                }
            })
            .collect();

        History {
            commits: rows.len() - stashes.len(),
            rows,
            max_lanes: layout.max_lanes,
            head,
            branches: Branches::default(),
            refs: RefsState::default(),
        }
    }
}
