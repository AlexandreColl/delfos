//! Times loading and laying out a repository, and searching it if given a query:
//! `cargo run --release --example load -- <path> [query]`.

use std::time::Instant;

fn main() {
    let mut args = std::env::args().skip(1);
    let path = args.next().unwrap_or_else(|| ".".into());
    let start = Instant::now();
    let history = delfos_core::load(&path).expect("failed to load repository");
    println!(
        "{} commits, {} lanes in {:.0?}",
        history.rows.len(),
        history.max_lanes,
        start.elapsed()
    );

    if let Some(query) = args.next() {
        // The slowest search is the one with the fewest matches, which has to look at every field of every row.
        let start = Instant::now();
        let search = history.search(&query, 0, true);
        println!("{} matches for {query:?} in {:.1?}", search.total, start.elapsed());
    }
}
