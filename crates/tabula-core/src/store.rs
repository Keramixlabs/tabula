//! The single SQLite note store (ADR-0001): every Note — markdown source, frontmatter,
//! app metadata — lives in one database file, and there is no per-note file on disk, ever.
//!
//! For now the store is a skeleton: open one database file, save a note's raw source,
//! read it back. Title derivation, FTS5 search, tags and timestamps are the capture-loop
//! ticket's to grow out of this. Notes have no deletion path in v1.

use std::path::Path;

use rusqlite::{Connection, Result};

/// A note's row id in the store.
pub type NoteId = i64;

/// One SQLite database file holding every Note. The connection is not `Sync`; the app
/// owns it on one thread (autosave flushes there too).
pub struct Store {
    conn: Connection,
}

impl Store {
    /// Opens (creating if absent) the single note store at `path`, with the v1 schema applied.
    pub fn open(path: impl AsRef<Path>) -> Result<Store> {
        let conn = Connection::open(path)?;
        conn.execute_batch(SCHEMA)?;
        Ok(Store { conn })
    }

    /// Saves a new note whose source is `source` (frontmatter + body, verbatim) and returns its id.
    /// Nothing overwrites: updates land with autosave and `Ctrl+S` (ticket 02).
    pub fn save_note(&self, source: &str) -> Result<NoteId> {
        self.conn
            .prepare("INSERT INTO notes (source) VALUES (?1)")?
            .execute([source])?;
        Ok(self.conn.last_insert_rowid())
    }

    /// A note's raw source, frontmatter and body exactly as saved.
    pub fn note_source(&self, id: NoteId) -> Result<String> {
        self.conn
            .query_row("SELECT source FROM notes WHERE id = ?1", [id], |row| {
                row.get(0)
            })
    }

    /// How many notes the store holds.
    pub fn note_count(&self) -> Result<u64> {
        self.conn
            .query_row("SELECT COUNT(*) FROM notes", [], |row| row.get::<_, i64>(0))
            .map(|n| n as u64)
    }
}

/// The v1 schema: raw source plus row id. Derived columns (title, tags, timestamps) and the
/// FTS5 mirror join as the features that index them land (ticket 02).
const SCHEMA: &str = "
CREATE TABLE IF NOT EXISTS notes (
    id INTEGER PRIMARY KEY,
    source TEXT NOT NULL
);
";
