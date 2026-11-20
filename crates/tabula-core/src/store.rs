//! The single SQLite note store (ADR-0001): every Note — markdown source, YAML frontmatter,
//! app metadata — lives in one database file, and there is no per-note file on disk, ever.
//! The file is sealed at rest (ADR-0004): one passphrase unlocks it, the decrypted database
//! lives only in an in-process connection, and every save re-seals the whole file atomically.
//! Notes keep raw source verbatim plus derived columns (title, tags, timestamps) for
//! indexing, and an FTS5 virtual table mirrors each Note for the Palette and All Notes
//! search, ranked with recency favored. Delete is the store's one destructive verb —
//! explicit, never automatic (ADR-0006) — and there is no other.

use std::path::{Path, PathBuf};

use rusqlite::{Connection, MAIN_DB, params};

use crate::note;
use crate::seal;

/// A note's row id in the store.
pub type NoteId = i64;

/// Everything using the store can fail with. The two refusals the launch's passphrase
/// prompt answers (ADR-0004) are their own kinds, never a generic error string.
#[derive(Debug)]
pub enum Error {
    Sqlite(rusqlite::Error),
    Io(std::io::Error),
    /// The passphrase does not open this store — the prompt's clean refusal.
    WrongPassphrase,
    /// The file at the path is not a store this app can open: neither a sealed store nor a
    /// database from before encryption to seal.
    NotAStore,
    /// The store has no file of its own — an in-memory store, with nothing to back up
    /// beside and nothing to seal.
    NoFile,
    /// A backup's snapshot file already exists: a backup never overwrites what it may have
    /// been made from.
    ExistingSnapshot,
}

impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Error::Sqlite(e) => write!(f, "{e}"),
            Error::Io(e) => write!(f, "{e}"),
            Error::WrongPassphrase => write!(f, "the passphrase does not open this store"),
            Error::NotAStore => write!(f, "the file is not a tabula store"),
            Error::NoFile => write!(f, "the store has no database file of its own"),
            Error::ExistingSnapshot => write!(f, "a snapshot by this name already exists"),
        }
    }
}

impl std::error::Error for Error {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Error::Sqlite(e) => Some(e),
            Error::Io(e) => Some(e),
            _ => None,
        }
    }
}

impl From<rusqlite::Error> for Error {
    fn from(e: rusqlite::Error) -> Error {
        Error::Sqlite(e)
    }
}

impl From<std::io::Error> for Error {
    fn from(e: std::io::Error) -> Error {
        Error::Io(e)
    }
}

/// A store result: [`Error`] is the failure.
pub type Result<T> = std::result::Result<T, Error>;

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

/// One SQLite database file holding every Note — sealed at rest (ADR-0004), decrypted only
/// in the in-process connection it owns. The connection is not `Sync`; the app owns it on
/// one thread (autosave flushes there too).
pub struct Store {
    conn: Connection,
    /// The one file the store is sealed in — `None` for an in-memory store nothing
    /// persists.
    path: Option<PathBuf>,
    /// The passphrase's stretch the file is sealed under (ADR-0004) — derived once per
    /// session, the salt and parameters it came with held for every save's re-seal.
    seal: Option<seal::Sealed>,
}

impl Store {
    /// Opens (creating if absent, sealed) the single note store at `path` under
    /// `passphrase`, with the v1 schema applied. A sealed store is unsealed by the
    /// passphrase — a wrong one refuses cleanly ([`Error::WrongPassphrase`]); a database
    /// from before encryption is adopted, sealed in place under the passphrase given
    /// (ADR-0004); anything else at the path is [`Error::NotAStore`]. The decrypted
    /// database lives only in memory: every save re-seals the whole file.
    pub fn open(path: impl AsRef<Path>, passphrase: &str) -> Result<Store> {
        let path = path.as_ref();
        let file = match std::fs::read(path) {
            Ok(bytes) if !bytes.is_empty() => Some(bytes),
            // Absent or empty: the sealed store is created here, under this passphrase.
            Ok(_) => None,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => None,
            Err(e) => return Err(e.into()),
        };
        let mut conn = Connection::open_in_memory()?;
        // What the passphrase is for: unsealing a store that already is one, or sealing one
        // that is being created (or adopted) — never both on the same file.
        let (sealed, fresh) = match file {
            Some(bytes) if seal::is_sealed(&bytes) => {
                let (sealed, db) = match seal::unseal(passphrase, &bytes) {
                    Ok(sealed) => sealed,
                    Err(seal::Refusal::WrongPassphrase) => return Err(Error::WrongPassphrase),
                    Err(seal::Refusal::NotASeal) => return Err(Error::NotAStore),
                };
                conn.deserialize_read_exact(MAIN_DB, &db[..], db.len(), false)?;
                (sealed, false)
            }
            // A store from before encryption (ADR-0004): adopted — the database reads as
            // it lies, and the passphrase chosen seals it in place before anything else.
            Some(bytes) if bytes.starts_with(seal::SQLITE_MAGIC) => {
                conn.deserialize_read_exact(MAIN_DB, &bytes[..], bytes.len(), false)?;
                (seal::seal_for(passphrase), true)
            }
            Some(_) => return Err(Error::NotAStore),
            None => (seal::seal_for(passphrase), true),
        };
        conn.execute_batch(SCHEMA)?;
        let store = Store { conn, path: Some(path.to_owned()), seal: Some(sealed) };
        if fresh {
            store.persist()?;
        }
        Ok(store)
    }

    /// An in-memory store with no file of its own: nothing it holds persists, and nothing
    /// it could hold is ever sealed. The session's placeholder before its store is
    /// unlocked; the unlock replaces it with the real one.
    pub fn ephemeral() -> Result<Store> {
        let conn = Connection::open_in_memory()?;
        conn.execute_batch(SCHEMA)?;
        Ok(Store { conn, path: None, seal: None })
    }

    /// Whether the store at `path` is sealed (ADR-0004) — the launch's one question before
    /// it prompts: a sealed store unlocks, anything else chooses a passphrase. An absent
    /// file chooses one too.
    pub fn sealed(path: impl AsRef<Path>) -> bool {
        match std::fs::read(path.as_ref()) {
            Ok(bytes) => seal::is_sealed(&bytes),
            Err(_) => false,
        }
    }

    /// Saves a new Note whose source is `source` (frontmatter + body, verbatim) and returns
    /// its id. The display title derives from the source; `tags` index from frontmatter;
    /// `now` is the clock (unix seconds) both timestamps take. The whole file is re-sealed
    /// at rest on the way out (ADR-0004).
    pub fn save_note(&self, source: &str, now: f64) -> Result<NoteId> {
        let title = note::derive_title(source);
        let tags = note::frontmatter_tags(source).join(" ");
        self.conn.execute(
            "INSERT INTO notes (source, title, tags, created_at, updated_at) VALUES (?1, ?2, ?3, ?4, ?4)",
            params![source, title, tags, now],
        )?;
        let id = self.conn.last_insert_rowid();
        self.index(id, source, &title, &tags)?;
        self.persist()?;
        Ok(id)
    }

    /// Overwrites a saved Note (autosave's update path, `Ctrl+S` included): raw source verbatim,
    /// derived columns and the FTS mirror recomputed, `updated_at` moved to `now` — and the
    /// whole file re-sealed at rest on the way out (ADR-0004).
    pub fn update_note(&self, id: NoteId, source: &str, now: f64) -> Result<()> {
        let title = note::derive_title(source);
        let tags = note::frontmatter_tags(source).join(" ");
        let changed = self.conn.execute(
            "UPDATE notes SET source = ?2, title = ?3, tags = ?4, updated_at = ?5 WHERE id = ?1",
            params![id, source, title, tags, now],
        )?;
        if changed == 0 {
            return Err(rusqlite::Error::QueryReturnedNoRows.into());
        }
        self.conn.execute("DELETE FROM notes_fts WHERE note_id = ?1", [id])?;
        self.index(id, source, &title, &tags)?;
        self.persist()?;
        Ok(())
    }

    /// Deletes the Note `id` — the store's one destructive verb (ADR-0006): the note's row
    /// and its FTS mirror leave together in one transaction, and the whole file re-seals at
    /// rest on the way out (ADR-0004). Returns whether anything was removed: a note the
    /// store does not hold is a clean no-op, the store exactly what it was.
    pub fn delete_note(&self, id: NoteId) -> Result<bool> {
        let tx = self.conn.unchecked_transaction()?;
        if tx.execute("DELETE FROM notes WHERE id = ?1", [id])? == 0 {
            // Nothing was removed: the transaction rolls back as it drops, and the file is
            // never re-sealed over it.
            return Ok(false);
        }
        tx.execute("DELETE FROM notes_fts WHERE note_id = ?1", [id])?;
        tx.commit()?;
        self.persist()?;
        Ok(true)
    }

    /// A note's raw source, frontmatter and body exactly as saved.
    pub fn note_source(&self, id: NoteId) -> Result<String> {
        Ok(self
            .conn
            .query_row("SELECT source FROM notes WHERE id = ?1", [id], |row| row.get(0))?)
    }

    /// How many notes the store holds.
    pub fn note_count(&self) -> Result<u64> {
        Ok(self
            .conn
            .query_row("SELECT COUNT(*) FROM notes", [], |row| row.get::<_, i64>(0))? as u64)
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
        Ok(rows.collect::<rusqlite::Result<Vec<_>>>()?)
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

    /// The one file this store lives in, as it was opened — the place its backups land
    /// beside (spec, Backup). `None` only for a store with no file at all.
    pub fn path(&self) -> Option<&Path> {
        self.path.as_deref()
    }

    /// A complete backup of the store (spec, Backup): the database's own serialized image,
    /// sealed exactly as the live file is (ADR-0004 — a snapshot is one copyable file,
    /// unreadable without the passphrase), written as one new timestamped file in the
    /// `backups` directory beside the live database, and the snapshot's path returned.
    /// `now` (unix seconds) is the clock the snapshot's name carries, to the millisecond,
    /// so snapshots taken moments apart are their own files. The snapshot is itself a
    /// complete store — [`Store::open`] takes it back — and an existing file by the same
    /// name is an error, never an overwrite: a backup never destroys what it may have been
    /// made from.
    pub fn backup(&self, now: f64) -> Result<PathBuf> {
        let file = self
            .path()
            .ok_or(Error::NoFile)?
            .to_owned();
        let sealed = self.seal.as_ref().ok_or(Error::NoFile)?;
        let dir = file.parent().unwrap_or_else(|| Path::new("")).join(BACKUPS_DIR);
        std::fs::create_dir_all(&dir)?;
        let stem = file.file_stem().and_then(std::ffi::OsStr::to_str).unwrap_or("notes");
        let snapshot = dir.join(format!("{stem}-backup-{}.db", (now * 1000.0) as i64));
        if snapshot.exists() {
            return Err(Error::ExistingSnapshot);
        }
        let data = self.conn.serialize(MAIN_DB)?;
        std::fs::write(&snapshot, seal::seal(sealed, &data))?;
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

    /// Seals the whole database and atomically replaces the file at rest (ADR-0004): the
    /// decrypted database lives only in this connection, so every save re-seals it — a
    /// fresh nonce every write — through a sibling temp file renamed over, so a store is
    /// never left half-written. An in-memory store has nothing to seal and writes nothing.
    fn persist(&self) -> Result<()> {
        let (Some(path), Some(sealed)) = (&self.path, &self.seal) else {
            return Ok(());
        };
        let data = self.conn.serialize(MAIN_DB)?;
        let bytes = seal::seal(sealed, &data);
        let tmp = path.with_file_name(format!(
            "{}.sealing",
            path.file_name().unwrap_or_default().to_string_lossy()
        ));
        std::fs::write(&tmp, &bytes)?;
        std::fs::rename(&tmp, path)?;
        Ok(())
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
        let mut hits: Vec<RankedNote> = rows.collect::<rusqlite::Result<_>>()?;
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
fn listed_note(row: &rusqlite::Row<'_>) -> rusqlite::Result<ListedNote> {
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
/// search reads. Encryption seals the whole file (ADR-0004), so nothing here anticipates it.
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
