//! The single SQLite note store (ADR-0001): every Note — markdown source, YAML frontmatter,
//! app metadata — lives in one database file, and there is no per-note file on disk, ever.
//! Notes keep raw source verbatim plus derived columns (title, tags, timestamps) for indexing,
//! and an FTS5 virtual table mirrors each Note for the Palette and All Notes search, ranked
//! with recency favored. Notes have no deletion path in v1.

use std::path::{Path, PathBuf};

use rusqlite::{Connection, Result, params};

use crate::note;

/// A note's row id in the store.
pub type NoteId = i64;

/// One search hit as the Palette shows it: the Note's row id, its display title, and the
/// score that ranked it (higher first).
pub struct SearchHit {
    pub id: NoteId,
    pub title: String,
    pub score: f64,
}

/// One Note as the All Notes list shows it (GLOSSARY: "each row showing title, date, snippet
/// and tags"): its row id, display title, indexed tags, the clock it was last updated, and a
/// snippet of its prose past the title.
pub struct ListedNote {
    pub id: NoteId,
    pub title: String,
    pub tags: String,
    pub updated_at: f64,
    pub snippet: String,
}

/// One SQLite database file holding every Note. The connection is not `Sync`; the app owns it
/// on one thread (autosave flushes there too).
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

    /// Saves a new Note whose source is `source` (frontmatter + body, verbatim) and returns its
    /// id. The display title derives from the source; `tags` index from frontmatter; `now` is
    /// the clock (unix seconds) both timestamps take.
    pub fn save_note(&self, source: &str, now: f64) -> Result<NoteId> {
        let title = note::derive_title(source);
        let tags = note::frontmatter_tags(source).join(" ");
        self.conn.execute(
            "INSERT INTO notes (source, title, tags, created_at, updated_at) VALUES (?1, ?2, ?3, ?4, ?4)",
            params![source, title, tags, now],
        )?;
        let id = self.conn.last_insert_rowid();
        self.index(id, source, &title, &tags)?;
        Ok(id)
    }

    /// Overwrites a saved Note (autosave's update path, `Ctrl+S` included): raw source verbatim,
    /// derived columns and the FTS mirror recomputed, `updated_at` moved to `now`.
    pub fn update_note(&self, id: NoteId, source: &str, now: f64) -> Result<()> {
        let title = note::derive_title(source);
        let tags = note::frontmatter_tags(source).join(" ");
        let changed = self.conn.execute(
            "UPDATE notes SET source = ?2, title = ?3, tags = ?4, updated_at = ?5 WHERE id = ?1",
            params![id, source, title, tags, now],
        )?;
        if changed == 0 {
            return Err(rusqlite::Error::QueryReturnedNoRows);
        }
        self.conn.execute("DELETE FROM notes_fts WHERE note_id = ?1", [id])?;
        self.index(id, source, &title, &tags)?;
        Ok(())
    }

    /// A note's raw source, frontmatter and body exactly as saved.
    pub fn note_source(&self, id: NoteId) -> Result<String> {
        self.conn
            .query_row("SELECT source FROM notes WHERE id = ?1", [id], |row| row.get(0))
    }

    /// How many notes the store holds.
    pub fn note_count(&self) -> Result<u64> {
        self.conn
            .query_row("SELECT COUNT(*) FROM notes", [], |row| row.get::<_, i64>(0))
            .map(|n| n as u64)
    }

    /// Fuzzy search over every Note: title, body and tags through FTS5, every term a prefix,
    /// ranked by relevance with recency favored, at most `limit` hits. `now` (unix seconds) is
    /// the clock recency is measured against; an empty query matches nothing.
    pub fn search(&self, query: &str, limit: usize, now: f64) -> Result<Vec<SearchHit>> {
        Ok(self
            .ranked_notes(query, limit, now)?
            .into_iter()
            .map(|r| SearchHit { id: r.id, title: r.title, score: r.score })
            .collect())
    }

    /// The All Notes list's unfiltered rows (GLOSSARY: "recent first"): every Note, most
    /// recently updated first. An update moves its Note to the top, as an edited note is the
    /// most recent one again.
    pub fn list_notes(&self) -> Result<Vec<ListedNote>> {
        let mut stmt = self
            .conn
            .prepare("SELECT id, title, tags, updated_at, source FROM notes ORDER BY updated_at DESC")?;
        let rows = stmt.query_map([], listed_note)?;
        rows.collect()
    }

    /// The All Notes list's fuzzy filter (GLOSSARY: "fuzzy-filterable" — the Palette's big
    /// brother): the same FTS5 over title, body and tags, ranked the same way, at most `limit`
    /// rows. An empty query matches nothing — the unfiltered list is [`Store::list_notes`].
    pub fn filter_notes(&self, query: &str, limit: usize, now: f64) -> Result<Vec<ListedNote>> {
        Ok(self
            .ranked_notes(query, limit, now)?
            .into_iter()
            .map(|r| ListedNote {
                id: r.id,
                title: r.title,
                tags: r.tags,
                updated_at: r.updated_at,
                snippet: note::snippet(&r.source),
            })
            .collect())
    }

    /// The one database file this store lives in, as it was opened — the place its backups
    /// land beside (spec, Backup). `None` only for a store opened on no path at all.
    pub fn path(&self) -> Option<&str> {
        self.conn.path()
    }

    /// A complete backup of the store (spec, Backup): SQLite's own `VACUUM INTO` writes a
    /// fresh, compacted copy of every table — the notes and the FTS5 mirror both — as one new
    /// timestamped file in the `backups` directory beside the live database, and returns the
    /// snapshot's path. `now` (unix seconds) is the clock the snapshot's name carries, to
    /// the millisecond, so snapshots taken moments apart are their own files. The snapshot is
    /// itself a complete store — [`Store::open`] takes it back — and an existing file by the
    /// same name is an error, never an overwrite: a backup never destroys what it may have
    /// been made from.
    pub fn backup(&self, now: f64) -> std::io::Result<PathBuf> {
        let file = Path::new(
            self.path()
                .ok_or_else(|| std::io::Error::other("the store has no database file to back up beside"))?,
        );
        let dir = file.parent().unwrap_or_else(|| Path::new("")).join(BACKUPS_DIR);
        std::fs::create_dir_all(&dir)?;
        let stem = file.file_stem().and_then(std::ffi::OsStr::to_str).unwrap_or("notes");
        let snapshot = dir.join(format!("{stem}-backup-{}.db", (now * 1000.0) as i64));
        self.conn
            .execute("VACUUM INTO ?1", params![snapshot.to_string_lossy()])
            .map_err(std::io::Error::other)?;
        Ok(snapshot)
    }

    /// Whether the database passes SQLite's own `PRAGMA integrity_check` — the validity proof
    /// a backup snapshot carries when it opens back up as a store (ticket 14).
    pub fn integrity_ok(&self) -> Result<bool> {
        let report: String = self
            .conn
            .query_row("PRAGMA integrity_check", [], |row| row.get(0))?;
        Ok(report == "ok")
    }

    /// The FTS join every fuzzy search reads (the Palette's and the All Notes list's filter),
    /// with each hit's score: relevance (bm25's mirror) scaled by a factor that halves over a
    /// day and closes on 1 — recent and relevant first (spec: "ranked so recent and relevant
    /// notes surface first"), at most `limit` hits, highest score first.
    fn ranked_notes(&self, query: &str, limit: usize, now: f64) -> Result<Vec<RankedNote>> {
        let terms: Vec<String> = query
            .split_whitespace()
            .map(|term| format!("\"{}\"*", term.replace('"', " ")))
            .collect();
        if terms.is_empty() || limit == 0 {
            return Ok(Vec::new());
        }
        let mut stmt = self.conn.prepare(
            "SELECT f.note_id, n.title, n.tags, n.updated_at, n.source, bm25(notes_fts, 10.0, 5.0, 1.0) \
             FROM notes_fts f JOIN notes n ON n.id = f.note_id \
             WHERE notes_fts MATCH ?1",
        )?;
        let rows = stmt.query_map(params![terms.join(" ")], |row| {
            let updated_at: f64 = row.get(3)?;
            // FTS5's bm25 is negative, better matches more negative: relevance is its mirror.
            let relevance = -row.get::<_, f64>(5)?;
            // Recency favored: a hit's relevance is scaled by a factor that halves over a day
            // and closes on 1.
            let age_days = ((now - updated_at) / 86_400.0).max(0.0);
            let score = relevance * (1.0 + 1.0 / (1.0 + age_days));
            Ok(RankedNote {
                id: row.get(0)?,
                title: row.get(1)?,
                tags: row.get(2)?,
                updated_at,
                source: row.get(4)?,
                score,
            })
        })?;
        let mut hits: Vec<RankedNote> = rows.collect::<Result<_>>()?;
        hits.sort_by(|a, b| b.score.total_cmp(&a.score));
        hits.truncate(limit);
        Ok(hits)
    }

    /// Mirrors one Note into the FTS table. The `body` column carries the whole raw source, so
    /// any text a Note holds — other frontmatter keys included — is findable, not just the
    /// three indexed columns.
    fn index(&self, id: NoteId, source: &str, title: &str, tags: &str) -> Result<()> {
        self.conn.execute(
            "INSERT INTO notes_fts (note_id, title, tags, body) VALUES (?1, ?2, ?3, ?4)",
            params![id, title, tags, source],
        )?;
        Ok(())
    }
}

/// One row of the FTS join every fuzzy search reads, with the score that ranked it.
struct RankedNote {
    id: NoteId,
    title: String,
    tags: String,
    updated_at: f64,
    source: String,
    score: f64,
}

/// One row of the All Notes list's own query, as a [`ListedNote`].
fn listed_note(row: &rusqlite::Row<'_>) -> Result<ListedNote> {
    let source: String = row.get(4)?;
    Ok(ListedNote {
        id: row.get(0)?,
        title: row.get(1)?,
        tags: row.get(2)?,
        updated_at: row.get(3)?,
        snippet: note::snippet(&source),
    })
}

/// Where backups land (spec, Backup): the directory a snapshot is written into, beside the
/// live database file itself.
const BACKUPS_DIR: &str = "backups";

/// The v1 schema: raw source plus the derived columns that index it, and the FTS5 mirror every
/// search reads. Encryption-at-rest (phase 3) applies to the whole file, so nothing here
/// anticipates it.
const SCHEMA: &str = "
CREATE TABLE IF NOT EXISTS notes (
    id INTEGER PRIMARY KEY,
    source TEXT NOT NULL,
    title TEXT NOT NULL,
    tags TEXT NOT NULL,
    created_at REAL NOT NULL,
    updated_at REAL NOT NULL
);
CREATE VIRTUAL TABLE IF NOT EXISTS notes_fts USING fts5(title, tags, body, note_id UNINDEXED);
";
