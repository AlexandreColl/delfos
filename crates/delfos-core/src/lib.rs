//! Core of Delfos: reads a git repository and computes the lane layout of its commit graph.
//!
//! The crate is UI-agnostic: [`History`] holds every row ready to be drawn and the branch sidebar,
//! and the UI layer only asks for windows of rows. The only write is [`switch_branch`]; [`watch`] tells when the
//! repository changes.

pub mod branches;
mod changes;
mod detail;
mod file_diff;
pub mod graph;
mod history;
pub mod model;
mod order;
mod paths;
mod repo;
mod search;
mod stash;
mod switch;
mod watch;

pub use branches::{Branches, Place};
pub use changes::{ChangeKind, ChangedFile, Changes, MAX_FILES};
pub use detail::{CommitDetail, Parent, Signature, commit_detail};
pub use file_diff::{DiffContent, FileDiff, Hunk, Line, LineKind, MAX_DIFF_LINES, MAX_FILE_BYTES, file_diff};
pub use history::History;
pub use model::{CommitInfo, Head, RefKind, RefLabel, Row};
pub use repo::{Error, load};
pub use search::{Hit, MIN_SHA_PREFIX, Search};
pub use switch::{SwitchError, SwitchTarget, Switched, switch_branch};
pub use watch::{RefsState, RepoWatcher, refs_state, watch};
