//! Commit details read from real repositories.

mod common;

use common::{commit, git, repo};
use delfos_core::{Error, Signature, commit_detail, load};

#[test]
fn message_author_and_committer() {
    let r = repo();
    git(
        &r.path,
        &[
            "commit",
            "-q",
            "--allow-empty",
            "--author=Ana Pérez <ana@example.com>",
            "--date=2026-03-01T10:00:00+0200",
            "-m",
            "Add the detail panel",
            "-m",
            "It shows the whole message.\n\nAnd the parents.",
        ],
    );
    let id = git(&r.path, &["rev-parse", "HEAD"]);
    let history = load(&r.path).unwrap();

    let d = commit_detail(&r.path, &id, &history).unwrap();
    assert_eq!(d.id, id);
    assert_eq!(d.short_id, &id[..7]);
    assert_eq!(d.summary, "Add the detail panel");
    assert_eq!(
        d.body.as_deref(),
        Some("It shows the whole message.\n\nAnd the parents.")
    );
    assert_eq!(
        d.message,
        "Add the detail panel\n\nIt shows the whole message.\n\nAnd the parents."
    );
    assert_eq!(
        d.author,
        Signature {
            name: "Ana Pérez".into(),
            email: "ana@example.com".into(),
            time: 1_772_352_000,
            offset: 7200,
        }
    );
    // The committer is the test identity, with the test clock.
    assert_eq!(d.committer.name, "Test");
    assert_eq!(d.committer.email, "test@example.com");
    assert_eq!(d.committer.offset, 0);
}

#[test]
fn a_title_without_body() {
    let r = repo();
    let id = commit(&r.path, "Only a title");
    let d = commit_detail(&r.path, &id, &load(&r.path).unwrap()).unwrap();
    assert_eq!(d.summary, "Only a title");
    assert_eq!(d.body, None);
    assert_eq!(d.message, "Only a title");
}

#[test]
fn parents_of_a_merge_with_their_place_in_the_graph() {
    let r = repo();
    let base = git(&r.path, &["rev-parse", "HEAD"]);
    git(&r.path, &["switch", "-q", "-c", "feature"]);
    let feature = commit(&r.path, "feature work");
    git(&r.path, &["switch", "-q", "main"]);
    let main = commit(&r.path, "main work");
    git(&r.path, &["merge", "-q", "--no-ff", "-m", "Merge feature", "feature"]);
    let merge = git(&r.path, &["rev-parse", "HEAD"]);

    let history = load(&r.path).unwrap();
    let d = commit_detail(&r.path, &merge, &history).unwrap();
    let parents: Vec<(&str, &str)> = d.parents.iter().map(|p| (p.id.as_str(), p.summary.as_str())).collect();
    assert_eq!(
        parents,
        [(main.as_str(), "main work"), (feature.as_str(), "feature work")]
    );
    for p in &d.parents {
        assert_eq!(p.short_id, &p.id[..7]);
        assert_eq!(p.place, history.place_of(&p.id));
        assert!(p.place.is_some());
    }

    // The first commit has no parents.
    assert_eq!(commit_detail(&r.path, &base, &history).unwrap().parents, []);
}

#[test]
fn unknown_or_invalid_ids_are_errors() {
    let r = repo();
    let history = load(&r.path).unwrap();
    assert!(matches!(
        commit_detail(&r.path, "not-an-id", &history),
        Err(Error::Commit { .. })
    ));
    assert!(matches!(
        commit_detail(&r.path, &"1".repeat(40), &history),
        Err(Error::Commit { .. })
    ));
}
