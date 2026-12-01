//! Times loading and laying out a repository: `cargo run --release --example load -- <path>`.

use std::time::Instant;

fn main() {
    let path = std::env::args().nth(1).unwrap_or_else(|| ".".into());
    let start = Instant::now();
    let history = delfos_core::load(&path).expect("failed to load repository");
    println!(
        "{} commits, {} lanes in {:.0?}",
        history.rows.len(),
        history.max_lanes,
        start.elapsed()
    );
}
