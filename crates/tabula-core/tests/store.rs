//! The store harness: every tabula-core store test opens a real SQLite database in a fresh
//! temp directory — the same shape the app's XDG data home gives it, never a mock (spec,
//! "Testing Decisions").

use tabula_core::{NoteId, Store};
use tempfile::TempDir;

/// The passphrase every test store here is sealed with (ADR-0004).
const PASSPHRASE: &str = "wax and lanterns";

/// A store backed by `notes.db` in a private temp directory that outlives the store.
fn harness() -> (TempDir, Store) {
    let dir = TempDir::new().expect("a fresh temp directory");
    let store = Store::open(dir.path().join("notes.db"), PASSPHRASE).expect("the store opens");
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

/// The All Notes list's unfiltered rows: every note, most recently updated first — an update
/// moves its note back to the top (ticket 07).
#[test]
fn list_notes_orders_most_recently_updated_first() {
    let (_dir, store) = harness();
    store.save_note("# oldest\n", NOW - 2.0 * 86_400.0).expect("the note saves");
    let moved = store.save_note("# middle\n", NOW - 86_400.0).expect("the note saves");
    store.save_note("# newest\n", NOW).expect("the note saves");
    store.update_note(moved, "# middle rewritten\n", NOW).expect("the update writes");

    let titles: Vec<String> = store
        .list_notes()
        .expect("the list reads")
        .into_iter()
        .map(|note| note.title)
        .collect();
    assert_eq!(
        titles,
        ["middle rewritten", "newest", "oldest"],
        "an update makes its note the most recent one again"
    );
}

/// One All Notes row carries everything the row shows: title, tags, the clock it was last
/// updated, and a snippet of its prose past the title (ticket 07).
#[test]
fn one_listed_note_carries_title_tags_clock_and_snippet() {
    let (_dir, store) = harness();
    store
        .save_note(
            "---\ntitle: wax\ntags: [capture, quick]\n---\n\nwipe, write, wipe\n",
            NOW - 90.0,
        )
        .expect("the note saves");

    let listed = store.list_notes().expect("the list reads");
    assert_eq!(listed.len(), 1);
    assert_eq!(listed[0].title, "wax");
    assert_eq!(listed[0].tags, "capture quick");
    assert_eq!(listed[0].updated_at, NOW - 90.0);
    assert_eq!(listed[0].snippet, "wipe, write, wipe");
    assert!(
        store.note_source(listed[0].id).is_ok(),
        "the row's id opens its note"
    );
}

/// The All Notes filter narrows by title, body and tag through the same FTS the Palette
/// searches, and an empty filter matches nothing — the unfiltered list is `list_notes`
/// (ticket 07).
#[test]
fn the_all_notes_filter_narrows_by_title_body_and_tag() {
    let (_dir, store) = harness();
    store
        .save_note("---\ntitle: wax tablets\ntags: [capture]\n---\n\nwipe, write, wipe\n", NOW)
        .expect("the note saves");
    store.save_note("# harbor lights\n\nships after dark\n", NOW - 60.0).expect("the note saves");

    let matches = |query: &str| -> Vec<String> {
        store
            .filter_notes(query, 10, NOW)
            .expect("the filter runs")
            .into_iter()
            .map(|note| note.title)
            .collect()
    };
    assert_eq!(matches("wax"), ["wax tablets"], "by title");
    assert_eq!(matches("wipe"), ["wax tablets"], "by body");
    assert_eq!(matches("capture"), ["wax tablets"], "by tag");
    assert!(
        store.filter_notes("", 10, NOW).expect("the filter runs").is_empty(),
        "an empty filter matches nothing — the unfiltered list is list_notes"
    );
    let filtered = store.filter_notes("wipe", 10, NOW).expect("the filter runs");
    assert_eq!(filtered[0].snippet, "wipe, write, wipe", "a filtered row carries its snippet too");
    assert_eq!(filtered[0].updated_at, NOW, "and the clock it was last updated");
}

/// The All Notes filter respects its limit, like the Palette's search does.
#[test]
fn the_all_notes_filter_respects_the_limit() {
    let (_dir, store) = harness();
    for i in 0..5 {
        store.save_note(&format!("thought number {i}\n"), NOW + i as f64).expect("the note saves");
    }
    assert_eq!(store.filter_notes("thought", 3, NOW).expect("the filter runs").len(), 3);
}

/// Delete (ADR-0006, ticket 08): the note's row and its FTS mirror leave together — search
/// and the list no longer find it, the other notes keep their rows, and both stay findable.
#[test]
fn a_deleted_note_is_gone_from_search_and_the_list_while_the_others_survive() {
    let (_dir, store) = harness();
    let wax = store
        .save_note("---\ntitle: wax tablets\ntags: [capture]\n---\n\nwipe, write, wipe\n", NOW)
        .expect("the note saves");
    store.save_note("# harbor lights\n\nships after dark\n", NOW + 1.0).expect("the note saves");

    assert!(store.delete_note(wax).expect("the delete writes"), "a note the store holds is removed");
    assert_eq!(store.note_count().expect("the count reads"), 1, "the row is gone");
    assert!(
        store.search("wipe", 10, NOW).expect("search runs").is_empty(),
        "the FTS mirror went with the row"
    );
    let titles: Vec<String> = store
        .list_notes()
        .expect("the list reads")
        .into_iter()
        .map(|note| note.title)
        .collect();
    assert_eq!(titles, ["harbor lights"], "the other note survives the list");
    assert_eq!(
        store.search("harbor", 10, NOW).expect("search runs").len(),
        1,
        "and stays searchable"
    );
}

/// Deleting a note the store does not hold (ticket 08) is a clean no-op: nothing is
/// removed, and the store's own file is byte for byte what it was.
#[test]
fn deleting_a_note_the_store_does_not_hold_is_a_clean_no_op() {
    let (dir, store) = harness();
    store.save_note("a thought\n", NOW).expect("the note saves");
    let before = std::fs::read(dir.path().join("notes.db")).expect("the store's file reads");

    assert!(
        !store.delete_note(99).expect("the delete runs"),
        "nothing was removed"
    );
    assert_eq!(store.note_count().expect("the count reads"), 1);
    assert_eq!(
        std::fs::read(dir.path().join("notes.db")).expect("the store's file reads"),
        before,
        "the store's file is byte for byte what it was"
    );
}

/// The Backup command's storage half (ticket 14): a snapshot taken at a fixed clock lands
/// in the backups directory beside the live database, its own name carrying that clock to
/// the millisecond and the live file's stem, and nothing else appears there.
#[test]
fn a_backup_lands_timestamped_beside_the_live_database() {
    let (dir, store) = harness();
    store.save_note("a thought\n", NOW).expect("the note saves");
    let snapshot = store.backup(NOW + 60.0).expect("the backup writes");

    let backups = dir.path().join("backups");
    assert_eq!(
        snapshot.parent(),
        Some(backups.as_path()),
        "the backups directory sits beside the live database"
    );
    assert!(snapshot.is_file(), "the snapshot exists");
    let name = snapshot.file_name().unwrap().to_string_lossy().into_owned();
    assert!(
        name.starts_with("notes-backup-"),
        "the snapshot's name carries the live file's stem: {name}"
    );
    assert!(
        name.ends_with(&format!("{}.db", ((NOW + 60.0) * 1000.0) as i64)),
        "and the clock the backup was taken at, to the millisecond: {name}"
    );
    let entries: Vec<_> = std::fs::read_dir(&backups)
        .expect("the backups directory is readable")
        .collect();
    assert_eq!(entries.len(), 1, "the one backup is the one file in it");
}

/// The Backup round-trip (ticket 14): the snapshot opens as a store in its own right, passes
/// SQLite's own integrity check, and holds exactly what the live one does — notes verbatim,
/// and the FTS mirror every search reads.
#[test]
fn a_backup_opens_as_a_valid_store_with_identical_content() {
    let (_dir, store) = harness();
    let wax = store
        .save_note("---\ntitle: wax\ntags: [capture]\n---\n\nwipe, write, wipe\n", NOW)
        .expect("the note saves");
    let harbor = store
        .save_note("# harbor lights\n\nships after dark\n", NOW + 1.0)
        .expect("the note saves");
    let snapshot = store.backup(NOW + 60.0).expect("the backup writes");

    let copy = Store::open(&snapshot, PASSPHRASE).expect("the snapshot opens as a store");
    assert!(copy.integrity_ok().expect("the integrity check runs"), "the snapshot is integrity-checked");
    assert_eq!(copy.note_count().expect("the count reads"), 2);
    assert_eq!(
        copy.note_source(wax).expect("the source reads"),
        "---\ntitle: wax\ntags: [capture]\n---\n\nwipe, write, wipe\n",
        "frontmatter and body come back byte for byte"
    );
    assert_eq!(
        copy.note_source(harbor).expect("the source reads"),
        "# harbor lights\n\nships after dark\n"
    );
    let hits = copy.search("wipe", 10, NOW + 60.0).expect("the search runs");
    assert_eq!(hits.len(), 1, "the FTS mirror came along");
    assert_eq!(hits[0].id, wax, "and finds the note it mirrors");
}

/// Two backups never overwrite one another (ticket 14): the second clock's snapshot is its own
/// file, and the first stays exactly what it was.
#[test]
fn two_backups_are_two_files_and_neither_overwrites_the_other() {
    let (dir, store) = harness();
    store.save_note("a thought\n", NOW).expect("the note saves");
    let first = store.backup(NOW).expect("the first backup writes");
    let before = std::fs::read(&first).expect("the first snapshot reads");
    let second = store.backup(NOW + 1.0).expect("the second backup writes");
    assert_ne!(first, second, "each backup is its own timestamped file");
    assert_eq!(
        std::fs::read(&first).expect("the first snapshot reads"),
        before,
        "the second backup never touched the first"
    );
    let entries: Vec<_> = std::fs::read_dir(dir.path().join("backups"))
        .expect("the backups directory is readable")
        .collect();
    assert_eq!(entries.len(), 2, "both snapshots are kept");
}

/// A backup never touches the live store's own file: the bytes before are the bytes after.
#[test]
fn a_backup_leaves_the_live_database_byte_for_byte_what_it_was() {
    let (dir, store) = harness();
    store.save_note("a thought\n", NOW).expect("the note saves");
    let before = std::fs::read(dir.path().join("notes.db")).expect("the live database reads");
    store.backup(NOW + 60.0).expect("the backup writes");
    assert_eq!(
        std::fs::read(dir.path().join("notes.db")).expect("the live database reads"),
        before,
        "the live database is unchanged by its own backup"
    );
}

/// A store with nothing in it backs up too: the empty snapshot opens as a valid store holding
/// nothing (spec, Backup: full backup is one verb, whatever the store holds).
#[test]
fn an_empty_store_backs_up_to_an_empty_valid_snapshot() {
    let (_dir, store) = harness();
    let snapshot = store.backup(NOW).expect("the backup writes");
    let copy = Store::open(&snapshot, PASSPHRASE).expect("the snapshot opens as a store");
    assert!(copy.integrity_ok().expect("the integrity check runs"));
    assert_eq!(copy.note_count().expect("the count reads"), 0);
}
