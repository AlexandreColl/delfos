//! Core of Delfos: reads a git repository and computes the lane layout of its commit graph.
//!
//! The crate is UI-agnostic: [`History`] holds every row ready to be drawn, and the UI layer
//! only asks for windows of rows.

pub mod graph;
mod history;
pub mod model;
mod order;
mod repo;

pub use history::History;
pub use model::{CommitInfo, Head, RefKind, RefLabel, Row};
pub use repo::{Error, load};
