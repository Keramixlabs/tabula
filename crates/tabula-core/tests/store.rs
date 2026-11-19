//! The store harness: every tabula-core store test opens a real SQLite database in a fresh
//! temp directory — the same shape the app's XDG data home gives it, never a mock (spec,
//! "Testing Decisions").

use tabula_core::{NoteId, Store};
use tempfile::TempDir;

/// A store backed by `notes.db` in a private temp directory that outlives the store.
fn harness() -> (TempDir, Store) {
    let dir = TempDir::new().expect("a fresh temp directory");
    let store = Store::open(dir.path().join("notes.db")).expect("the store opens");
    (dir, store)
}

/// A fixed clock (unix seconds) so recency ranking is deterministic.
const NOW: f64 = 1_700_000_000.0;

#[test]
fn opening_creates_one_database_file_and_nothing_else() {
    let (dir, _store) = harness();
    let entries: Vec<_> = std::fs::read_dir(dir.path())
        .expect("the temp directory is readable")
        .collect();
    assert_eq!(entries.len(), 1, "the store is exactly one file");
    assert!(dir.path().join("notes.db").is_file(), "the SQLite database itself");
}

#[test]
fn a_saved_note_round_trips_its_source_verbatim() {
    let (_dir, store) = harness();
    let id: NoteId = store
        .save_note("---\ntitle: wax\ntags: [capture, quick]\n---\n\n# first thought\n", NOW)
        .expect("the note saves");
    assert_eq!(store.note_count().expect("the count reads"), 1);
    assert_eq!(
        store.note_source(id).expect("the source reads"),
        "---\ntitle: wax\ntags: [capture, quick]\n---\n\n# first thought\n",
        "frontmatter and body come back byte for byte"
    );
}

#[test]
fn an_updated_note_keeps_one_row_and_round_trips_its_new_source() {
    let (_dir, store) = harness();
    let id = store.save_note("first thought\n", NOW).expect("the note saves");
    store
        .update_note(id, "---\ntitle: wax\ntags: [capture]\n---\n\nrewritten\n", NOW + 60.0)
        .expect("the update writes");
    assert_eq!(store.note_count().expect("the count reads"), 1, "an update never adds a row");
    assert_eq!(
        store.note_source(id).expect("the source reads"),
        "---\ntitle: wax\ntags: [capture]\n---\n\nrewritten\n"
    );
}

#[test]
fn search_finds_a_note_by_title_body_and_tag() {
    let (_dir, store) = harness();
    store
        .save_note("---\ntitle: wax tablets\ntags: [capture]\n---\n\nwipe, write, wipe\n", NOW)
        .expect("the note saves");
    store.save_note("# harbor lights\n\nships after dark\n", NOW).expect("the note saves");

    let find = |query: &str| -> Vec<String> {
        store
            .search(query, 10, NOW)
            .expect("search runs")
            .into_iter()
            .map(|hit| hit.title)
            .collect()
    };
    assert_eq!(find("tablets"), ["wax tablets"], "by frontmatter title");
    assert_eq!(find("wipe"), ["wax tablets"], "by body");
    assert_eq!(find("capture"), ["wax tablets"], "by tag");
    assert_eq!(find("harbor"), ["harbor lights"], "by derived title");
    assert!(find("harbor").iter().all(|t| t != "wax tablets"), "the other note stays out");
}

#[test]
fn search_matches_prefixes_and_multiple_terms_across_columns() {
    let (_dir, store) = harness();
    store
        .save_note("---\ntitle: wax tablets\ntags: [capture]\n---\n\nwipe, write, wipe\n", NOW)
        .expect("the note saves");
    store.save_note("# harbor lights\n\nships after dark\n", NOW).expect("the note saves");

    let find = |query: &str| -> Vec<String> {
        store
            .search(query, 10, NOW)
            .expect("search runs")
            .into_iter()
            .map(|hit| hit.title)
            .collect()
    };
    assert_eq!(find("wax tab"), ["wax tablets"], "prefix terms across title words");
    assert_eq!(
        find("wipe capture"),
        ["wax tablets"],
        "terms may span body and tags"
    );
    assert!(find("wax harbor").is_empty(), "a note must match every term");
}

#[test]
fn an_empty_query_matches_nothing() {
    let (_dir, store) = harness();
    store.save_note("a thought\n", NOW).expect("the note saves");
    assert!(
        store.search("", 10, NOW).expect("search runs").is_empty(),
        "the Palette opens on an empty query with nothing listed"
    );
}

#[test]
fn a_title_match_outranks_a_body_match_however_new_the_body_is() {
    let (_dir, store) = harness();
    // The title match is a day old; the body match is being written right now.
    store.save_note("---\ntitle: needle\n---\n\nunrelated prose\n", NOW - 86_400.0).expect("the note saves");
    store
        .save_note("# prose\n\nmany words many words many words needle many words\n", NOW)
        .expect("the note saves");
    let hits = store.search("needle", 10, NOW).expect("search runs");
    assert_eq!(hits[0].title, "needle", "relevance outranks recency");
}

#[test]
fn equally_relevant_hits_rank_the_newest_note_first() {
    let (_dir, store) = harness();
    let same_source = "the same thought twice\n";
    store.save_note(same_source, NOW - 30.0 * 86_400.0).expect("the older note saves");
    let newer = store.save_note(same_source, NOW).expect("the newer note saves");
    let hits = store.search("thought", 10, NOW).expect("search runs");
    assert_eq!(hits[0].id, newer, "recency favors the newer note");
    assert_eq!(hits.len(), 2);
}

#[test]
fn search_respects_the_limit() {
    let (_dir, store) = harness();
    for i in 0..5 {
        store.save_note(&format!("thought number {i}\n"), NOW + i as f64).expect("the note saves");
    }
    assert_eq!(store.search("thought", 3, NOW).expect("search runs").len(), 3);
}

#[test]
fn an_updated_note_is_searched_by_its_new_text_not_its_old() {
    let (_dir, store) = harness();
    let id = store.save_note("first thought\n", NOW).expect("the note saves");
    store.update_note(id, "rewritten thought\n", NOW + 1.0).expect("the update writes");
    assert!(
        store.search("first", 10, NOW).expect("search runs").is_empty(),
        "the old text no longer matches"
    );
    assert_eq!(store.search("rewritten", 10, NOW).expect("search runs")[0].id, id);
}
