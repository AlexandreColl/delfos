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
#[must_use]
pub fn layout(parents: &[Vec<usize>]) -> Layout {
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

        for (lane, slot) in lanes.iter().enumerate() {
            if let Some(slot) = slot {
                segments.push(seg(SegmentKind::Pass, lane, lane, slot.color));
            }
        }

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

    Layout { rows, max_lanes }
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
        let l = layout(&[vec![1], vec![2], vec![]]);
        assert_eq!(l.max_lanes, 1);
        assert!(l.rows.iter().all(|r| r.lane == 0 && r.color == l.rows[0].color));
        assert_eq!(kinds(&l.rows[0]), vec![(Bottom, 0, 0)]);
        assert_eq!(kinds(&l.rows[1]), vec![(Top, 0, 0), (Bottom, 0, 0)]);
        assert_eq!(kinds(&l.rows[2]), vec![(Top, 0, 0)]);
    }

    #[test]
    fn fork_bends_into_parent_row() {
        // 0: tip of branch A, 1: tip of branch B, 2: common parent.
        let l = layout(&[vec![2], vec![2], vec![]]);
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
        let l = layout(&[vec![1, 2], vec![3], vec![3], vec![]]);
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
        let l = layout(&[vec![2], vec![3, 2], vec![3], vec![]]);
        assert_eq!(l.rows[1].lane, 1);
        assert!(l.rows[1].segments.contains(&Segment {
            kind: Bottom,
            from: 1,
            to: 0,
            color: l.rows[0].color
        }));
        assert_eq!(l.max_lanes, 2);
    }

    #[test]
    fn freed_lanes_are_reused() {
        // Two short branches one after the other must not widen the graph.
        // 0 -> 2, 1 -> 2 (branch, ends at 2), 2 -> 4, 3 -> 4 (branch), 4 root.
        let l = layout(&[vec![2], vec![2], vec![4], vec![4], vec![]]);
        assert_eq!(l.max_lanes, 2);
        assert_eq!(l.rows[3].lane, 1);
    }

    #[test]
    fn root_commits_free_their_lane() {
        // Two unrelated histories.
        let l = layout(&[vec![1], vec![], vec![3], vec![]]);
        assert_eq!(l.max_lanes, 1);
        assert_ne!(l.rows[0].color, l.rows[2].color);
    }
}
