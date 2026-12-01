//! Display order of commits: children always before their parents, newest first otherwise.
//! Equivalent to `git log --date-order`.

use std::collections::BinaryHeap;

/// Returns the commit indices in display order.
///
/// `parents[i]` lists the indices of the parents of commit `i`; `commit_time[i]` is its
/// committer time. Ties on time keep the original order (lower index first).
pub(crate) fn date_order(parents: &[Vec<usize>], commit_time: &[i64]) -> Vec<usize> {
    let n = parents.len();
    let mut pending_children = vec![0u32; n];
    for ps in parents {
        for &p in ps {
            pending_children[p] += 1;
        }
    }

    // Max-heap on (time, reversed index): newest first, then lowest index.
    let mut ready: BinaryHeap<(i64, std::cmp::Reverse<usize>)> = (0..n)
        .filter(|&i| pending_children[i] == 0)
        .map(|i| (commit_time[i], std::cmp::Reverse(i)))
        .collect();

    let mut out = Vec::with_capacity(n);
    while let Some((_, std::cmp::Reverse(i))) = ready.pop() {
        out.push(i);
        for &p in &parents[i] {
            pending_children[p] -= 1;
            if pending_children[p] == 0 {
                ready.push((commit_time[p], std::cmp::Reverse(p)));
            }
        }
    }
    debug_assert_eq!(out.len(), n, "commit graph contains a cycle");
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn position(order: &[usize], i: usize) -> usize {
        order.iter().position(|&x| x == i).unwrap()
    }

    #[test]
    fn children_precede_parents_even_with_clock_skew() {
        // 0 <- 1 <- 2, but the child 2 has an older timestamp than its parent 1.
        let parents = vec![vec![], vec![0], vec![1]];
        let time = vec![10, 30, 20];
        assert_eq!(date_order(&parents, &time), vec![2, 1, 0]);
    }

    #[test]
    fn newest_branch_first() {
        // Root 0, two branches: 1 (time 5) and 2 (time 9).
        let parents = vec![vec![], vec![0], vec![0]];
        let time = vec![1, 5, 9];
        let order = date_order(&parents, &time);
        assert_eq!(order, vec![2, 1, 0]);
    }

    #[test]
    fn merge_comes_before_both_parents() {
        // 3 merges 1 and 2, both children of 0.
        let parents = vec![vec![], vec![0], vec![0], vec![1, 2]];
        let time = vec![1, 2, 3, 4];
        let order = date_order(&parents, &time);
        assert_eq!(order[0], 3);
        assert!(position(&order, 1) < position(&order, 0));
        assert!(position(&order, 2) < position(&order, 0));
    }
}
