//! Lane layout of the commit graph.
//!
//! Rows are processed top to bottom. A *lane* is a column that, at any given row, is waiting
//! for one specific commit further down. Each row is split in two halves around the commit
//! node, so every edge is expressed as segments local to a single row:
//!
//! ```text
//!   top     ──  lanes arriving from the row above
//!   center  ●   the commit node
//!   bottom  ──  lanes leaving towards the row below
//! ```
//!
//! A branch line therefore runs straight down its own lane and only bends into its parent at
//! the parent's row, which is what makes forks read naturally.
//!
//! Stashes are placed once every commit has its lane, in the lanes left free, so they never move a branch.

use serde::Serialize;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum SegmentKind {
    /// From `from` at the top of the row to `to` at the node (center).
    Top,
    /// From `from` at the node (center) to `to` at the bottom of the row.
    Bottom,
    /// Straight through the row on lane `from` (`to == from`), unrelated to the node.
    Pass,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct Segment {
    pub kind: SegmentKind,
    pub from: u16,
    pub to: u16,
    pub color: u16,
    /// Part of the line from a stash to its commit.
    pub stash: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RowGraph {
    pub lane: u16,
    pub color: u16,
    pub segments: Vec<Segment>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Layout {
    pub rows: Vec<RowGraph>,
    /// Width of the graph in lanes.
    pub max_lanes: usize,
}

#[derive(Debug, Clone, Copy)]
struct Slot {
    /// Row index of the commit this lane is waiting for.
    target: usize,
    color: u16,
}

/// Computes the lane layout.
///
/// `parents[row]` lists the row indices of the parents of the commit at `row`, first parent
/// first. Rows must be in topological order: every parent index is greater than its child's.
///
/// `stashes` are the rows that are a stash, from top to bottom: their first parent is the commit they were saved on.
#[must_use]
pub fn layout(parents: &[Vec<usize>], stashes: &[usize]) -> Layout {
    let mut is_stash = vec![false; parents.len()];
    for &row in stashes {
        is_stash[row] = true;
    }
    let mut lanes: Vec<Option<Slot>> = Vec::new();
    let mut rows = Vec::with_capacity(parents.len());
    let mut max_lanes = 0;
    let mut next_color: u16 = 0;
    let mut new_color = || {
        let c = next_color;
        next_color = next_color.wrapping_add(1);
        c
    };

    for (row, row_parents) in parents.iter().enumerate() {
        let mut segments = Vec::new();

        if is_stash[row] {
            // The branches only pass by: its own lane comes at the end.
            pass(&lanes, &mut segments);
            rows.push(RowGraph {
                lane: 0,
                color: 0,
                segments,
            });
            continue;
        }

        // Lanes coming from above that end at this commit, with their colors.
        let arriving: Vec<(usize, u16)> = lanes
            .iter()
            .enumerate()
            .filter_map(|(i, s)| s.filter(|s| s.target == row).map(|s| (i, s.color)))
            .collect();

        let (node, node_color) = arriving
            .first()
            .copied()
            .unwrap_or_else(|| (free_lane(&mut lanes), new_color()));

        for &(lane, color) in &arriving {
            segments.push(seg(SegmentKind::Top, lane, node, color));
            lanes[lane] = None;
        }

        pass(&lanes, &mut segments);

        if let Some((&first, others)) = row_parents.split_first() {
            debug_assert!(
                row_parents.iter().all(|&p| p > row),
                "rows are not in topological order"
            );

            // The node's lane keeps going towards the first parent, even if another lane already
            // waits for it: both lines then meet at the parent's row, where the fork happened.
            lanes[node] = Some(Slot {
                target: first,
                color: node_color,
            });
            segments.push(seg(SegmentKind::Bottom, node, node, node_color));

            // Merged parents join an existing lane when possible, otherwise open a new one.
            for &parent in others {
                let existing = lanes
                    .iter()
                    .enumerate()
                    .find_map(|(i, s)| s.filter(|s| s.target == parent).map(|s| (i, s.color)));
                let (lane, color) = existing.unwrap_or_else(|| {
                    let lane = free_lane(&mut lanes);
                    let color = new_color();
                    lanes[lane] = Some(Slot { target: parent, color });
                    (lane, color)
                });
                segments.push(seg(SegmentKind::Bottom, node, lane, color));
            }
        }

        max_lanes = max_lanes.max(lanes.len()).max(node + 1);
        while lanes.last().is_some_and(Option::is_none) {
            lanes.pop();
        }

        rows.push(RowGraph {
            lane: lane_id(node),
            color: node_color,
            segments,
        });
    }

    for &row in stashes {
        let lane = place_stash(&mut rows, row, parents[row].first().copied(), &is_stash, max_lanes);
        max_lanes = max_lanes.max(lane + 1);
    }

    Layout { rows, max_lanes }
}

/// The lanes that cross a row without touching its node.
fn pass(lanes: &[Option<Slot>], segments: &mut Vec<Segment>) {
    for (lane, slot) in lanes.iter().enumerate() {
        if let Some(slot) = slot {
            segments.push(seg(SegmentKind::Pass, lane, lane, slot.color));
        }
    }
}

/// Gives the stash at `row` the first lane that is free all the way down to `base`, the row of its commit, and draws
/// the line between them in the color of the commit. `max_lanes` is the width of the graph so far. Returns the lane.
fn place_stash(rows: &mut [RowGraph], row: usize, base: Option<usize>, is_stash: &[bool], max_lanes: usize) -> usize {
    let end = base.unwrap_or(row);
    // One more than the graph has, so there is always a free one.
    let mut taken = vec![false; max_lanes + 1];
    for (r, stash) in rows[row..=end].iter().zip(&is_stash[row..=end]) {
        for s in &r.segments {
            taken[usize::from(s.from)] = true;
            taken[usize::from(s.to)] = true;
        }
        // A stash without its place yet has no lane.
        if !stash {
            taken[usize::from(r.lane)] = true;
        }
    }
    let free = taken.iter().position(|taken| !taken).unwrap_or(max_lanes);
    let lane = lane_id(free);

    rows[row].lane = lane;
    if let Some(base) = base {
        let RowGraph { lane: to, color, .. } = rows[base];
        let segment = |kind, to| Segment {
            kind,
            from: lane,
            to,
            color,
            stash: true,
        };
        rows[row].color = color;
        rows[row].segments.push(segment(SegmentKind::Bottom, lane));
        for r in &mut rows[row + 1..base] {
            r.segments.push(segment(SegmentKind::Pass, lane));
        }
        rows[base].segments.push(segment(SegmentKind::Top, to));
    }
    free
}

fn free_lane(lanes: &mut Vec<Option<Slot>>) -> usize {
    if let Some(i) = lanes.iter().position(Option::is_none) {
        return i;
    }
    lanes.push(None);
    lanes.len() - 1
}

/// Lane index as sent to the UI. A graph wider than `u16::MAX` lanes cannot be drawn anyway, so
/// wider lanes are clamped instead of wrapping around onto other lanes.
fn lane_id(lane: usize) -> u16 {
    u16::try_from(lane).unwrap_or(u16::MAX)
}

fn seg(kind: SegmentKind, from: usize, to: usize, color: u16) -> Segment {
    Segment {
        kind,
        from: lane_id(from),
        to: lane_id(to),
        color,
        stash: false,
    }
}

#[cfg(test)]
mod tests {
    use super::SegmentKind::*;
    use super::*;

    fn kinds(row: &RowGraph) -> Vec<(SegmentKind, u16, u16)> {
        let mut v: Vec<_> = row.segments.iter().map(|s| (s.kind, s.from, s.to)).collect();
        v.sort_by_key(|&(k, f, t)| (k as u8, f, t));
        v
    }

    #[test]
    fn linear_history_uses_one_lane() {
        let l = layout(&[vec![1], vec![2], vec![]], &[]);
        assert_eq!(l.max_lanes, 1);
        assert!(l.rows.iter().all(|r| r.lane == 0 && r.color == l.rows[0].color));
        assert_eq!(kinds(&l.rows[0]), vec![(Bottom, 0, 0)]);
        assert_eq!(kinds(&l.rows[1]), vec![(Top, 0, 0), (Bottom, 0, 0)]);
        assert_eq!(kinds(&l.rows[2]), vec![(Top, 0, 0)]);
    }

    #[test]
    fn fork_bends_into_parent_row() {
        // 0: tip of branch A, 1: tip of branch B, 2: common parent.
        let l = layout(&[vec![2], vec![2], vec![]], &[]);
        assert_eq!(l.max_lanes, 2);
        assert_eq!((l.rows[0].lane, l.rows[1].lane, l.rows[2].lane), (0, 1, 0));
        assert_ne!(l.rows[0].color, l.rows[1].color);
        // Row 1: lane 0 passes through, the new branch starts below its node.
        assert_eq!(kinds(&l.rows[1]), vec![(Bottom, 1, 1), (Pass, 0, 0)]);
        // Row 2: both lanes arrive at the parent, lane 1 bends into lane 0.
        assert_eq!(kinds(&l.rows[2]), vec![(Top, 0, 0), (Top, 1, 0)]);
    }

    #[test]
    fn merge_opens_lane_for_second_parent() {
        // 0: merge of 1 (first parent) and 2; 1 and 2 both come from 3.
        let l = layout(&[vec![1, 2], vec![3], vec![3], vec![]], &[]);
        assert_eq!(kinds(&l.rows[0]), vec![(Bottom, 0, 0), (Bottom, 0, 1)]);
        assert_eq!(l.rows[2].lane, 1);
        assert_eq!(kinds(&l.rows[3]), vec![(Top, 0, 0), (Top, 1, 0)]);
        // The merged branch keeps its own color all the way down.
        let merged = l.rows[0].segments.iter().find(|s| s.to == 1).unwrap().color;
        assert_eq!(l.rows[2].color, merged);
    }

    #[test]
    fn merge_joins_existing_lane() {
        // 0: tip waiting for 2; 1: merge of 3 and 2 — 2 is already awaited by lane 0.
        let l = layout(&[vec![2], vec![3, 2], vec![3], vec![]], &[]);
        assert_eq!(l.rows[1].lane, 1);
        assert!(l.rows[1].segments.contains(&Segment {
            kind: Bottom,
            from: 1,
            to: 0,
            color: l.rows[0].color,
            stash: false,
        }));
        assert_eq!(l.max_lanes, 2);
    }

    #[test]
    fn freed_lanes_are_reused() {
        // Two short branches one after the other must not widen the graph.
        // 0 -> 2, 1 -> 2 (branch, ends at 2), 2 -> 4, 3 -> 4 (branch), 4 root.
        let l = layout(&[vec![2], vec![2], vec![4], vec![4], vec![]], &[]);
        assert_eq!(l.max_lanes, 2);
        assert_eq!(l.rows[3].lane, 1);
    }

    #[test]
    fn root_commits_free_their_lane() {
        // Two unrelated histories.
        let l = layout(&[vec![1], vec![], vec![3], vec![]], &[]);
        assert_eq!(l.max_lanes, 1);
        assert_ne!(l.rows[0].color, l.rows[2].color);
    }

    /// The segments of a row that are part of the line of a stash.
    fn stash_kinds(row: &RowGraph) -> Vec<(SegmentKind, u16, u16)> {
        let line = row.segments.iter().filter(|s| s.stash);
        line.map(|s| (s.kind, s.from, s.to)).collect()
    }

    #[test]
    fn a_stash_leaves_the_lane_of_its_branch_alone() {
        // 0: stash saved on 1, the tip of the only branch; 2 is its root.
        let l = layout(&[vec![1], vec![2], vec![]], &[0]);
        assert_eq!((l.rows[0].lane, l.rows[1].lane, l.rows[2].lane), (1, 0, 0));
        assert_eq!(kinds(&l.rows[0]), vec![(Bottom, 1, 1)]);
        assert_eq!(kinds(&l.rows[1]), vec![(Top, 1, 0), (Bottom, 0, 0)]);
        assert_eq!(kinds(&l.rows[2]), vec![(Top, 0, 0)]);
        assert_eq!(l.max_lanes, 2);
    }

    #[test]
    fn stashes_never_move_a_commit() {
        // Two branches with a merge, first without stashes and then with one on each of three commits.
        // 0: tip, 1: merge of 2 and 3, 2 and 3 from 4, 4 root.
        let alone = layout(&[vec![2], vec![2, 3], vec![4], vec![4], vec![]], &[]);
        // 0: stash on 6; 1: tip; 2: stash on 3; 3: merge of 4 and 6; 4; 5: stash on 7; 6; 7: root.
        let parents = [vec![6], vec![4], vec![3], vec![4, 6], vec![7], vec![7], vec![7], vec![]];
        let with = layout(&parents, &[0, 2, 5]);

        let commits = [1, 3, 4, 6, 7].map(|row| &with.rows[row]);
        for (row, commit) in alone.rows.iter().zip(commits) {
            assert_eq!((commit.lane, commit.color), (row.lane, row.color));
            let own: Vec<_> = commit.segments.iter().filter(|s| !s.stash).copied().collect();
            assert_eq!(own, row.segments);
        }
    }

    #[test]
    fn each_stash_has_its_own_lane() {
        // 0 and 1: stashes on 2, the root.
        let l = layout(&[vec![2], vec![2], vec![]], &[0, 1]);
        assert_eq!((l.rows[0].lane, l.rows[1].lane, l.rows[2].lane), (1, 2, 0));
        assert_eq!(stash_kinds(&l.rows[1]), vec![(Pass, 1, 1), (Bottom, 2, 2)]);
        assert_eq!(stash_kinds(&l.rows[2]), vec![(Top, 1, 0), (Top, 2, 0)]);
        assert_eq!(l.max_lanes, 3);
    }

    #[test]
    fn a_stash_avoids_the_lanes_opened_on_its_way_down() {
        // 0: stash on 3; 1 and 2: tips of two branches that come from 3, the root.
        let l = layout(&[vec![3], vec![3], vec![3], vec![]], &[0]);
        assert_eq!((l.rows[1].lane, l.rows[2].lane), (0, 1));
        assert_eq!(l.rows[0].lane, 2);
        assert_eq!(stash_kinds(&l.rows[2]), vec![(Pass, 2, 2)]);
    }

    #[test]
    fn a_stash_takes_the_color_of_its_commit() {
        // 0: tip of a branch; 1: stash on 2, the tip of another; 3: root.
        let l = layout(&[vec![3], vec![2], vec![3], vec![]], &[1]);
        assert_eq!(l.rows[1].color, l.rows[2].color);
        assert_ne!(l.rows[1].color, l.rows[0].color);
        let mut line = l.rows[1..=2].iter().flat_map(|r| &r.segments).filter(|s| s.stash);
        assert!(line.all(|s| s.color == l.rows[2].color));
    }
}
