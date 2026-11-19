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
        .save_note("---\ntitle: wax\ntags: [capture]\n---\n\nfirst thought\n")
        .expect("the note saves");
    assert_eq!(store.note_count().expect("the count reads"), 1);
    assert_eq!(
        store.note_source(id).expect("the source reads"),
        "---\ntitle: wax\ntags: [capture]\n---\n\nfirst thought\n",
        "frontmatter and body come back byte for byte"
    );
}
