//! Finds commits of the history by their message, author or SHA (ADR 0014).

use serde::Serialize;

use crate::history::History;
use crate::model::Row;

/// Fewest hexadecimal digits a query needs to match the start of a SHA, as `git` asks of an abbreviated id. With
/// fewer, `a` or `12` would match one commit in 16 or 256 for no reason.
pub const MIN_SHA_PREFIX: usize = 4;

/// The outcome of a search: how many commits match, and the one to jump to.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Search {
    pub total: usize,
    /// `None` when nothing matches.
    pub hit: Option<Hit>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Hit {
    /// Row of the commit in the graph.
    pub row: usize,
    /// How many matches come before it, from the top: `0` for the first one.
    pub index: usize,
}

/// What a query looks for, ready to compare against many rows.
struct Needle {
    /// The query in lowercase, without the spaces around it.
    text: String,
    /// The query is also an abbreviated SHA.
    sha: bool,
}

impl Needle {
    fn new(query: &str) -> Option<Self> {
        let text = query.trim().to_lowercase();
        if text.is_empty() {
            return None;
        }
        let sha = text.len() >= MIN_SHA_PREFIX && text.len() <= 40 && text.bytes().all(|b| b.is_ascii_hexdigit());
        Some(Needle { text, sha })
    }

    /// The message, the author's name or email contain the query, ignoring case, or the SHA starts with it.
    fn matches(&self, row: &Row) -> bool {
        (self.sha && row.id.starts_with(&self.text))
            || self.contains(&row.summary)
            || self.contains(&row.author)
            || self.contains(&row.email)
    }

    fn contains(&self, field: &str) -> bool {
        // Most commits are ASCII: comparing their bytes without case saves lowercasing a copy of every field. It
        // gives the same answer, since only ASCII letters change and the bytes of other characters are never ASCII.
        if self.text.is_ascii() && field.is_ascii() {
            let needle = self.text.as_bytes();
            field
                .as_bytes()
                .windows(needle.len())
                .any(|window| window.eq_ignore_ascii_case(needle))
        } else {
            field.to_lowercase().contains(&self.text)
        }
    }
}

impl History {
    /// Searches the history for `query`: the commits whose message summary, author name or email contain it, ignoring
    /// case, or whose SHA starts with it (from [`MIN_SHA_PREFIX`] hexadecimal digits). The hit is the first match from
    /// row `start` on, downwards, or upwards when `forward` is false; it wraps around past the last row (or the first).
    ///
    /// It goes through every row each time, so the UI needs nothing but the answer: two numbers, however many commits
    /// match (ADR 0006).
    #[must_use]
    pub fn search(&self, query: &str, start: usize, forward: bool) -> Search {
        let Some(needle) = Needle::new(query) else {
            return Search { total: 0, hit: None };
        };
        // The first and last matches, and the nearest ones on each side of `start`.
        let (mut first, mut last, mut after, mut before) = (None, None, None, None);
        let mut total = 0;
        for (row, r) in self.rows.iter().enumerate() {
            if !needle.matches(r) {
                continue;
            }
            let hit = Some(Hit { row, index: total });
            total += 1;
            first = first.or(hit);
            last = hit;
            if row >= start {
                after = after.or(hit);
            }
            if row <= start {
                before = hit;
            }
        }
        let hit = if forward { after.or(first) } else { before.or(last) };
        Search { total, hit }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::CommitInfo;

    /// A linear history, newest first, from `(id, summary, author, email)`.
    fn history(commits: &[(&str, &str, &str, &str)]) -> History {
        let n = commits.len();
        let infos = commits
            .iter()
            .enumerate()
            .map(|(i, &(id, summary, author, email))| CommitInfo {
                id: id.to_owned(),
                parents: commits.get(i + 1).map(|c| c.0.to_owned()).into_iter().collect(),
                author_name: author.to_owned(),
                author_email: email.to_owned(),
                author_time: 0,
                commit_time: i64::try_from(n - i).unwrap(),
                summary: summary.to_owned(),
                stash: None,
            })
            .collect();
        History::build(infos, Vec::new(), None)
    }

    fn sample() -> History {
        history(&[
            ("a1b2c3d4e5", "Fix the search box", "Ana", "ana@example.com"),
            ("b2c3d4e5f6", "Añade la búsqueda", "Bob", "bob@delfos.dev"),
            ("c3d4e5f6a1", "Merge branch 'feature/SEARCH'", "Ana", "ana@example.com"),
            ("d4e5f6a1b2", "Initial commit", "Ñandú Pérez", "nandu@example.com"),
        ])
    }

    fn at(row: usize, index: usize) -> Hit {
        Hit { row, index }
    }

    #[test]
    fn message_ignoring_case() {
        let h = sample();
        assert_eq!(
            h.search("search", 0, true),
            Search {
                total: 2,
                hit: Some(at(0, 0))
            }
        );
        assert_eq!(h.search("SEARCH", 1, true).hit, Some(at(2, 1)));
    }

    #[test]
    fn non_ascii_text_ignoring_case() {
        let h = sample();
        assert_eq!(h.search("BÚSQUEDA", 0, true).hit, Some(at(1, 0)));
        assert_eq!(h.search("ñandú", 0, true).hit, Some(at(3, 0)));
        // An ASCII query still finds a field that is not ASCII.
        assert_eq!(h.search("PÉREZ", 0, true).total, 1);
        assert_eq!(h.search("perez", 0, true).total, 0);
    }

    #[test]
    fn author_name_or_email() {
        let h = sample();
        assert_eq!(h.search("ana", 0, true).total, 2);
        assert_eq!(h.search("delfos.dev", 0, true).hit, Some(at(1, 0)));
    }

    #[test]
    fn start_of_the_sha_from_four_digits() {
        let h = sample();
        assert_eq!(h.search("B2C3", 0, true).hit, Some(at(1, 0)));
        // Only the start: `b2c3` also appears inside the first SHA.
        assert_eq!(h.search("b2c3", 0, true).total, 1);
        assert_eq!(h.search("b2c", 0, true).total, 0);
        assert_eq!(h.search("d4e5f6a1b2", 0, true).hit, Some(at(3, 0)));
    }

    #[test]
    fn spaces_around_are_ignored_and_empty_finds_nothing() {
        let h = sample();
        assert_eq!(h.search("  initial commit ", 0, true).hit, Some(at(3, 0)));
        assert_eq!(h.search("   ", 0, true), Search { total: 0, hit: None });
        assert_eq!(h.search("nothing like this", 0, true), Search { total: 0, hit: None });
    }

    #[test]
    fn forward_from_a_row_and_around_the_end() {
        let h = sample();
        // Matches on rows 0 and 2.
        assert_eq!(h.search("search", 0, true).hit, Some(at(0, 0)));
        assert_eq!(h.search("search", 1, true).hit, Some(at(2, 1)));
        assert_eq!(h.search("search", 2, true).hit, Some(at(2, 1)));
        assert_eq!(h.search("search", 3, true).hit, Some(at(0, 0)));
        // Past the last row.
        assert_eq!(h.search("search", 99, true).hit, Some(at(0, 0)));
    }

    #[test]
    fn backward_from_a_row_and_around_the_start() {
        let h = sample();
        assert_eq!(h.search("search", 3, false).hit, Some(at(2, 1)));
        assert_eq!(h.search("search", 2, false).hit, Some(at(2, 1)));
        assert_eq!(h.search("search", 1, false).hit, Some(at(0, 0)));
        assert_eq!(h.search("search", 0, false).hit, Some(at(0, 0)));
        assert_eq!(h.search("delfos", 0, false).hit, Some(at(1, 0)));
    }

    #[test]
    fn empty_history() {
        assert_eq!(history(&[]).search("a", 0, true), Search { total: 0, hit: None });
    }
}
