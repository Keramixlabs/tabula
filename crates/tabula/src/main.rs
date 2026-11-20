//! tabula — a chromeless, Wayland-native note taker on Rune.
//!
//! `cargo run -p tabula` opens the window. Every launch opens **Focus mode** (GLOSSARY): no
//! sidebars, no menus, one fresh note surface and one status line — nothing else. The capture
//! loop: typing by keys or IME edits the note with undo and redo, autosave persists it into the
//! single SQLite store once typing stills (`Ctrl+S` forces a write; the session's end flushes
//! whatever is left), and the **Palette** (`Ctrl+P`) fuzzy-searches every note's title, body and
//! tags and opens the chosen one. The **All Notes** table (`Ctrl+O`) — the Palette's big
//! brother — is the browsable corpus as a ruled table (ticket 09), full-window and most
//! recently edited first: a head strip, the query under it at the table's text column, a mono
//! column header, ruled rows each carrying a two-digit rank in the outer margin, the title,
//! the note's `#tag` and the edited date — absolute in a wide window, relative under
//! [`typography::TABLE_FOLD`], where the tag folds inline — and a foot counting the notes with
//! recency's rule at its right. The filter holds the typing focus; `↓` moves the selection
//! into the first row, `↑↓` then move it, `↵` opens the selected note in Focus mode, typing
//! re-filters from any row, and Esc returns to the note exactly as it was.
//!
//! The **Outline pane** (`Ctrl+Shift+O`) — the one collapsible side surface — lists the open
//! note's heading tree, each heading indented by its level; the heading containing the cursor
//! is highlighted, and clicking one puts the cursor in that heading's block. Esc closes it
//! along with the rest it closes, and the note gives the pane its side strip while it is open.
//!
//! The note surface is **inline render** (GLOSSARY, ADR-0002): the source splits into
//! top-level blocks with stable keys; every block renders formatted through rune-kit's
//! memoized `Markdown` except the one holding the cursor, which shows its raw markdown source
//! in an editor. Enter at a block's end starts a new block (an unclosed code fence or a table
//! still taking pipe rows keeps breaking lines instead); Backspace at a block's start merges
//! it with the block above — an empty block just goes away — so a construct's source edits
//! freely and no byte of it is ever lost; the arrows cross block boundaries at the note's
//! edges; clicking a rendered block puts the cursor in it, at the source byte nearest the
//! click. Block-level operations (split, merge, delete) undo and redo at the app level,
//! whole-note snapshots over the block model, with the focused block's own typing undoing
//! first through the editor's history.
//!
//! **File mode** (GLOSSARY): `tabula path/to/note.md` opens that file as the buffer instead of
//! the SQLite store — with no passphrase prompt at all (ADR-0007) — and edits save straight
//! back to the file, atomically and byte for byte, frontmatter and all, while the store's
//! note rows are never written and the store itself stays sealed. A store surface invoked
//! from a file note — the Palette (`Ctrl+P`), the All Notes list (`Ctrl+O`) — asks for the
//! passphrase at that moment, in place; cancelling returns to the file untouched. The
//! Palette still searches database notes once unlocked; switching to one flushes the file
//! first (spec, "File mode"). A file note wears its `file` chip in the status line (ticket
//! 10) — mono, on a 1px border at the design's one 3px radius besides key caps, ahead of
//! the title — and its markdown export writes straight back to its own file with no dialog
//! at all, the status line echoing `in place · <path>` in mono until the next keystroke
//! takes it away. A path that will not read is a clean error before any window
//! opens.
//!
//! Tests drive this same app headlessly through Rune's in-test `Runtime`, no display needed
//! (spec, "Testing Decisions"): assertions read what is on screen and what is in the store,
//! never view or store internals.
//!
//! The status line (GLOSSARY) — Focus mode's one strip of chrome — holds the note's title and
//! save-state dot at the left, the word count and the `?` hint at the right. The dot is
//! bright while the buffer holds keystrokes the store does not have, dim once they are
//! written. `?` toggles the keymap overlay, which lists the fixed keymap verbatim; Esc
//! closes it.

//! The themes (ticket 11) are a gallery of six dark palettes — gruvbox, catppuccin-mocha,
//! nord, tokyo-night, dracula, rose-pine — pure data (spec, "Themes"): each a named
//! three-colour seed — background, foreground, accent — that the kit derives every token
//! from, so editor text and background, markdown elements including code syntax colours, the
//! Palette, the All Notes list, the Outline pane, the status line and the overlays all carry
//! one palette, and no colour is hard-coded outside the theme definitions
//! ([`crate::theme`]). `Ctrl+T` picks the theme: the gallery lists — each theme its name and
//! its three colours — the choice applies the same frame, and the app config under the XDG
//! config home ([`crate::config`]) remembers it across launches.
//!
//! `Ctrl+E` (tickets 12 and 13) exports the open note: a small picker offers the two
//! kinds — **markdown**, the stored source itself, byte for byte, frontmatter and body
//! (ADR-0003: markdown export reassembles source verbatim); **PDF**, the same source
//! converted to Typst and compiled right inside the app — Typst embedded as a library,
//! never a shell-out, so the export works on a machine with nothing else installed
//! (ADR-0003) and its text is selectable (tabula-core's [`tabula_core::pdf`]). Either kind
//! then asks for a destination through the native save dialog, its default file name the
//! note's title, slugified ([`tabula_core::export`]), and the answered path receives the
//! export, written atomically. The buffer flushes before the dialog asks, so the export
//! and the store hold the same bytes; a file note's markdown export skips the dialog
//! entirely and writes in place instead (ticket 10). Cancelling writes nothing,
//! and the note is exactly where it was.

//! The Palette's one command (ticket 07): a query that fuzzy-matches "backup" pins the
//! **backup** verb above the hits — mono, led by the accent `›`, a right-hand `run` hint —
//! and Enter — or a click — snapshots the whole store into a timestamped file in the backups
//! directory beside the live database, the buffer flushed first so the snapshot holds every
//! keystroke the open note carries (spec, Backup; ADR-0001: a complete backup is one copyable
//! file, and the snapshot opens as a store in its own right). The Palette stays open and its
//! foot writes the result — `backup · written · <file>` — until the query changes.

//! The store's one destructive verb, **delete** (ticket 08, ADR-0006), is a second Palette
//! command — `!`-led, listed after backup — offered only while the open note is a store note
//! that has already been written: never a fresh, never-saved note, never a File note the app
//! does not own the buffer of. Enter turns the command row itself into the question —
//! `delete this note? no undo` with `↵ yes · esc keeps it` at its right — no second overlay,
//! no dialog; any key but Enter cancels the confirm with the store byte-identical, and the
//! confirming Enter removes the note's row and its FTS mirror from the store and lands the
//! app on a blank leaf, the deleted note no longer beneath the cursor.

//! The store is sealed at rest (ticket 15, ADR-0004): one passphrase — no YubiKey —
//! stretches through Argon2id and seals the whole database file under XChaCha20-Poly1305,
//! so the file on disk holds no readable byte of any note, and a backup snapshot is sealed
//! the same way. A store launch prompts (ticket 05, ADR-0007): a first launch — or a store
//! from before encryption — chooses the passphrase the store will be sealed with, typed
//! twice, `once more` confirming it (ADR-0010); every later one unlocks; either way the leaf
//! that follows is blank — never the note typed last. The prompt is the leaf itself (ticket
//! 06): no card, the page ground and the note's own measure, a mono eyebrow, the field where
//! the title will sit underlined by a hairline, the hint row under it, and no button anywhere
//! — Enter is the only key that acts. A wrong passphrase refuses cleanly — one mono line
//! under the hairline, and the store file never changes — and the decrypted database lives
//! only in memory, re-sealed whole on every
//! save, so no plaintext ever sits on disk. A file launch never prompts at all (ADR-0007):
//! the file opens at the caret and the store stays sealed until one of its surfaces — the
//! Palette, the All Notes list — asks for it, the unlock prompt appearing in place and
//! cancelling returning to the file untouched.

//! The typography (ticket 09) is deliberate, pure data too ([`crate::typography`]): the
//! prose sans is Inter and the code mono IBM Plex Mono, the four faces embedded so the app
//! renders identically on any machine; prose is 15 on 24 everywhere — editor and rendered
//! blocks one rhythm — the headings ladder 24/19/16.5/14.5, code sits at 13.5 on 21, and the
//! note column holds a centred 640-point measure with generous gutters. The window opens at
//! its chosen default and resizes no smaller than its chosen minimum.

use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use rune::{AppSpec, Color, Cx, Drag, El, FileDialogOptions, FileDialogResult, KeyEvent, Key, Phase, ScrollSpec, TextEdit, Tx, col, el, row, text, text_input};
use rune_kit::markdown::Markdown;
use rune_kit::Kit;
use tabula_core::export;
use tabula_core::file_mode;
use tabula_core::pdf;
use tabula_core::{Block, ListedNote, NoteId, SearchHit, Store, StoreError, derive_title, ends_in_open_fence, headings, merge_blocks, relative_date, short_date, split_blocks};

use typography::command_style;

mod config;
mod theme;
mod typography;

use theme::ThemeId;
use typography::{note_style, status_style};

/// Focus mode's one strip of permanent chrome: the status line (GLOSSARY). The note's title
/// and the save-state dot sit at its left end, the word count and the `?` hint at its right,
/// and nothing else ever (spec, "Status line").
const STATUS_LINE_HEIGHT: f32 = 26.0;

/// The fixed keymap (spec, "Keymap"): small, never remappable, and listed verbatim by the `?`
/// overlay. Every chord here is one the app handles today; later tickets append theirs here.
const KEYMAP: &[(&str, &str)] = &[
    ("Ctrl+P", "open the Palette"),
    ("Ctrl+O", "open the All Notes list"),
    ("Ctrl+Shift+O", "toggle the Outline pane"),
    ("Ctrl+T", "pick the theme"),
    ("Ctrl+E", "export the note as markdown or PDF"),
    ("Ctrl+S", "save the note now"),
    ("Ctrl+Z", "undo the last edit"),
    ("?", "toggle this keymap"),
    ("Esc", "close the Palette, the All Notes list, the theme picker, the Outline pane or this overlay"),
];

/// Seconds of typing stillness before autosave writes the note (spec, "Autosave": debounced
/// after typing stops). `Ctrl+S` writes now; the session's end writes whatever is left.
const AUTOSAVE_DEBOUNCE: f64 = 0.5;

/// How many hits the Palette lists at once.
const PALETTE_LIMIT: usize = 8;

/// The Palette's one command (ticket 07): the backup verb's name, shown as a row while the
/// query fuzzy-matches it, run by Enter or a click.
const BACKUP_COMMAND: &str = "backup";

/// The Palette's one destructive verb (ticket 08, ADR-0006): delete, listed after backup
/// while the query fuzzy-matches it — offered only over a store note that has already been
/// written, confirmed in the row itself.
const DELETE_COMMAND: &str = "delete";

/// The passphrase the headless tooling's throwaway store is sealed with (ADR-0004): no
/// prompt on a tooling run — its database side-effect-free, its goldens exactly what they
/// were — the same throwaway everything else about a tooling run is.
const TOOLING_PASSPHRASE: &str = "tooling";

/// How many rows the All Notes filter lists at once — the list's own scroll carries the rest,
/// and every note is one cleared filter away (the unfiltered list shows them all).
const ALL_NOTES_LIMIT: usize = 50;

/// How many whole-note snapshots the app-level undo stack keeps — the same bound the focused
/// block's own editor history keeps, so neither side of undo grows without end.
const UNDO_STEPS: usize = 128;

/// The Outline pane's (GLOSSARY) width: the fixed side strip the note gives up while the pane
/// is open — the note's own measure logic answers whatever width is left (ticket 09).
const OUTLINE_WIDTH: f32 = 220.0;

/// The All Notes table's rank gutter (ticket 09): the fixed narrow lane in the outer margin a
/// row's two-digit rank sits in, always present — recency said out loud, never folding.
const RANK_GUTTER: f32 = 28.0;

/// The All Notes table's tags column (ticket 09): the fixed lane the `#tag` cells and the
/// `TAGS` header share, so the column reads down the rows. Under the fold the tag rides
/// inline after the title instead, and the lane is gone.
const TAGS_COLUMN: f32 = 128.0;

/// The All Notes table's edited column (ticket 09): the fixed lane the right-aligned date
/// sits in, so the tags column holds one x on every row, whatever width a row's own date
/// runs. Under the fold the relative date takes its natural width instead.
const DATE_COLUMN: f32 = 48.0;

/// How much deeper each heading level sits in the Outline pane than the one above it: the
/// pane's whole indentation rhythm, one step per level.
const OUTLINE_INDENT: f32 = 14.0;

/// One whole-note state as a block-level operation left it: the blocks, the one that held
/// the cursor, and the caret's byte in it. What undo puts back and redo takes again (the
/// ticket's undo box): the operation is structural, so the step is the whole block model,
/// never the focused editor's own text alone.
#[derive(Clone)]
struct Snapshot {
    blocks: Vec<Block>,
    focused: usize,
    caret: usize,
}

/// The blank line every block keeps after it when Enter starts a new one: the separator inline
/// render's blocks are written with (canonically one, whatever blank run the note had).
const BLOCK_SEPARATOR: &str = "\n\n";

/// The buffer the open note lives in. Focus mode's every launch opens the SQLite store
/// (ADR-0001); a path argument opens **File mode** (GLOSSARY) instead, whose saves go to the
/// file and never to the store's note rows (spec, "File mode").
enum Buffer {
    /// The single SQLite store: `None` until the note's first save gives it a row id.
    Store { note_id: Option<NoteId> },
    /// The `.md` file given on the command line: saves go to it, atomically and byte for byte.
    File { path: PathBuf },
}

/// Focus mode's state: the note's blocks, the one holding the cursor, the store it autosaves
/// into, and the Palette while it is open. Nothing else is ever on screen.
struct State {
    /// The note's top-level blocks (ADR-0002): every one renders formatted except
    /// [`State::focused`], which shows its raw source in [`State::edit`].
    blocks: Vec<Block>,
    /// The block holding the cursor: the one block whose raw source is on screen.
    focused: usize,
    /// The focused block's editor, bound to that block's raw source.
    edit: TextEdit,
    store: Store,
    /// The one file the store is sealed in (ADR-0004): what the launch's passphrase
    /// prompt opens, once it is answered — the store's own path while it is open.
    store_path: PathBuf,
    /// The store's passphrase prompt while it is sealed (ticket 15): the launch's first
    /// screen, and — behind a file note (ticket 05) — the prompt a store surface asks
    /// for, [`Lock::then`] naming the surface it is standing in front of. `None` once the
    /// store is open, and every other surface lives behind it.
    lock: Option<Lock>,
    /// Where the open note's saves go (GLOSSARY: File mode).
    buffer: Buffer,
    /// The buffer holds keystrokes the store does not have yet.
    dirty: bool,
    /// The app-clock seconds (Rune's virtual clock headlessly) the unsaved change landed.
    dirty_since: Option<f64>,
    /// The in-place export's echo (ticket 10): the file note's own path once its markdown
    /// export has written the buffer back in place — the status line carries `in place ·
    /// <path>` in mono, the word on the accent and the path in the faintest ink — until the
    /// next keystroke into the note takes it away.
    echo: Option<PathBuf>,
    /// The Palette (GLOSSARY) while open.
    palette: Option<Palette>,
    /// The All Notes list (GLOSSARY) while open.
    all_notes: Option<AllNotes>,
    /// The `?` keymap overlay while open.
    overlay: bool,
    /// The Outline pane (GLOSSARY) while open: `Ctrl+Shift+O` toggles it, Esc closes it.
    outline: bool,
    /// The theme every surface carries (ticket 11): pure data ([`crate::theme`]) — the
    /// picker's choice, and the app config's memory of it.
    theme: ThemeId,
    /// Where the theme choice persists: the app config under the XDG config home — app
    /// configuration, not note data, so ADR-0001's single-store promise holds (spec,
    /// "Themes").
    config_path: PathBuf,
    /// The theme picker (`Ctrl+T`) while open.
    theme_picker: Option<ThemePicker>,
    /// The export picker (`Ctrl+E`) while open (ticket 13): the choice of markdown or PDF
    /// that opens the save dialog.
    export_picker: Option<ExportPicker>,
    /// Whole-note snapshots the block-level operations (split, merge, delete) left behind,
    /// one per operation, undone and redone at the app level.
    undo: Vec<Snapshot>,
    /// The states undo took away, put back by redo — cleared by any text edit, as an
    /// editor's redo is.
    redo: Vec<Snapshot>,
}

/// The fuzzy finder while open: the query being typed, the hits it ranks, the keyboard-chosen
/// row underlined — the Palette's commands while the query fuzzy-matches their names
/// (ticket 07's backup, ticket 08's delete after it), pinned above the hits, what backup
/// wrote once it has run, and delete's confirm while its row is the question.
struct Palette {
    query: TextEdit,
    /// The backup verb's command row (ticket 07): shown while the query fuzzy-matches its
    /// name, always the first row, one Enter away.
    backup: bool,
    /// The delete verb's command row (ticket 08): shown while the query fuzzy-matches its
    /// name and the open note is a saved store note — never a fresh one, never a File note —
    /// listed after the backup verb's row.
    delete: bool,
    /// The delete verb's confirm (ticket 08): the command row has become the question —
    /// `delete this note? no undo`, `↵ yes · esc keeps it` at its right — and Enter is the
    /// only key that answers it. Any other key cancels, the store byte-identical.
    confirming_delete: bool,
    /// The last command's result (ticket 07): the snapshot file backup wrote, written into
    /// the foot until the query changes.
    result: Option<String>,
    hits: Vec<SearchHit>,
    selected: usize,
}

/// The All Notes table (GLOSSARY, ticket 09) while open — the Palette's big brother: the
/// filter being typed, the rows it leaves (every note most recently edited first, the rank a
/// row's place in that order), and the keyboard-chosen row filled on the design's elevated
/// surface.
struct AllNotes {
    query: TextEdit,
    rows: Vec<ListedNote>,
    selected: usize,
}

/// The export picker's two rows (tickets 13 and 04): what `Ctrl+E` offers — each row a name
/// set in prose with one muted line under it saying what that kind of export is.
const EXPORT_KINDS: &[(&str, &str)] = &[
    ("markdown", "the stored source, byte for byte"),
    ("PDF", "selectable text, compiled in-app"),
];

/// The theme picker while open (ticket 11): the keyboard-chosen gallery row. The gallery
/// itself is data ([`crate::theme`]); the picker only remembers where the choice sits.
struct ThemePicker {
    selected: usize,
}

/// The store surface a file note's unlock prompt is standing in front of (ticket 05,
/// ADR-0007): what Enter opens once the passphrase is accepted — and what Esc cancels,
/// returning to the file note untouched. The launch's own prompt carries `None`: there is
/// nothing behind it to cancel back to.
#[derive(Clone, Copy, PartialEq, Eq)]
enum PendingSurface {
    Palette,
    AllNotes,
}

/// Why the last submitted passphrase was refused (ticket 06): one mono line under the
/// hairline, each refusal its own wording — and on none of them does the store file change.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Refusal {
    /// The typed passphrase does not open this sealed store — the unlock's clean refusal.
    Wrong,
    /// The first field was submitted empty: the store is never sealed to nothing (ADR-0004).
    Empty,
    /// The second field did not match the first (ADR-0010): the choice starts over.
    Mismatch,
}

/// The launch's one surface while the store is locked (tickets 15 and 06, ADR-0004): the
/// passphrase prompt, drawn as the leaf it unlocks — no card, the page ground and the note's
/// own measure. Choosing — a first launch, or a store from before encryption being sealed
/// in place — types the passphrase the store will be sealed with, `once more` confirming it
/// before it seals (ADR-0010); unlocking types the one it was sealed with. Enter submits; a
/// refused one says so in the one line under the hairline, and the store file never changes
/// until it is opened. From a file note (ticket 05) the same prompt is what a store surface
/// asks for, [`Lock::then`] naming the surface Enter continues into and Esc cancels back
/// from.
struct Lock {
    /// The passphrase being typed, hidden as it types.
    field: TextEdit,
    /// The first run's second field (ADR-0010, ticket 06): `None` until the first field's
    /// Enter stands the passphrase, then `once more` confirms it before the store seals —
    /// and a mismatch takes it away again, the choice starting over.
    again: Option<TextEdit>,
    /// The passphrase typed here is the one being *chosen* — a first launch, or an
    /// adoption — so any is accepted, it being the seal's own making.
    choosing: bool,
    /// The last submission's refusal, the one line under the hairline (ticket 06): `None`
    /// until one is refused.
    refused: Option<Refusal>,
    /// The store surface this prompt is standing in front of (ticket 05): set when a file
    /// note's Palette or All Notes list invoked it, opened by [`State::unlocked`] once the
    /// passphrase is accepted. Cancelling clears the prompt and the file note keeps its
    /// place; `None` on a launch, which has nothing to cancel back to.
    then: Option<PendingSurface>,
}

/// The prompt's fresh passphrase field: focused, empty, waiting.
fn lock_field() -> TextEdit {
    let mut field = TextEdit::new("");
    field.focused = true;
    field
}

/// The export picker while open (ticket 13): the keyboard-chosen row — markdown or PDF.
struct ExportPicker {
    selected: usize,
}

impl State {
    /// One session's state over the store at `path`, unlocked by `passphrase` (ADR-0004):
    /// a fresh blank note — one empty block with the cursor in it, ready to type (spec:
    /// "every launch opens a blank note"). The state the tests and the headless scenes
    /// build; a windowed launch prompts for the passphrase instead ([`State::launch`]).
    fn open(path: &Path, passphrase: &str) -> State {
        let store = open_store_at(path, passphrase);
        State::over(store, "")
    }

    /// File mode's session state (GLOSSARY), built directly — the way the tests construct a
    /// file-mode session in one step; a windowed launch gets here through [`State::launch`]
    /// instead, which opens the file with no prompt at all (ticket 05, ADR-0007). The `.md`
    /// file at `file` is the buffer, its whole source read byte for byte. The store still
    /// opens — the Palette searches database notes over it — but while the file buffer is
    /// open, saves go to the file and the store's note rows are never written (spec, "File
    /// mode"). A path that will not read is an error for the caller to surface, never a
    /// fabricated buffer.
    #[cfg(test)]
    fn open_file(file: &Path, store_path: &Path, passphrase: &str) -> std::io::Result<State> {
        let source = file_mode::read_source(file)?;
        let store = open_store_at(store_path, passphrase);
        let mut state = State::over(store, &source);
        state.buffer = Buffer::File { path: file.to_owned() };
        Ok(state)
    }

    /// Every windowed launch (tickets 15 and 05, ADR-0004, ADR-0007): a store launch is
    /// sealed at rest, so it opens on its passphrase prompt — choosing a passphrase where
    /// none is sealed yet (or a store from before encryption is being adopted), unlocking
    /// where one is — and the leaf that follows is always blank, never the note typed last.
    /// A file launch opens its file at the caret with no prompt at all: the file is the
    /// buffer from the first frame, the placeholder store holds the surface, and the store
    /// stays sealed until one of its surfaces asks for it. A path that will not read is
    /// answered on stderr — the clean error it always was — and the store's own launch is
    /// what is left.
    fn launch(store_path: &Path, pending_file: Option<PathBuf>) -> State {
        let mut state = State::over(Store::ephemeral().expect("the placeholder store opens"), "");
        state.store_path = store_path.to_owned();
        if let Some(file) = pending_file {
            match file_mode::read_source(&file) {
                Ok(source) => {
                    state.load_source(&source);
                    state.buffer = Buffer::File { path: file };
                    return state;
                }
                Err(e) => eprintln!("tabula: cannot open {}: {e}", file.display()),
            }
        }
        let choosing = !Store::sealed(store_path);
        state.lock = Some(Lock {
            field: lock_field(),
            again: None,
            choosing,
            refused: None,
            then: None,
        });
        state
    }

    /// Enter on the passphrase prompt (tickets 15 and 06): unlocking, the passphrase opens
    /// the store — and with it everything else, Focus mode and the file a path argument asked
    /// for. A first run asks twice (ADR-0010): the first Enter stands the passphrase and
    /// waits for `once more`; the second seals the store under it — and a mismatch refuses
    /// and the choice starts over, the first field keeping its place, cleared. A refused
    /// passphrase says so in the one line under the hairline, the field keeps its place and
    /// its contents clear, and the store file never changes until it opens. An empty
    /// passphrase refuses too — the store is never sealed to nothing (ADR-0004: there is no
    /// unencrypted mode).
    fn submit_passphrase(&mut self) {
        // The prompt comes off the state while it answers, so the store it opens can take its
        // place — and it goes back only if the passphrase was refused.
        let Some(mut lock) = self.lock.take() else { return };
        // `once more` (ADR-0010): the second field confirms the first. The two match and the
        // passphrase seals the store under them both; anything else refuses and the choice
        // starts over, the first field keeping its place, cleared.
        if let Some(again) = lock.again.as_mut() {
            let first = lock.field.text.clone();
            if first == again.text {
                match Store::open(&self.store_path, &first) {
                    Ok(store) => {
                        self.unlocked(store, lock);
                        return;
                    }
                    Err(e) => eprintln!("tabula: opening the store failed: {e}"),
                }
                self.lock = Some(lock);
                return;
            }
            lock.refused = Some(Refusal::Mismatch);
            lock.again = None;
            lock.field.replace_text("");
            lock.field.focused = true;
            self.lock = Some(lock);
            return;
        }
        // Choosing: an empty passphrase seals nothing, so the field refuses in place; a
        // standing one moves to `once more`, the first field going quiet behind it.
        if lock.choosing {
            if lock.field.text.is_empty() {
                lock.refused = Some(Refusal::Empty);
            } else {
                lock.refused = None;
                lock.field.focused = false;
                lock.again = Some(lock_field());
            }
            self.lock = Some(lock);
            return;
        }
        // Unlocking: the passphrase opens the store or refuses cleanly — the line under the
        // hairline says so, the field keeps its place and its contents clear, and the store
        // file is byte for byte what it was.
        let passphrase = lock.field.text.clone();
        match Store::open(&self.store_path, &passphrase) {
            Ok(store) => self.unlocked(store, lock),
            Err(StoreError::WrongPassphrase) => {
                lock.refused = Some(Refusal::Wrong);
                lock.field.replace_text("");
                self.lock = Some(lock);
            }
            Err(e) => {
                eprintln!("tabula: opening the store failed: {e}");
                self.lock = Some(lock);
            }
        }
    }

    /// The store opened by its passphrase: the prompt goes away, the placeholder store it
    /// guarded is replaced by the real one — and the surface the prompt was standing in
    /// front of (ticket 05) opens, exactly the one the user asked for. A launch's prompt
    /// asks for nothing beyond the store itself, so the blank leaf is what follows.
    fn unlocked(&mut self, store: Store, lock: Lock) {
        self.store = store;
        match lock.then {
            Some(PendingSurface::Palette) => self.open_palette(),
            Some(PendingSurface::AllNotes) => self.open_all_notes(),
            None => {}
        }
    }

    /// State over a store holding the note whose source is `source`: the source splits into
    /// blocks (ADR-0002) and the cursor lands at the start of the first. The store knows its
    /// own file — the one the passphrase prompt would open — so the state carries it too
    /// (ADR-0004).
    fn over(store: Store, source: &str) -> State {
        let store_path = store.path().map(Path::to_owned).unwrap_or_default();
        let mut blocks = split_blocks(source);
        if blocks.is_empty() {
            blocks.push(Block { content: String::new(), tail: String::new() });
        }
        let mut edit = TextEdit::new(blocks[0].content.clone());
        edit.set_caret(0);
        edit.focused = true;
        State {
            blocks,
            focused: 0,
            edit,
            store,
            store_path,
            lock: None,
            buffer: Buffer::Store { note_id: None },
            dirty: false,
            dirty_since: None,
            echo: None,
            palette: None,
            all_notes: None,
            overlay: false,
            outline: false,
            theme: ThemeId::default(),
            // The throwaway config every session state starts with: only `init` adopts the
            // real app config, so a state built any other way — a test session, a headless
            // scene — never reads or writes the user's choice.
            config_path: std::env::temp_dir().join(format!("tabula-session-{}.config", std::process::id())),
            theme_picker: None,
            export_picker: None,
            undo: Vec::new(),
            redo: Vec::new(),
        }
    }

    /// The note's whole raw source: every block's content with its separator after it, byte for
    /// byte — what autosave writes and what the store keeps.
    fn source(&self) -> String {
        merge_blocks(&self.blocks)
    }

    /// The focused block's editor text is its raw source: called after every edit the editor
    /// takes, so the block the cursor leaves behind is always current.
    fn sync_focused(&mut self) {
        self.blocks[self.focused].content = self.edit.text.clone();
    }

    /// Puts the cursor in block `i`, its caret at byte `caret`: the block it leaves renders
    /// formatted again, block `i` mounts the raw-source editor.
    fn focus_block(&mut self, i: usize, caret: usize) {
        self.sync_focused();
        self.focused = i;
        self.mount_focused(caret);
    }

    /// Mounts the raw-source editor on the focused block, its caret at byte `caret`. The
    /// editor's own undo history starts empty here — block-level history lives in
    /// [`State::undo`], and in-block history belongs to the block's editing session.
    fn mount_focused(&mut self, caret: usize) {
        let mut edit = TextEdit::new(self.blocks[self.focused].content.clone());
        edit.focused = true;
        edit.set_caret(caret);
        self.edit = edit;
    }

    /// The note's state as one undoable step: every block, the focused one, and its caret.
    fn snapshot(&mut self) -> Snapshot {
        self.sync_focused();
        Snapshot { blocks: self.blocks.clone(), focused: self.focused, caret: self.edit.focus }
    }

    /// Records the state a block-level operation is about to leave behind, and clears
    /// whatever undo had ready to redo — a new step in the timeline, as an editor's is.
    fn push_undo(&mut self) {
        let snap = self.snapshot();
        self.undo.push(snap);
        self.redo.clear();
        while self.undo.len() > UNDO_STEPS {
            self.undo.remove(0);
        }
    }

    /// Puts a snapshot back: its blocks, its focused block and its caret. The editor mounts
    /// fresh, so the buffer is ahead of the store until autosave writes it.
    fn restore(&mut self, snap: Snapshot) {
        self.blocks = snap.blocks;
        self.focused = snap.focused;
        self.mount_focused(snap.caret);
        self.dirty = true;
    }

    /// Undoes the last block-level operation (split, merge, delete) — whole note, whole
    /// blocks. `false` when none is left, so the caller can hand the chord to the focused
    /// block's own editor history instead.
    fn undo_block_op(&mut self) -> bool {
        let Some(snap) = self.undo.pop() else { return false };
        let current = self.snapshot();
        self.restore(snap);
        self.redo.push(current);
        true
    }

    /// Redoes the block-level operation undo last took away. `false` when none is left.
    fn redo_block_op(&mut self) -> bool {
        let Some(snap) = self.redo.pop() else { return false };
        let current = self.snapshot();
        self.restore(snap);
        self.undo.push(current);
        true
    }

    /// Loads a note's source into the surface: the source splits into blocks, the cursor lands
    /// at the start of the first. Another note's history never follows it in — both sides of
    /// the app-level undo stack start empty for the note now open.
    fn load_source(&mut self, source: &str) {
        let mut blocks = split_blocks(source);
        if blocks.is_empty() {
            blocks.push(Block { content: String::new(), tail: String::new() });
        }
        self.blocks = blocks;
        self.focused = 0;
        self.mount_focused(0);
        self.undo.clear();
        self.redo.clear();
        // A note switch takes the in-place export's echo with it (ticket 10): the echo names
        // the file just written, never the note now open.
        self.echo = None;
    }

    /// `Ctrl+N` (ticket 05, spec "Launch behaviour"): the buffer saves first — whatever the
    /// open note carries is written wherever it lives — and a blank leaf takes the surface:
    /// one empty block with the cursor in it, no note id, the note typed before it never
    /// reloaded. A file note keeps its file: the blank leaf is a store note's, and a store
    /// the file never unlocked stays sealed — the chord does nothing there.
    fn new_note(&mut self) {
        if matches!(self.buffer, Buffer::File { .. }) {
            return;
        }
        self.save();
        self.load_source("");
        self.buffer = Buffer::Store { note_id: None };
        self.dirty = false;
        self.dirty_since = None;
    }

    /// Whether Enter at the focused block's end keeps breaking lines inside it: an unclosed
    /// code fence is still taking code, and a table keeps taking rows while every non-blank
    /// line of it is a pipe row the caret sits at the end of. Anything else ends the block.
    fn focused_block_takes_lines(&self) -> bool {
        let content = self.edit.text.as_str();
        if ends_in_open_fence(content) {
            return true;
        }
        let mut rows = 0;
        for line in content.lines() {
            if line.trim().is_empty() {
                continue;
            }
            if !line.trim_start().starts_with('|') {
                return false;
            }
            rows += 1;
        }
        // The caret has to sit at the end of a row: after the Enter that broke one, the source
        // ends in a newline and the caret is on the blank line that lets the table go.
        rows > 0 && !content.ends_with('\n')
    }

    /// Whether the focused block's source is a fenced code construct — open or closed, ```
    /// or `~~~` — so the raw source under the cursor edits in the mono family, as it renders
    /// (ticket 09: the code family wired app-wide, the editing surface included).
    fn focused_is_fence(&self) -> bool {
        self.edit.text.starts_with("```") || self.edit.text.starts_with("~~~")
    }

    /// Enter in the focused block: mid-block it breaks the block's own line; at a block's end
    /// it starts a new one, unless the block is still taking lines (a fence, a table in
    /// progress).
    fn enter(&mut self) {
        let at_end = self.edit.anchor == self.edit.focus && self.edit.focus == self.edit.text.len();
        if !at_end || self.focused_block_takes_lines() {
            self.edit.insert("\n");
            self.sync_focused();
            self.dirty = true;
            return;
        }
        // A new block: the one it leaves keeps a blank line after it, the new one takes the
        // separator that used to follow and the cursor. The split is a block-level operation,
        // so the state it leaves behind is one undoable step (the ticket's undo box).
        self.sync_focused();
        self.push_undo();
        let tail = std::mem::replace(&mut self.blocks[self.focused].tail, BLOCK_SEPARATOR.to_owned());
        self.blocks
            .insert(self.focused + 1, Block { content: String::new(), tail });
        self.focused += 1;
        let mut edit = TextEdit::new(String::new());
        edit.focused = true;
        self.edit = edit;
        self.dirty = true;
    }

    /// Backspace at the focused block's first byte: an empty block goes away — the cursor
    /// lands at the end of the block above, the blank run it held is deleted — and anything
    /// else merges with the block above, the separator between them kept in the joined
    /// source, so no byte of either block is lost (the ticket's merge). The merged source is
    /// one block until the note is opened again, and re-splitting it takes the constructs
    /// apart byte-exactly — tabula-core's construct-mixture suite proves that half.
    fn merge_with_block_above(&mut self) {
        let i = self.focused;
        let current = self.blocks[i].content.clone();
        self.push_undo();
        if current.is_empty() {
            // An empty block between content: deleting it drops the blank run it held.
            self.blocks.remove(i);
            self.focused = i - 1;
            let end = self.blocks[i - 1].content.len();
            self.mount_focused(end);
        } else if self.blocks[i - 1].content.is_empty() {
            // The block above is the empty one: it goes away instead, the cursor stays put.
            self.blocks.remove(i - 1);
            self.focused = i - 1;
            self.mount_focused(0);
        } else {
            // Two constructs join into one block's source, separator and all; the cursor
            // stays at the same text it was sitting before, now inside the joined source.
            let mut joined = self.blocks[i - 1].content.clone();
            joined.push_str(&self.blocks[i - 1].tail);
            let at = joined.len();
            joined.push_str(&current);
            self.blocks[i - 1].content = joined;
            self.blocks[i - 1].tail = std::mem::take(&mut self.blocks[i].tail);
            self.blocks.remove(i);
            self.focused = i - 1;
            self.mount_focused(at);
        }
        self.dirty = true;
    }

    /// Writes the buffer to wherever it lives if it holds anything new: the store's note row
    /// (the note's first save gives it one, every later one updates it in place — raw source in
    /// verbatim, title and tags derived for indexing, ADR-0001), or — in File mode (GLOSSARY) —
    /// the `.md` file itself, atomically and byte for byte, the store's rows untouched (spec,
    /// "File mode").
    fn save(&mut self) {
        if !self.dirty {
            return;
        }
        self.sync_focused();
        let now = unix_now();
        let source = self.source();
        let result = match &mut self.buffer {
            Buffer::Store { note_id } => match note_id {
                None => self.store.save_note(&source, now).map(|id| *note_id = Some(id)).map_err(|e| e.to_string()),
                Some(id) => self.store.update_note(*id, &source, now).map_err(|e| e.to_string()),
            },
            Buffer::File { path } => file_mode::save_source(path, &source).map_err(|e| e.to_string()),
        };
        if let Err(e) = result {
            eprintln!("tabula: saving the note failed: {e}");
        }
        self.dirty = false;
        self.dirty_since = None;
    }

    /// `Ctrl+E`: opens the export picker (tickets 12 and 13) — the note's two ways out,
    /// **markdown** ([`State::export`]) and **PDF** ([`State::export_pdf`]), each its own
    /// row. Enter or a click on a row runs that kind's export; Esc closes, and nothing is
    /// written. The note's editor gives focus up while the picker is open, and any open
    /// Palette closes — the picker is the one surface, not a stack.
    fn open_export_picker(&mut self) {
        self.palette = None;
        self.edit.focused = false;
        self.export_picker = Some(ExportPicker { selected: 0 });
    }

    /// Closes the export picker without writing anything, the caret back in the note.
    fn close_export_picker(&mut self) {
        self.export_picker = None;
        self.edit.focused = true;
    }

    /// Moves the keyboard's choice through the export picker's rows, wrapping at both ends.
    fn move_export_selection(&mut self, step: isize) {
        let Some(p) = self.export_picker.as_mut() else { return };
        let len = EXPORT_KINDS.len() as isize;
        p.selected = (p.selected as isize + step).rem_euclid(len) as usize;
    }

    /// Exports the kind the click (or Enter's choice) landed on: row 0 markdown, row 1 PDF.
    fn choose_export_at(&mut self, i: usize, tx: &mut Tx) {
        self.close_export_picker();
        if i == 0 {
            self.export(tx);
        } else if i == 1 {
            self.export_pdf(tx);
        }
    }

    /// The markdown export's half of the picker (ticket 12): the stored source itself, byte
    /// for byte, to wherever the native save dialog names (spec, "Export"). The buffer
    /// flushes first, so the bytes the dialog answers with are exactly the bytes the store
    /// holds, and the dialog's default file name is the note's title, slugified
    /// ([`export::file_name`]). The dialog's answer writes the export atomically on a later
    /// frame; cancelling writes nothing, and the note is exactly where it was. A file note
    /// never gets this far (ticket 10): [`State::export_in_place`] answers instead — no
    /// dialog, the file the note already is.
    fn export(&mut self, tx: &mut Tx) {
        // A file note's markdown export is a write, not a question (ticket 10): straight
        // back to the file the note already is, atomically and byte for byte, and the status
        // line says so in place.
        if matches!(self.buffer, Buffer::File { .. }) {
            self.export_in_place();
            return;
        }
        self.save();
        self.sync_focused();
        let source = self.source();
        let options = FileDialogOptions {
            title: "Export note".into(),
            file_name: Some(export::file_name(&source)),
            ..FileDialogOptions::default()
        }
        .filter("Markdown", &["md"]);
        tx.save_file(options, move |_: &mut State, result: FileDialogResult, _: &mut Tx| {
            match result {
                Ok(Some(path)) => {
                    if let Err(e) = export::save(&path, &source) {
                        eprintln!("tabula: exporting the note to {} failed: {e}", path.display());
                    }
                }
                Ok(None) => {}
                Err(e) => eprintln!("tabula: the export dialog failed: {e}"),
            }
        });
    }

    /// The file note's own export (ticket 10, user story 10): in place, with no dialog —
    /// the buffer flushes first so the bytes written are the bytes on screen, then the write
    /// goes through the existing file-mode path, atomically and byte for byte, the store's
    /// rows never touched. The status line echoes `in place · <path>` afterwards ([`State::echo`])
    /// and the next keystroke takes it away.
    fn export_in_place(&mut self) {
        let path = match &self.buffer {
            Buffer::File { path } => path.clone(),
            // A store note exports through the dialog; the caller checks before coming here.
            Buffer::Store { .. } => return,
        };
        self.sync_focused();
        let source = self.source();
        if let Err(e) = file_mode::save_source(&path, &source) {
            eprintln!("tabula: exporting the note to {} failed: {e}", path.display());
        }
        self.dirty = false;
        self.dirty_since = None;
        self.echo = Some(path);
    }

    /// The PDF export's half of the picker (ticket 13): the same save flow as markdown —
    /// the buffer flushes first, then the native save dialog asks for a destination, its
    /// default file name the note's title slugified with `.pdf` on the end
    /// ([`export::pdf_file_name`]) — and the answered path receives the note compiled
    /// through embedded Typst ([`pdf::compile`], ADR-0003): markdown to Typst to PDF, all
    /// inside the process, its text selectable and nothing outside the app ever invoked.
    /// Cancelling writes nothing, and the note is exactly where it was.
    fn export_pdf(&mut self, tx: &mut Tx) {
        self.save();
        self.sync_focused();
        let source = self.source();
        let options = FileDialogOptions {
            title: "Export note as PDF".into(),
            file_name: Some(export::pdf_file_name(&source)),
            ..FileDialogOptions::default()
        }
        .filter("PDF", &["pdf"]);
        tx.save_file(options, move |_: &mut State, result: FileDialogResult, _: &mut Tx| {
            match result {
                Ok(Some(path)) => match pdf::compile(&source, typography::FONT_FILES) {
                    Ok(bytes) => {
                        if let Err(e) = export::save_pdf(&path, &bytes) {
                            eprintln!("tabula: exporting the note to {} failed: {e}", path.display());
                        }
                    }
                    // The compile failure never writes a file: the destination stays
                    // exactly what it was, and the reason is on stderr.
                    Err(e) => eprintln!("tabula: compiling the note's PDF failed: {e}"),
                },
                Ok(None) => {}
                Err(e) => eprintln!("tabula: the export dialog failed: {e}"),
            }
        });
    }

    /// Opens the keymap overlay over the note: the note yields focus, and `?` or Esc closes.
    fn open_overlay(&mut self) {
        self.edit.focused = false;
        self.overlay = true;
    }

    /// Closes the keymap overlay and puts the caret back in the note.
    fn close_overlay(&mut self) {
        self.overlay = false;
        self.edit.focused = true;
    }

    /// Whether the store behind the app is the real, unlocked one (ticket 05): a launch's
    /// prompt keeps it false until its passphrase is accepted, and a file note keeps it
    /// false — the placeholder store holds the surface until one of the store's surfaces
    /// asks for the passphrase. The one condition the Palette and the All Notes list check
    /// before they touch the store, so nothing else opens it silently while a file note is
    /// showing.
    fn store_open(&self) -> bool {
        self.store.path().is_some()
    }

    /// Opens the Palette over the note: fresh query, focus in it, nothing listed until the
    /// query asks for something — a command's name included, when that is what it spells
    /// (ticket 07). From a file note over a sealed store (ticket 05, ADR-0007) it is the
    /// store's surface asking: the unlock prompt appears in place, Enter continues into the
    /// Palette the user asked for, and Esc cancels back to the file untouched.
    fn open_palette(&mut self) {
        if !self.store_open() {
            self.edit.focused = false;
            let choosing = !Store::sealed(&self.store_path);
            self.lock = Some(Lock {
                field: lock_field(),
                again: None,
                choosing,
                refused: None,
                then: Some(PendingSurface::Palette),
            });
            return;
        }
        let mut query = TextEdit::new("");
        query.focused = true;
        self.edit.focused = false;
        self.palette = Some(Palette {
            query,
            backup: false,
            delete: false,
            confirming_delete: false,
            result: None,
            hits: Vec::new(),
            selected: 0,
        });
    }

    /// Closes the Palette and puts the caret back in the note.
    fn close_palette(&mut self) {
        self.palette = None;
        self.edit.focused = true;
    }

    /// Reruns the Palette's search over the store: title, body and tags, recency favored —
    /// and the command rows the query fuzzy-matches: the backup verb (ticket 07), the delete
    /// verb after it (ticket 08). A file note never sees either row (ticket 05): both are
    /// store verbs, and the app must not act on a store it does not own the buffer of. The
    /// delete verb needs a note to delete, so it never appears over a fresh, never-saved
    /// note either — only over the store note that is open. A changed query also clears the
    /// last command's result and any confirm standing: the foot names what was written only
    /// until the user asks for something else.
    fn refresh_palette(&mut self) {
        let Some(p) = self.palette.as_mut() else { return };
        p.backup = matches!(self.buffer, Buffer::Store { .. })
            && fuzzy_matches_command(&p.query.text, BACKUP_COMMAND);
        p.delete = matches!(self.buffer, Buffer::Store { note_id: Some(_) })
            && fuzzy_matches_command(&p.query.text, DELETE_COMMAND);
        p.confirming_delete = false;
        p.result = None;
        let hits = self.store.search(&p.query.text, PALETTE_LIMIT, unix_now());
        p.hits = hits.expect("the palette search runs");
        p.selected = 0;
    }

    /// Opens the store's Note `id` as the buffer — the open path the Palette and the All Notes
    /// list share. The note loads split into blocks: the first holds the cursor as raw source,
    /// the rest render formatted. In File mode (GLOSSARY) the switch flushes the file first —
    /// whatever the file buffer holds is written to it before a database note takes the surface
    /// (ticket 06) — and the buffer the switch lands in is the store's.
    fn open_note(&mut self, id: NoteId) {
        if matches!(self.buffer, Buffer::File { .. }) {
            self.save();
        }
        let source = self.store.note_source(id).expect("the chosen note reads back");
        self.load_source(&source);
        self.buffer = Buffer::Store { note_id: Some(id) };
        self.dirty = false;
        self.dirty_since = None;
    }

    /// Runs the row the keyboard chose (Enter): a command row while the choice sits on one —
    /// the backup verb runs in place, the Palette staying open so its foot can write what it
    /// wrote; the delete verb turns its own row into the question (ticket 08), and the Enter
    /// that answers it deletes — else the chosen hit's note, which opens and closes the
    /// Palette over it.
    fn open_selected(&mut self) {
        let chosen = {
            let Some(p) = self.palette.as_ref() else { return };
            // The command rows own the top of the list — backup first (ticket 07), delete
            // after it (ticket 08) — and the hits follow.
            let commands = p.backup as usize + p.delete as usize;
            if p.selected < commands {
                (
                    p.backup && p.selected == 0,
                    p.delete && p.selected == p.backup as usize,
                    None,
                )
            } else {
                (false, false, p.hits.get(p.selected - commands).map(|hit| hit.id))
            }
        };
        if chosen.1 {
            // Enter on the delete verb's row: the row is the question the second time round —
            // the first Enter stands it, the confirming one deletes (ticket 08).
            let confirming =
                self.palette.as_ref().expect("the Palette just answered").confirming_delete;
            if confirming {
                self.delete_open_note();
            } else if let Some(p) = self.palette.as_mut() {
                p.confirming_delete = true;
            }
            return;
        }
        if chosen.0 {
            self.run_backup();
        } else if let Some(id) = chosen.2 {
            self.close_palette();
            self.open_note(id);
        }
    }

    /// Runs the row a click landed on — a command verb's, or a hit's note (tickets 07 and
    /// 08).
    fn open_hit(&mut self, i: usize) {
        if let Some(p) = self.palette.as_mut() {
            p.selected = i;
        }
        self.open_selected();
    }

    /// A click on the delete verb's row (ticket 08): the row becomes the question, as Enter
    /// makes it — and a click on the question cancels it, Enter being the only key that
    /// answers.
    fn press_delete_row(&mut self) {
        let row = self.palette.as_ref().map(|p| p.backup as usize).unwrap_or(0);
        if let Some(p) = self.palette.as_mut() {
            p.selected = row;
            p.confirming_delete = !p.confirming_delete;
        }
    }

    /// Cancels the delete verb's confirm (ticket 08): the row is the command again, and the
    /// store has not lost a byte.
    fn cancel_delete_confirm(&mut self) {
        if let Some(p) = self.palette.as_mut() {
            p.confirming_delete = false;
        }
    }

    /// The confirming Enter (ticket 08, ADR-0006): the open note's row and its FTS mirror
    /// leave the store together — and a blank leaf takes the surface, for the note on screen
    /// no longer exists, so the buffer never writes to it again: no note id, nothing dirty,
    /// a fresh editor.
    fn delete_open_note(&mut self) {
        let id = match &self.buffer {
            Buffer::Store { note_id: Some(id) } => *id,
            _ => return,
        };
        if let Err(e) = self.store.delete_note(id) {
            eprintln!("tabula: deleting the note failed: {e}");
        }
        self.close_palette();
        self.load_source("");
        self.buffer = Buffer::Store { note_id: None };
        self.dirty = false;
        self.dirty_since = None;
    }

    /// Runs the Palette's backup verb (ticket 07): the buffer flushes first — the snapshot
    /// holds every keystroke the open note carries — then the whole store snapshots through
    /// SQLite's own `VACUUM INTO` into a timestamped file in the backups directory beside the
    /// live database, a complete copy that opens as a store in its own right (spec, Backup;
    /// ADR-0001: a complete backup is one copyable file). The note is exactly where it was,
    /// and the Palette's foot names the file it wrote, staying until the query changes. A
    /// failure is reported, never a panic.
    fn run_backup(&mut self) {
        self.save();
        match self.store.backup(unix_now()) {
            Ok(path) => {
                if let Some(name) = path.file_name() {
                    if let Some(p) = self.palette.as_mut() {
                        p.result = Some(name.to_string_lossy().into_owned());
                    }
                }
            }
            Err(e) => eprintln!("tabula: backing the store up failed: {e}"),
        }
    }

    /// Moves the keyboard's choice through the Palette's rows — the command rows and the
    /// hits, wrapping at both ends (ticket 07: one list, the backup verb's command row
    /// index 0, the delete verb's after it).
    fn move_palette_selection(&mut self, step: isize) {
        let Some(p) = self.palette.as_mut() else { return };
        let len = p.backup as isize + p.delete as isize + p.hits.len() as isize;
        if len == 0 {
            return;
        }
        p.selected = (p.selected as isize + step).rem_euclid(len) as usize;
    }

    /// Opens the All Notes list (GLOSSARY) over the note: fresh filter, focus in it, every
    /// note recent first — the note behind it is inert until Esc returns to it. From a file
    /// note over a sealed store (ticket 05, ADR-0007) it is the store's surface asking: the
    /// unlock prompt appears in place, Enter continues into the list the user asked for,
    /// and Esc cancels back to the file untouched.
    fn open_all_notes(&mut self) {
        if !self.store_open() {
            self.edit.focused = false;
            let choosing = !Store::sealed(&self.store_path);
            self.lock = Some(Lock {
                field: lock_field(),
                again: None,
                choosing,
                refused: None,
                then: Some(PendingSurface::AllNotes),
            });
            return;
        }
        let mut query = TextEdit::new("");
        query.focused = true;
        self.edit.focused = false;
        let rows = self.store.list_notes().expect("the All Notes list reads");
        self.all_notes = Some(AllNotes { query, rows, selected: 0 });
    }

    /// Closes the All Notes list and puts the caret back in the note, exactly as it was.
    fn close_all_notes(&mut self) {
        self.all_notes = None;
        self.edit.focused = true;
    }

    /// Reruns the All Notes table's own view of the store: an empty filter lists every note
    /// most recently edited first, a typed one narrows through the same fuzzy FTS the Palette
    /// searches — and keeps that order, as the foot's rule says: the rank is recency, never
    /// the FTS's importance.
    fn refresh_all_notes(&mut self) {
        let Some(n) = self.all_notes.as_mut() else { return };
        let mut rows = if n.query.text.is_empty() {
            self.store.list_notes().expect("the All Notes list reads")
        } else {
            self.store
                .filter_notes(&n.query.text, ALL_NOTES_LIMIT, unix_now())
                .expect("the All Notes filter runs")
        };
        rows.sort_by(|a, b| {
            b.updated_at.partial_cmp(&a.updated_at).expect("a note's clock is never NaN")
        });
        n.rows = rows;
        n.selected = 0;
    }

    /// Moves the keyboard's choice through the All Notes rows, wrapping at both ends.
    fn move_notes_selection(&mut self, step: isize) {
        let Some(n) = self.all_notes.as_mut() else { return };
        if n.rows.is_empty() {
            return;
        }
        let len = n.rows.len() as isize;
        n.selected = (n.selected as isize + step).rem_euclid(len) as usize;
    }

    /// Enter opens the row the keyboard chose and closes the list, into Focus mode.
    fn open_chosen_note(&mut self) {
        let id = {
            let Some(n) = self.all_notes.as_ref() else { return };
            let Some(row) = n.rows.get(n.selected) else { return };
            row.id
        };
        self.open_note(id);
        self.close_all_notes();
    }

    /// Opens the row a click landed on and closes the list, into Focus mode.
    fn open_listed(&mut self, i: usize) {
        let id = {
            let Some(n) = self.all_notes.as_ref() else { return };
            let Some(row) = n.rows.get(i) else { return };
            row.id
        };
        self.open_note(id);
        self.close_all_notes();
    }

    /// Adopts the app config at `path` (spec, "Themes"): the theme it names is the one the
    /// app opens with — the shipped default when it names nothing — and later theme choices
    /// persist there. `init` runs this at every launch; a config that will not read changes
    /// nothing (ticket 11's third box).
    fn adopt_config(mut self, path: &Path) -> Self {
        self.config_path = path.to_owned();
        if let Some(id) = config::load(path) {
            self.theme = id;
        }
        self
    }

    /// Opens the theme picker over the note (ticket 11): the gallery's six themes listed, the
    /// active one's row chosen, focus out of the note, and any open Palette closed — the
    /// picker is the one surface, not a stack.
    fn open_theme_picker(&mut self) {
        self.palette = None;
        self.edit.focused = false;
        self.theme_picker = Some(ThemePicker { selected: self.theme.position() });
    }

    /// Closes the theme picker and puts the caret back in the note, the theme where it was.
    fn close_theme_picker(&mut self) {
        self.theme_picker = None;
        self.edit.focused = true;
    }

    /// Applies theme `id` at once (ticket 11's second box): every surface re-themes the same
    /// frame — the view reads the state's theme, nothing is cached — the choice is written to
    /// the app config for the next launch, and the picker closes.
    fn apply_theme(&mut self, id: ThemeId) {
        self.theme = id;
        if let Err(e) = config::save(&self.config_path, id) {
            eprintln!("tabula: saving the chosen theme failed: {e}");
        }
        self.close_theme_picker();
    }

    /// Applies the gallery row the click (or Enter's choice) landed on.
    fn choose_theme_at(&mut self, i: usize) {
        if let Some(id) = theme::ALL.get(i) {
            self.apply_theme(*id);
        }
    }

    /// Moves the keyboard's choice through the gallery, wrapping at both ends.
    fn move_theme_selection(&mut self, step: isize) {
        let Some(p) = self.theme_picker.as_mut() else { return };
        let len = theme::ALL.len() as isize;
        p.selected = (p.selected as isize + step).rem_euclid(len) as usize;
    }
}

impl Drop for State {
    /// The session's end is the last autosave path: quitting drops the app state, and any
    /// unsaved keystrokes are written on the way out (spec, "flushed on window close" — the
    /// windowed run also flushes through `App::on_close`, which runs the same save).
    fn drop(&mut self) {
        self.save();
    }
}

/// The single note store (ADR-0001) opened — created sealed if absent (ADR-0004) — at
/// `path` under `passphrase`, its directory made on the way, as every launch needs it:
/// Focus mode's saves go into it, and File mode's Palette reads database notes out of it.
fn open_store_at(path: &Path, passphrase: &str) -> Store {
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir).expect("the store's directory is created");
    }
    Store::open(path, passphrase).expect("the note store opens")
}

/// The wall clock in unix seconds: the store's timestamps and the recency clock searches rank
/// against.
fn unix_now() -> f64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("the clock is after the epoch")
        .as_secs_f64()
}

/// Where the launch's buffer comes from, as the command line asked: the single SQLite store
/// (every launch's Focus mode, ADR-0001), or the `.md` file a path argument names — File mode
/// (GLOSSARY).
enum Mode {
    Store,
    File(PathBuf),
}

/// The launch's mode from the command line: no path argument opens the store; one path
/// argument opens File mode (spec: `tabula some.md`); a path followed by anything else is a
/// clean usage error. An argument that starts with `-` belongs to the framework's own flags
/// (`--help` among them), so it opens the store and the framework answers it. Headless
/// tooling runs (`--snap`, `--script`, `--tree`, …) keep the throwaway store — their arguments
/// are the tooling's, never a note file.
fn mode_from_env() -> Mode {
    if rune::tooling::is_headless() {
        return Mode::Store;
    }
    let mut args = std::env::args_os().skip(1);
    let Some(first) = args.next() else { return Mode::Store };
    let path = first.to_string_lossy();
    if path.starts_with('-') {
        return Mode::Store;
    }
    if args.next().is_some() {
        eprintln!("tabula: too many arguments — usage: tabula [note.md]");
        std::process::exit(1);
    }
    Mode::File(PathBuf::from(first))
}

/// Every launch's state: a store launch opens on the store's passphrase prompt when the
/// store is sealed at rest (ticket 15, ADR-0004) — choosing a passphrase where none is
/// sealed yet, unlocking where one is — and the leaf that follows is blank. A file launch
/// opens its file at the caret with no prompt at all (ticket 05, ADR-0007): the store
/// stays sealed until one of its surfaces asks for it. The headless tooling runs skip the
/// prompt: a throwaway store under a throwaway passphrase, so the goldens and the scripted
/// runs stay exactly what they were. Either way the launch adopts the app config: the theme
/// it remembers is the one the surfaces open with (ticket 11).
fn init() -> State {
    let config = config_path();
    if rune::tooling::is_headless() {
        return State::open(&store_path(), TOOLING_PASSPHRASE).adopt_config(&config);
    }
    let pending_file = match mode_from_env() {
        Mode::Store => None,
        Mode::File(path) => Some(path),
    };
    State::launch(&store_path(), pending_file).adopt_config(&config)
}

/// The clean surface a path argument that will not read gets: the error on stderr, the path
/// named, and an exit — never a window, never a panic (ticket 06).
fn fail_to_open(path: &Path, e: &std::io::Error) -> ! {
    eprintln!("tabula: cannot open {}: {e}", path.display());
    std::process::exit(1)
}

fn store_path() -> PathBuf {
    if rune::tooling::is_headless() {
        // Headless tooling runs (`--snap`, `--scene`, `--script`) never touch the real store:
        // they open a throwaway database in the system temp dir, seeded by the scenes, so
        // goldens are deterministic and scripted runs are side-effect-free.
        std::env::temp_dir().join(format!("tabula-tooling-{}.db", std::process::id()))
    } else {
        let data = std::env::var_os("XDG_DATA_HOME").map(PathBuf::from).unwrap_or_else(|| {
            let home = std::env::var_os("HOME").expect("$HOME names the data home's fallback");
            PathBuf::from(home).join(".local/share")
        });
        data.join("tabula").join("notes.db")
    }
}

/// Where the app config lives (spec, Themes decision: a small app config under the XDG
/// config home — app configuration, not note data, so ADR-0001's single-store promise
/// holds). Headless tooling runs get a throwaway beside their throwaway store, so no golden
/// or scripted run ever reads or writes the real choice.
fn config_path() -> PathBuf {
    if rune::tooling::is_headless() {
        std::env::temp_dir().join(format!("tabula-tooling-{}.config", std::process::id()))
    } else {
        let config = std::env::var_os("XDG_CONFIG_HOME").map(PathBuf::from).unwrap_or_else(|| {
            let home = std::env::var_os("HOME").expect("$HOME names the config home's fallback");
            PathBuf::from(home).join(".config")
        });
        config.join("tabula").join("config")
    }
}

/// Focus mode's whole view: the note's blocks (the focused one's raw-source editor among
/// rendered ones), the status-line strip, the Outline pane beside the note while it is open,
/// and — while they are open — the Palette, the theme picker or the keymap overlay pinned over
/// them. Every colour on every surface comes from the state's theme's kit (tickets 08 and 11)
/// — the view names tokens, never colours, and the theme is data the picker swaps.
fn view(s: &State, cx: &mut Cx<State>) -> El {
    let kit = s.theme.kit();
    // The passphrase prompt is the whole surface while the store is locked (ticket 15):
    // nothing behind it is drawn, and nothing behind it is reachable.
    if let Some(lock) = &s.lock {
        return passphrase_surface(lock, &kit);
    }
    if let Some(n) = &s.all_notes {
        // The table folds under [`typography::TABLE_FOLD`] points of window width: the
        // surface fills the window, so its own laid-out width is the window's, read through
        // the framework's tracked layout read (the view re-runs when it crosses the fold).
        let narrow =
            cx.layout_with("all-notes", |rect| rect[2] < typography::TABLE_FOLD).unwrap_or(false);
        return all_notes_surface(n, &kit, narrow);
    }
    let source = s.source();

    let blocks = col()
        .key("blocks")
        // The note's measure (ticket 09): the widest line its prose runs, held with generous
        // gutters — the window centres it when it is wider, and shrinks it edge to edge when
        // it is narrower (`.shrink()` lets the measure give up its last points).
        .w(typography::MEASURE)
        .shrink()
        .px(typography::NOTE_MARGIN)
        .py(typography::NOTE_TOP)
        .gap(typography::BLOCK_GAP)
        .children(s.blocks.iter().enumerate().map(|(i, b)| {
            // Stable block keys: appending adds `block-N` after the rest, and earlier blocks
            // keep their keys and their memoized renders (the ticket's remount rule).
            let mut block = col().key(format!("block-{i}")).w_full();
            if i == s.focused {
                block = block.child(block_editor(s, &kit));
            } else {
                block = block
                    // Clicking a rendered block puts the cursor in it (the ticket): the
                    // click's height picks the source line, its width the byte inside it — a
                    // rendered line has no byte map of its own, so the byte is the line's
                    // character cell the click's fraction across the block lands in.
                    .on_drag(move |s: &mut State, d: &mut Drag, _: &mut Tx| {
                        if d.phase != Phase::Down {
                            return;
                        }
                        let content = &s.blocks[i].content;
                        let lines = content.lines().count().max(1);
                        let line = (((d.y / d.h.max(1.0)) * lines as f32).floor() as usize).min(lines - 1);
                        let mut at = 0;
                        let mut caret = content.len();
                        for (k, l) in content.lines().enumerate() {
                            if k == line {
                                let cells = l.chars().count().max(1);
                                let frac = (d.x / d.w.max(1.0)).clamp(0.0, 1.0);
                                let cell = (frac * cells as f32).round() as usize;
                                let byte = l
                                    .char_indices()
                                    .nth(cell.min(cells))
                                    .map_or(l.len(), |(b, _)| b);
                                caret = at + byte;
                                break;
                            }
                            at += l.len() + 1;
                        }
                        s.focus_block(i, caret);
                    })
                    // Every rendered block is its own memoized `Markdown` view (ADR-0002):
                    // unchanged blocks re-render from the parse cache and never remount, and
                    // every markdown element — prose, headings, tables, syntax-coloured code
                    // — takes its colours from the active theme's kit (ticket 08) and its
                    // type from the deliberate hierarchy (ticket 09).
                    .child(Markdown::new(&b.content).render(&typography::markdown_style(&kit)));
            }
            block
        }));

    // The note keeps whatever room the Outline pane leaves beside it: the pane is a fixed-width
    // side strip, and closed the note takes the window whole — the measure answers whatever
    // width is left (ticket 09's `.shrink()`).
    let note = col()
        .key("note")
        .grow(1.0)
        .h_full()
        .fill(kit.c.bg_base)
        .scroll(ScrollSpec { stick_bottom: false })
        // The measure centres in whatever room the window gives (ticket 09): wide windows
        // frame it with equal gutters, narrow ones take it edge to edge.
        .child(row().w_full().justify_center().child(blocks));

    let status = status_line(s, &kit, &source);

    // The body row is the one place the pane mounts: the note grows into whatever the pane
    // leaves, and a closed pane leaves the window whole.
    let body = row()
        .key("focus-body")
        .w_full()
        .grow(1.0)
        .min_h(0.0)
        .child(note)
        .children(s.outline.then(|| outline_pane(s, &kit)));

    let mut focus = col()
        .key("focus-mode")
        .w_full()
        .h_full()
        .fill(kit.c.bg_base)
        .child(body)
        .child(status);
    if let Some(p) = &s.palette {
        focus = focus.child(palette_overlay(p, &kit));
    }
    if let Some(p) = &s.theme_picker {
        focus = focus.child(theme_picker_overlay(p, s.theme, &kit));
    }
    if let Some(p) = &s.export_picker {
        focus = focus.child(export_picker_overlay(p, &source, &kit));
    }
    if s.overlay {
        focus = focus.child(keymap_overlay(&kit));
    }
    focus
}

/// The block holding the cursor: its raw markdown source in an editor. Enter at its end starts
/// a new block (or breaks a line inside a fence or a table in progress); Up and Down cross
/// into the neighboring blocks at the note's edges; `?` opens the keymap overlay instead of
/// typing. The caret and its selection take their colours from the theme's kit, as every
/// surface does, and the source edits in the family it renders in — the prose sans, or the
/// code mono inside a fenced construct (ticket 09).
fn block_editor(s: &State, kit: &Kit) -> El {
    text_input(&s.edit, typography::source_style(s.focused_is_fence()))
        .key("note-edit")
        .label("Note")
        .w_full()
        .caret(kit.c.text_base, kit.selection())
        .on_edit(|s: &mut State| &mut s.edit)
        // Enter at a block's end starts a new block (the ticket); mid-block it breaks the
        // block's own line. A field without `on_submit` would hand Return to the window's
        // default button instead.
        .on_submit(|s: &mut State, _| s.enter())
        // Every edit — typing, IME, undo, redo — leaves the buffer ahead of the store, the
        // focused block's content is the editor's text, and whatever a block-level undo had
        // ready to redo is no longer where the note is headed.
        .on_input_change(|s: &mut State, _| {
            s.sync_focused();
            s.dirty = true;
            s.redo.clear();
            // The next keystroke takes the in-place export's echo away (ticket 10): the
            // status line's word belongs to the write it answered, not to what follows.
            s.echo = None;
        })
        .on_input_key(|s: &mut State, ev: &KeyEvent, _tx: &mut Tx| {
            // `?` is the keymap's one plain key (spec, "Keymap"): it opens the keymap overlay
            // instead of typing, so the note never receives it.
            if let Key::Text(c) = &ev.key {
                if c.as_str() == "?" {
                    s.open_overlay();
                    return true;
                }
            }
            // Esc closes the Outline pane while it is open (spec, "Esc closes overlays"): the
            // editor would otherwise take the key to blur, and the pane is the surface it
            // should answer — the caret stays put, the pane goes away.
            if ev.key == Key::Escape && s.outline {
                s.outline = false;
                return true;
            }
            // Ctrl+Z and Ctrl+Y cross the boundary the focused block's own undo cannot: its
            // history undoes the block's typing first, and once it is empty the block-level
            // operations — split, merge, delete — are what the chord takes next, whole-note
            // snapshots undone and redone at the app level (the ticket's undo box).
            if ev.key == Key::Command('z') || ev.key == Key::Command('y') {
                let (undo_steps, redo_steps) = s.edit.history_len();
                let redo = ev.mods.shift || ev.key == Key::Command('y');
                if redo {
                    if redo_steps == 0 && s.redo_block_op() {
                        return true;
                    }
                } else if undo_steps == 0 && s.undo_block_op() {
                    return true;
                }
                return false;
            }
            // Backspace at a block's first byte reaches over the block boundary: an empty
            // block goes away, anything else merges with the block above, and no byte of
            // either is lost. A selection keeps Backspace for its own deletion.
            if ev.key == Key::Backspace
                && s.edit.anchor == s.edit.focus
                && s.edit.focus == 0
                && s.focused > 0
            {
                s.merge_with_block_above();
                return true;
            }
            // The arrows cross block boundaries at the note's edges: Up out of a block's first
            // line lands at the end of the block above, Down out of its last line at the start
            // of the block below. A selection keeps the arrows for its own motion.
            let caret = s.edit.anchor == s.edit.focus;
            let lines = s.edit.text.lines().count();
            let line = s.edit.line_of_byte(s.edit.focus);
            if !ev.mods.shift && caret && line == 0 && s.focused > 0 {
                if ev.key == Key::Up {
                    let end = s.blocks[s.focused - 1].content.len();
                    s.focus_block(s.focused - 1, end);
                    return true;
                }
            }
            if !ev.mods.shift && caret && line + 1 >= lines.max(1) && s.focused + 1 < s.blocks.len() {
                if ev.key == Key::Down {
                    s.focus_block(s.focused + 1, 0);
                    return true;
                }
            }
            false
        })
}

/// The status line (GLOSSARY): the note's title and save-state dot at the left end, the word
/// count and the `?` hint at the right, nothing else — except that a file note (GLOSSARY)
/// wears its `file` chip ahead of the title (ticket 10): mono, on a 1px line at the design's
/// one 3px radius besides key caps, no fill. The dot is bright while the buffer holds
/// keystrokes the store does not have, dim once they are written (spec, "Status line"); the
/// strip and everything in it carries the active theme's palette (ticket 08). After an
/// in-place export (ticket 10) the line echoes `in place · <path>` after the title, the
/// word on the accent and the path in the faintest ink, until the next keystroke takes it
/// away — the one place the write's answer is written.
fn status_line(s: &State, kit: &Kit, source: &str) -> El {
    let title = derive_title(source);
    let shown = if title.is_empty() { "untitled" } else { title.as_str() };
    let words = source.split_whitespace().count();

    // The title's element shrinks below its text's width and cuts with an ellipsis, so a long
    // title never pushes the word count off the window.
    let left = row()
        .key("status-left")
        .gap(8.0)
        .center_y()
        .shrink()
        .child(
            el()
                .key("save-dot")
                .w(8.0)
                .h(8.0)
                .radius(4.0)
                // The dot's brightness is the buffer's state — the theme's primary and
                // muted text are its two looks, never colours of their own.
                .fill(if s.dirty { kit.c.text_base } else { kit.c.text_muted }),
        )
        // The file note's chip (ticket 10): the one word that says which notes live in the
        // store and which are the user's own on disk (user story 9) — mono at the line's own
        // size, the theme's base ink, on a 1px border at the one 3px radius the design allows
        // besides key caps, no fill. A store note never shows it.
        .children(matches!(s.buffer, Buffer::File { .. }).then(|| {
            el()
                .key("file-chip")
                .label("file")
                .radius(3.0)
                .border(1.0, kit.c.border_base)
                .px(5.0)
                .center_y()
                .child(
                    text("file")
                        .key("file-chip-text")
                        .font(status_style())
                        .color(kit.c.text_base),
                )
        }))
        .child(
            text(shown)
                .key("status-title")
                .font(status_style())
                .color(kit.c.text_muted)
                .mr(12.0)
                .truncate(),
        )
        // The in-place export's echo (ticket 10): `in place · <path>`, the word on the accent
        // and the path in the faintest ink, mono like the rest of the line, gone on the next
        // keystroke.
        .children(s.echo.as_ref().map(|path| {
            row()
                .key("export-echo")
                .gap(6.0)
                .center_y()
                .shrink()
                .child(
                    text("in place")
                        .key("echo-in-place")
                        .font(status_style())
                        .color(kit.c.text_accent),
                )
                .child(
                    text(format!("· {}", path.display()))
                        .key("echo-path")
                        .font(status_style())
                        .color(kit.c.text_faint),
                )
        }));

    let right = row()
        .key("status-right")
        .gap(10.0)
        .center_y()
        .child(
            text(format!("{words} words"))
                .key("status-words")
                .font(status_style())
                .color(kit.c.text_muted),
        )
        .child(
            // The `?` hint presses like the key it names: it opens the keymap overlay.
            el()
                .key("keymap-hint")
                .role("button")
                .label("Open the keymap overlay")
                .radius(3.0)
                .border(1.0, kit.c.border_muted)
                .px(5.0)
                .center_y()
                .on_press(|s: &mut State| s.open_overlay())
                .child(text("?").font(status_style()).color(kit.c.text_muted)),
        );

    el()
        .key("status-line")
        .role("status")
        .w_full()
        .h(STATUS_LINE_HEIGHT)
        // The one strip of chrome sits on the design's surface: a step below the page.
        .fill(kit.c.bg_deep)
        .px(12.0)
        .justify_between()
        .center_y()
        .child(left)
        .child(right)
}

/// The Outline pane (GLOSSARY): the open note's heading tree as a side strip — each heading
/// indented one step per level, the one containing the cursor highlighted (the theme's hover
/// state, the same fill the Palette's chosen hit carries), and a click on any of them putting
/// the cursor in that heading's block. A note without headings keeps its quiet pane, never an
/// empty hole; the pane follows the note live, heading by heading as it is written.
fn outline_pane(s: &State, kit: &Kit) -> El {
    let entries = headings(&s.blocks);
    // The heading the cursor is in: the last one at or above the focused block. A cursor
    // before the note's first heading is in no section, and highlights nothing.
    let current = entries.iter().rposition(|(block, _)| *block <= s.focused);

    let rows = entries.iter().enumerate().map(|(i, (block, h))| {
        let (block, here) = (*block, current == Some(i));
        el()
            .key(format!("outline-row-{i}"))
            .role("option")
            .label(h.text.as_str())
            .w_full()
            // The level's indentation: one chosen step deeper than the level above.
            .px(12.0 + OUTLINE_INDENT * (h.level - 1) as f32)
            .py(4.0)
            .radius(0.0)
            .fill(if here { kit.c.hover } else { Color::TRANSPARENT })
            // Clicking a heading puts the cursor in its block, at its source's first byte.
            .on_press_tx(move |s: &mut State, _| s.focus_block(block, 0))
            .child(
                text(h.text.as_str())
                    .key(format!("outline-text-{i}"))
                    .font(status_style())
                    .color(if here { kit.c.text_base } else { kit.c.text_muted })
                    .truncate(),
            )
    });

    let list = if entries.is_empty() {
        col()
            .key("outline-rows")
            .role("listbox")
            .label("Outline")
            .pt(6.0)
            .child(text("no headings").font(status_style()).color(kit.c.text_muted))
    } else {
        col()
            .key("outline-rows")
            .role("listbox")
            .label("Outline")
            .grow(1.0)
            .min_h(0.0)
            .pt(6.0)
            .gap(2.0)
            .scroll(ScrollSpec { stick_bottom: false })
            .children(rows)
    };

    col()
        .key("outline")
        .role("complementary")
        .label("Outline")
        .w(OUTLINE_WIDTH)
        .h_full()
        // The side strip lifts one layer off the note's background, as the status line does.
        .fill(kit.c.layer_01)
        .px(12.0)
        .py(16.0)
        .child(text("outline").font(status_style()).color(kit.c.text_muted))
        .child(list)
}

/// The strip every overlay wears across its top (ticket 04): the mono label at its left —
/// the chord that opened the surface and the surface's name — the dismiss hint at its
/// right, and a 1px hairline rule under the strip. All five overlays share it, so the head
/// is one function, not five spellings.
fn overlay_head(kit: &Kit, key: &str, label: &str, hint: &str) -> El {
    row()
        .key(format!("{key}-head"))
        .w_full()
        .px(12.0)
        .py(6.0)
        .justify_between()
        .center_y()
        // The rule under the strip: the theme's quietest hairline.
        .border_sides([0.0, 0.0, 1.0, 0.0], kit.c.border_weak)
        .child(
            text(label)
                .key(format!("{key}-head-label"))
                .font(status_style())
                .color(kit.c.text_muted),
        )
        .child(
            text(hint)
                .key(format!("{key}-head-hint"))
                .font(status_style())
                .color(kit.c.text_muted),
        )
}

/// The strip every overlay wears across its bottom (ticket 04): the keys that drive the
/// surface at its left — or, for the export picker, the default file name — and a count or
/// legend at its right, both in the quietest ink. The rule above it is the last body row's
/// own hairline.
fn overlay_foot(kit: &Kit, key: &str, left: &str, left_key: &str, right: &str, right_key: &str) -> El {
    row()
        .key(format!("{key}-foot"))
        .w_full()
        .px(12.0)
        .py(6.0)
        .justify_between()
        .center_y()
        .child(
            text(left)
                .key(left_key)
                .font(status_style())
                .color(kit.c.text_faint),
        )
        .child(
            text(right)
                .key(right_key)
                .font(status_style())
                .color(kit.c.text_faint),
        )
}

/// The `?` overlay: the fixed keymap (spec, "Keymap"), listed verbatim from [`KEYMAP`] so the
/// overlay can never drift from what the app does — each row ruled, the strip's head naming
/// the toggle, its foot counting the chords (ticket 04). `?` toggles it, Esc closes it, and
/// while it is open no other chord acts.
fn keymap_overlay(kit: &Kit) -> El {
    let rows = KEYMAP.iter().enumerate().map(|(i, (chord, what))| {
        row()
            .key(format!("keymap-row-{i}"))
            .w_full()
            .px(12.0)
            .py(4.0)
            .gap(12.0)
            // Every row carries the hairline rule under it.
            .border_sides([0.0, 0.0, 1.0, 0.0], kit.c.border_weak)
            .child(
                text(*chord)
                    .key(format!("keymap-chord-{i}"))
                    .font(status_style())
                    .color(kit.c.text_base)
                    .min_w(64.0),
            )
            .child(
                text(*what)
                    .key(format!("keymap-what-{i}"))
                    .font(status_style())
                    .color(kit.c.text_muted),
            )
    });

    kit.elevate(
        col()
            .key("keymap-overlay")
            .role("dialog")
            .label("Keymap")
            .pin(Some(40.0), Some(36.0), Some(40.0), None)
            // The strip's one ground: the design's surface, fenced by its line (ticket 04).
            .fill(kit.c.bg_deep)
            .radius(0.0)
            .border(1.0, kit.c.border_base)
            .modal(true, |s: &mut State| s.close_overlay())
            .child(overlay_head(kit, "keymap", "? · keymap", "esc closes"))
            .child(col().key("keymap-rows").role("listbox").label("Keymap").children(rows))
            .child(overlay_foot(
                kit,
                "keymap",
                "? toggles",
                "keymap-foot-keys",
                &format!("{} chords", KEYMAP.len()),
                "keymap-foot-count",
            )),
        &kit.elevation.overlay,
    )
}

/// One passphrase field of the unlock prompt (ticket 06): the masked text in the mono at
/// the title's scale — [`typography::passphrase_style`]'s own 56-point line is the row's
/// height — with no box around it, its underline drawn by the caller as a hairline. The
/// framework's secure field stays (no undo, no copy, nothing to leak), and so does Esc's
/// behaviour from ticket 05: a prompt standing in front of a surface cancels back to the
/// file note, a launch's own prompt swallows the key. `inactive` is the first field once
/// `once more` stands in front of it: unfocused, out of the focus order, its mask dimmed.
fn unlock_field(
    key: &str,
    label: &str,
    edit: &TextEdit,
    inactive: bool,
    second: bool,
    kit: &Kit,
) -> El {
    let mut field = text_input(edit, typography::passphrase_style())
        .key(key)
        .label(label)
        .w_full()
        .single_line()
        .secure()
        .caret(kit.c.text_base, kit.selection())
        .on_edit(move |s: &mut State| {
            let lock = s.lock.as_mut().expect("the prompt is on screen");
            if second {
                lock.again.as_mut().expect("the second field is on screen")
            } else {
                &mut lock.field
            }
        })
        .on_input_key(|s: &mut State, ev: &KeyEvent, _: &mut Tx| {
            // Esc cancels a prompt a file note's store surface asked for (ticket 05): the
            // file keeps its place — buffer intact, its bytes on disk untouched — and the
            // caret returns to it. The launch's own prompt has nothing behind it to go
            // back to, so the key keeps its focus there, the passphrase a keypress away.
            if ev.key == Key::Escape && s.lock.as_ref().is_some_and(|l| l.then.is_some()) {
                s.lock = None;
                s.edit.focused = true;
                return true;
            }
            ev.key == Key::Escape
        })
        .on_submit(|s: &mut State, _| s.submit_passphrase());
    if inactive {
        field = field.color(kit.c.text_muted).disabled(true);
    }
    field
}

/// The launch's passphrase prompt (tickets 06 and 15, ADR-0004/0007/0010): the leaf itself,
/// not a card over it — no box, no border, nothing centred into a panel. The prompt sits on
/// the page ground in the note's own measure and gutter: a mono eyebrow naming the store's
/// state, the passphrase field where the note's title will sit underlined by a hairline, the
/// hint row under the hairline naming what Enter does, `once more` and its second field once
/// a first passphrase stands (ADR-0010), the refusal's one line in the warning ink when one
/// was refused, and the quiet foot at the screen's foot. No button anywhere in it — Enter is
/// the only key that acts — and every colour is the theme's own, as every surface's are.
fn passphrase_surface(l: &Lock, kit: &Kit) -> El {
    // The eyebrow names the store's state: the sealed store waiting to be opened, or the
    // first launch choosing the passphrase it will be sealed with.
    let eyebrow = if l.choosing { "tabula · first launch" } else { "tabula · sealed" };
    // The hint row: what the prompt wants at its left, the key that acts at its right —
    // which field's Enter it is, following the prompt's own state.
    let want = if l.choosing { "choose a passphrase" } else { "unlock the store" };
    let acts = if !l.choosing {
        "↵ unlock"
    } else if l.again.is_some() {
        "↵ seal the store"
    } else {
        "↵ next"
    };
    let hint = row()
        .key("unlock-hint-row")
        .w_full()
        .justify_between()
        .child(
            text(want)
                .key("unlock-hint")
                .font(status_style())
                .color(kit.c.text_muted),
        )
        .child(
            text(acts)
                .key("unlock-key")
                .font(status_style())
                .color(kit.c.text_muted),
        );

    // The first field, going quiet behind `once more` while the second is on screen, its
    // hairline under it — the field's only frame, the one line where a note's title rules.
    let first = col()
        .key("passphrase-first")
        .w_full()
        .child(unlock_field(
            "passphrase-field",
            "Passphrase",
            &l.field,
            l.again.is_some(),
            false,
            kit,
        ))
        .child(el().key("passphrase-hairline").w_full().h(1.0).fill(kit.c.border_base));

    // The leaf's text column: the eyebrow, then the field where the title will sit, and
    // under its hairline the refusal's one line (when a passphrase was refused) and the hint
    // row. `once more` takes the hint row under the second field's own hairline instead.
    let mut column = col()
        .key("unlock-leaf")
        .w(typography::MEASURE)
        .shrink()
        .px(typography::NOTE_MARGIN)
        .pt(typography::NOTE_TOP)
        .gap(18.0)
        .child(
            text(eyebrow)
                .key("unlock-eyebrow")
                .font(status_style())
                .color(kit.c.text_muted),
        )
        .child(first);
    if l.again.is_some() {
        // `once more` (ADR-0010): the first passphrase stands, the second confirms it — its
        // empty state saying what it wants — and Enter on it seals the store under them both.
        column = column
            .child(
                text("once more")
                    .key("unlock-once-more")
                    .font(status_style())
                    .color(kit.c.text_muted),
            )
            .child(
                col()
                    .key("passphrase-second")
                    .w_full()
                    .child(
                        unlock_field(
                            "passphrase-again",
                            "Passphrase, once more",
                            l.again.as_ref().expect("the second field is on screen"),
                            false,
                            true,
                            kit,
                        )
                        .placeholder("type it again", kit.c.text_muted)
                        .placeholder_font(status_style().italic()),
                    )
                    .child(
                        el()
                            .key("passphrase-again-hairline")
                            .w_full()
                            .h(1.0)
                            .fill(kit.c.border_base),
                    ),
            )
            .child(hint);
    } else {
        // The refusal's one line (ticket 06): the warning ink, directly under the hairline —
        // and the field keeps its place above it.
        column = column
            .children(l.refused.map(|why| {
                let message = match why {
                    Refusal::Wrong => "that passphrase does not open this store",
                    Refusal::Empty => "a passphrase is needed",
                    Refusal::Mismatch => "the two passphrases do not match",
                };
                text(message)
                    .key("passphrase-refused")
                    .font(status_style())
                    .color(kit.c.warning.fg)
            }))
            .child(hint);
    }

    // The quiet foot: the screen's last line, faint mono at both ends and nothing between —
    // and it says what the surface is, that no button is anywhere on it.
    let foot = row()
        .key("unlock-foot-row")
        .w_full()
        .h(STATUS_LINE_HEIGHT)
        .center_y()
        .justify_center()
        .child(
            row()
                .key("unlock-foot")
                .w(typography::MEASURE)
                .shrink()
                .px(typography::NOTE_MARGIN)
                .justify_between()
                .center_y()
                .child(
                    text("one field, then the leaf")
                        .key("unlock-foot-left")
                        .font(status_style())
                        .color(kit.c.text_faint),
                )
                .child(
                    text("no button")
                        .key("unlock-foot-right")
                        .font(status_style())
                        .color(kit.c.text_faint),
                ),
        );

    col()
        .key("unlock")
        .w_full()
        .h_full()
        .fill(kit.c.bg_base)
        .child(
            // The measure centres in whatever room the window gives (ticket 09), exactly as
            // the note's own column does: the prompt's left gutter is the note's.
            row()
                .key("unlock-page")
                .w_full()
                .grow(1.0)
                .justify_center()
                .child(column),
        )
        .child(foot)
}

/// Whether the Palette's query fuzzy-matches a command's name — the same looseness the fuzzy
/// finder gives notes, applied to one word: each of the query's characters appears in `name`,
/// in order, ignoring case. An empty query matches nothing, as it matches no note (ticket 07).
fn fuzzy_matches_command(query: &str, name: &str) -> bool {
    let mut rest = name.chars();
    'query: for q in query.chars() {
        for c in rest.by_ref() {
            if c.to_ascii_lowercase() == q.to_ascii_lowercase() {
                continue 'query;
            }
        }
        return false;
    }
    !query.is_empty()
}

/// The Palette (GLOSSARY): the strip every overlay wears (ticket 04) — a mono head
/// (`ctrl+p · palette` left, `esc` right) over a hairline, the query in the body, the command
/// rows (ticket 07's backup, ticket 08's delete after it) and the ranked hits under them each
/// ruled with the same hairline, the chosen row sitting on the design's elevated surface, and
/// a foot carrying the keys at its left — or, once backup has run, the result it wrote
/// (ticket 07) — and the count of what the query listed at its right. It is a modal — Esc
/// dismisses it, the note behind it is inert — and Enter runs the chosen row: a command, or a
/// hit's note. The delete verb's row turns into its own confirm (ticket 08) instead of
/// running at once: Enter again deletes, any other key cancels.
fn palette_overlay(p: &Palette, kit: &Kit) -> El {
    let query = text_input(&p.query, note_style())
        .key("palette-query")
        .label("Search notes")
        .w_full()
        .single_line()
        .caret(kit.c.text_base, kit.selection())
        .on_edit(|s: &mut State| {
            &mut s.palette.as_mut().expect("the query lives while the Palette is open").query
        })
        .on_input_change(|s: &mut State, _| s.refresh_palette())
        // Up and Down move the chosen hit, not the caret, in the single-line query — and
        // while the delete verb's confirm stands (ticket 08), Enter is the only key that
        // answers the question: every other key cancels the confirm in place, the store
        // byte-identical, Esc keeping the Palette's own dismissal on its way past.
        .on_input_key(|s: &mut State, ev: &KeyEvent, _tx: &mut Tx| {
            if s.palette.as_ref().is_some_and(|p| p.confirming_delete) {
                if ev.key == Key::Enter {
                    s.delete_open_note();
                } else {
                    s.cancel_delete_confirm();
                }
                return ev.key != Key::Escape;
            }
            match ev.key {
                Key::Up => {
                    s.move_palette_selection(-1);
                    true
                }
                Key::Down => {
                    s.move_palette_selection(1);
                    true
                }
                _ => false,
            }
        })
        .on_submit(|s: &mut State, _| s.open_selected());

    // The backup verb's own command row (ticket 07): pinned above the hits, chosen the moment
    // the query spells its name. Mono, led by the accent `›`, its name at the code size, a
    // right-hand hint saying what Enter does — and its own hairline under it is the one that
    // separates the command block from the first note row, leaving with the row when the
    // query stops matching.
    let backup_row = p.backup.then(|| {
        row()
            .key("palette-row-0")
            .role("option")
            .label(BACKUP_COMMAND)
            .w_full()
            .px(12.0)
            .py(6.0)
            .justify_between()
            .center_y()
            .radius(0.0)
            // The chosen row sits on the design's elevated surface — never an accent
            // (ticket 04).
            .fill(if p.selected == 0 { kit.c.layer_01 } else { Color::TRANSPARENT })
            // The hairline rule under it separates the command block from the first note
            // row (ticket 07).
            .border_sides([0.0, 0.0, 1.0, 0.0], kit.c.border_weak)
            .on_press_tx(move |s: &mut State, _| s.open_hit(0))
            .child(
                row()
                    .key("palette-command")
                    .center_y()
                    .gap(8.0)
                    .child(
                        // The accent `›`: the mark that says this row runs something
                        // (ticket 07), never a filled surface.
                        text("›")
                            .key("palette-command-mark")
                            .font(command_style())
                            .color(kit.c.text_accent),
                    )
                    .child(
                        text(BACKUP_COMMAND)
                            .key("palette-command-name")
                            .font(command_style())
                            .color(kit.c.text_base),
                    ),
            )
            .child(
                text("run")
                    .key("palette-command-hint")
                    .font(status_style())
                    .color(kit.c.text_faint),
            )
    });

    // The delete verb's own command row (ticket 08): listed after backup's, mono and
    // `!`-led — the one destructive verb's own mark — and while its confirm stands the row
    // is the question itself: `delete this note? no undo` with `↵ yes · esc keeps it` at
    // the right. No second overlay, no dialog — the same row, turned.
    let delete_row = p.delete.then(|| {
        // The delete verb's row follows the backup verb's (ticket 07), so it owns the index
        // after it — index 0 whenever backup's row is not on screen.
        let at = p.backup as usize;
        let (name, hint, hint_key) = if p.confirming_delete {
            (
                "delete this note? no undo",
                "\u{21b5} yes \u{b7} esc keeps it",
                "palette-delete-answer",
            )
        } else {
            (DELETE_COMMAND, "confirm", "palette-delete-hint")
        };
        row()
            .key(format!("palette-row-{at}"))
            .role("option")
            .label(name)
            .w_full()
            .px(12.0)
            .py(6.0)
            .justify_between()
            .center_y()
            .radius(0.0)
            // The chosen row sits on the design's elevated surface — never an accent
            // (ticket 04).
            .fill(if p.selected == at { kit.c.layer_01 } else { Color::TRANSPARENT })
            // The hairline rule under it separates the command block from the first note
            // row, as the backup verb's own rule does.
            .border_sides([0.0, 0.0, 1.0, 0.0], kit.c.border_weak)
            // A click stands the question as Enter does — and a click on the question
            // cancels it (ticket 08).
            .on_press_tx(|s: &mut State, _| s.press_delete_row())
            .child(
                row()
                    .key("palette-delete-command")
                    .center_y()
                    .gap(8.0)
                    .child(
                        // The `!` mark: the one destructive verb's own mark (ticket 08), the
                        // accent as ink, never a filled surface.
                        text("!")
                            .key("palette-delete-mark")
                            .font(command_style())
                            .color(kit.c.text_accent),
                    )
                    .child(
                        text(name)
                            .key("palette-delete-name")
                            .font(command_style())
                            .color(kit.c.text_base),
                    ),
            )
            .child(
                text(hint)
                    .key(hint_key)
                    .font(status_style())
                    .color(kit.c.text_faint),
            )
    });

    let rows = p.hits.iter().enumerate().map(|(i, hit)| {
        // The command rows own the top of the list (tickets 07 and 08); the hits keep their
        // keys under them.
        let row = i + p.backup as usize + p.delete as usize;
        let shown = if hit.title.is_empty() { "untitled" } else { hit.title.as_str() };
        el()
            .key(format!("palette-row-{row}"))
            .role("option")
            .label(shown)
            .w_full()
            .px(12.0)
            .py(6.0)
            .radius(0.0)
            // The chosen hit sits on the design's elevated surface — never an accent
            // (ticket 04).
            .fill(if p.selected == row { kit.c.layer_01 } else { Color::TRANSPARENT })
            // Every row carries the hairline rule under it (ticket 04).
            .border_sides([0.0, 0.0, 1.0, 0.0], kit.c.border_weak)
            .on_press_tx(move |s: &mut State, _| s.open_hit(row))
            .child(
                text(shown)
                    .font(note_style())
                    .color(if p.selected == row { kit.c.text_base } else { kit.c.text_muted }),
            )
    });

    let hint = if p.query.text.is_empty() { "type to search" } else { "no matches" };
    let results = if p.hits.is_empty() && !p.backup && !p.delete {
        col()
            .key("palette-results")
            .role("listbox")
            .child(
                // The empty body keeps the table's one rule, so the foot never loses the
                // line above it.
                row()
                    .key("palette-empty")
                    .w_full()
                    .px(12.0)
                    .py(6.0)
                    .border_sides([0.0, 0.0, 1.0, 0.0], kit.c.border_weak)
                    .child(text(hint).font(note_style()).color(kit.c.text_muted)),
            )
    } else {
        col()
            .key("palette-results")
            .role("listbox")
            .children(backup_row)
            .children(delete_row)
            .children(rows)
    };

    // The foot's count names what the query listed (tickets 07 and 08): the verbs' rows and
    // the notes under them, in the quietest ink, at the foot's right end — the legend
    // ticket 04 built.
    let notes = match p.hits.len() {
        1 => "1 note".to_owned(),
        n => format!("{n} notes"),
    };
    let verbs = p.backup as usize + p.delete as usize;
    let count = match verbs {
        0 => notes,
        1 => format!("1 verb · {notes}"),
        n => format!("{n} verbs · {notes}"),
    };

    // The foot's left end: the keys that drive the list — or, once the backup verb has run
    // (ticket 07), the result it wrote, `backup · written · <file>`, the word "written" in
    // the accent ink and the rest in the quietest, staying until the query changes.
    let foot = match &p.result {
        None => overlay_foot(
            kit,
            "palette",
            "↑↓ move · ↵ open",
            "palette-foot-keys",
            &count,
            "palette-foot-count",
        ),
        Some(file) => row()
            .key("palette-foot")
            .w_full()
            .px(12.0)
            .py(6.0)
            .justify_between()
            .center_y()
            .child(
                row()
                    .key("palette-foot-result")
                    .center_y()
                    .child(
                        text("backup · ")
                            .key("palette-foot-verb")
                            .font(status_style())
                            .color(kit.c.text_faint),
                    )
                    .child(
                        text("written")
                            .key("palette-foot-written")
                            .font(status_style())
                            .color(kit.c.text_accent),
                    )
                    .child(
                        text(format!(" · {file}"))
                            .key("palette-foot-file")
                            .font(status_style())
                            .color(kit.c.text_faint),
                    ),
            )
            .child(
                text(count)
                    .key("palette-foot-count")
                    .font(status_style())
                    .color(kit.c.text_faint),
            ),
    };

    kit.elevate(
        col()
            .key("palette")
            .role("dialog")
            .label("Palette")
            .pin(Some(40.0), Some(36.0), Some(40.0), None)
            // The strip's one ground: the design's surface, fenced by its line (ticket 04).
            .fill(kit.c.bg_deep)
            .radius(0.0)
            .border(1.0, kit.c.border_base)
            .modal(true, |s: &mut State| s.close_palette())
            .child(overlay_head(kit, "palette", "ctrl+p · palette", "esc"))
            .child(col().px(12.0).pt(8.0).pb(6.0).child(query))
            .child(results)
            .child(foot),
        &kit.elevation.overlay,
    )
}

/// The theme picker (ticket 11): the gallery's six dark themes wearing the strip every
/// overlay wears (ticket 04) — a mono head (`ctrl+t · theme`), each row ruled and carrying
/// the theme's name with its three role swatches as square chips at the right, the active
/// theme's row marked with the mono word `CURRENT` in the accent ink, the chosen row on the
/// design's elevated surface, and a foot whose legend names the chips. Up and Down move the
/// choice, Enter or a click applies the chosen theme at once (every surface re-themes the
/// same frame, and the app config remembers the choice for the next launch), and Esc closes
/// without changing anything. The overlay's own chrome carries the theme being left, exactly
/// as every surface does.
fn theme_picker_overlay(p: &ThemePicker, active: ThemeId, kit: &Kit) -> El {
    let rows = theme::ALL.iter().enumerate().map(|(i, id)| {
        let roles = id.roles();
        // The gallery row shows its palette the way the theme data spells it (ADR-0008): the
        // page ground, the ink and the accent as square 12-point chips, the name beside them.
        let swatch = |code: &str| rune::color::hex(code).unwrap_or(Color::TRANSPARENT);
        row()
            .key(format!("theme-row-{i}"))
            .role("option")
            .label(id.name())
            .w_full()
            .px(12.0)
            .py(6.0)
            .justify_between()
            .center_y()
            .radius(0.0)
            // The chosen row sits on the design's elevated surface — never an accent
            // (ticket 04).
            .fill(if i == p.selected { kit.c.layer_01 } else { Color::TRANSPARENT })
            // Every row carries the hairline rule under it (ticket 04).
            .border_sides([0.0, 0.0, 1.0, 0.0], kit.c.border_weak)
            .on_press_tx(move |s: &mut State, _| s.choose_theme_at(i))
            .child(
                text(id.name())
                    .key(format!("theme-name-{i}"))
                    .font(status_style())
                    .color(if i == p.selected { kit.c.text_base } else { kit.c.text_muted }),
            )
            .child(
                row()
                    .key(format!("theme-swatches-{i}"))
                    .gap(4.0)
                    .center_y()
                    .child(el().key(format!("theme-swatch-bg-{i}")).size(12.0, 12.0).radius(0.0).fill(swatch(roles.bg)))
                    .child(el().key(format!("theme-swatch-fg-{i}")).size(12.0, 12.0).radius(0.0).fill(swatch(roles.text)))
                    .child(
                        el()
                            .key(format!("theme-swatch-accent-{i}"))
                            .size(12.0, 12.0)
                            .radius(0.0)
                            .border(1.0, kit.c.border_muted)
                            .fill(swatch(roles.accent)),
                    )
                    // The active theme's row carries the mono CURRENT mark at its right —
                    // accent as ink, never a filled surface (ticket 04).
                    .children((i == active.position()).then(|| {
                        text("CURRENT")
                            .key(format!("theme-current-{i}"))
                            .font(status_style())
                            .color(kit.c.text_accent)
                            .ml(10.0)
                    })),
            )
    });

    kit.elevate(
        col()
            .key("theme-picker")
            .role("dialog")
            .label("Themes")
            .pin(Some(40.0), Some(36.0), Some(40.0), None)
            // The strip's one ground: the design's surface, fenced by its line (ticket 04).
            .fill(kit.c.bg_deep)
            .radius(0.0)
            .border(1.0, kit.c.border_base)
            .modal(true, |s: &mut State| s.close_theme_picker())
            .child(overlay_head(kit, "theme", "ctrl+t · theme", "esc"))
            .child(
                col()
                    .key("theme-rows")
                    .role("listbox")
                    .label("Themes")
                    .children(rows),
            )
            .child(overlay_foot(
                kit,
                "theme",
                "↑↓ move · ↵ apply",
                "theme-foot-keys",
                "ground · ink · accent",
                "theme-foot-legend",
            )),
        &kit.elevation.overlay,
    )
}

/// The export picker (tickets 12, 13 and 04): `Ctrl+E`'s two rows wearing the strip every
/// overlay wears — a mono head (`ctrl+e · export`), each row ruled with its name in prose and
/// one muted line under it saying what that kind is, the chosen row on the design's elevated
/// surface, and a foot naming the chosen kind's default file at its left and the note's size
/// and the write key at its right. Up and Down move the chosen kind, Enter or a click opens
/// that kind's save dialog, and Esc closes with nothing written.
fn export_picker_overlay(p: &ExportPicker, source: &str, kit: &Kit) -> El {
    let rows = EXPORT_KINDS.iter().enumerate().map(|(i, (name, what))| {
        col()
            .key(format!("export-row-{i}"))
            .role("option")
            .label(*name)
            .w_full()
            .px(12.0)
            .py(6.0)
            .gap(2.0)
            .radius(0.0)
            // The chosen row sits on the design's elevated surface — never an accent
            // (ticket 04).
            .fill(if i == p.selected { kit.c.layer_01 } else { Color::TRANSPARENT })
            // Every row carries the hairline rule under it (ticket 04).
            .border_sides([0.0, 0.0, 1.0, 0.0], kit.c.border_weak)
            .on_press_tx(move |s: &mut State, tx: &mut Tx| s.choose_export_at(i, tx))
            .child(
                text(*name)
                    .key(format!("export-name-{i}"))
                    .font(note_style())
                    .color(if i == p.selected { kit.c.text_base } else { kit.c.text_muted }),
            )
            .child(
                text(*what)
                    .key(format!("export-what-{i}"))
                    .font(note_style())
                    .color(kit.c.text_muted),
            )
    });

    // The foot names the chosen kind's default file — the same slugified title the save
    // dialog will offer — and says how much note is on its way to the write.
    let file = if p.selected == 0 { export::file_name(source) } else { export::pdf_file_name(source) };
    let words = source.split_whitespace().count();
    let kb = (source.len() + 1023) / 1024;
    let count = format!("{words} words · {kb} KB · ↵ write");

    kit.elevate(
        col()
            .key("export-picker")
            .role("dialog")
            .label("Export")
            .pin(Some(40.0), Some(36.0), Some(40.0), None)
            // The strip's one ground: the design's surface, fenced by its line (ticket 04).
            .fill(kit.c.bg_deep)
            .radius(0.0)
            .border(1.0, kit.c.border_base)
            .modal(true, |s: &mut State| s.close_export_picker())
            .child(overlay_head(kit, "export", "ctrl+e · export", "esc"))
            .child(
                col()
                    .key("export-rows")
                    .role("listbox")
                    .label("Exports")
                    .children(rows),
            )
            .child(overlay_foot(
                kit,
                "export",
                &file,
                "export-foot-file",
                &count,
                "export-foot-count",
            )),
        &kit.elevation.overlay,
    )
}

/// The All Notes table (GLOSSARY, ticket 09): the browsable corpus as a ruled table, not a
/// list you read — full-window over the note, on the design's surface (`bg_deep`) with the
/// strip every overlay wears (ticket 04): a mono head (`ctrl+o · all notes` left, `esc`
/// right) over a hairline, the query directly under it in the note's own type, left-aligned
/// at the table's text column past the rank gutter; a mono column header (`title` / `tags` /
/// `edited`) over another hairline; ruled rows, most recently edited first, each carrying
/// its two-digit rank in the outer margin, its title cut to one line, its `#tag`, and its
/// edited date — absolute (`12 Mar`) in a wide window, relative (`2 d ago`) under
/// [`typography::TABLE_FOLD`], where the tag folds inline after the title and the rank
/// gutter never folds; and a foot counting the notes at its left with recency's rule at its
/// right. The selected row fills the design's elevated surface, never an accent. It is a
/// modal: the filter holds the typing focus, `↓` moves the selection into the first row and
/// `↑↓` then move it, `↵` opens the selected note in Focus mode, typing re-filters from
/// any row, Esc returns to the note exactly as it was, and a click opens the row it landed
/// on.
fn all_notes_surface(n: &AllNotes, kit: &Kit, narrow: bool) -> El {
    let filter = text_input(&n.query, note_style())
        .key("notes-filter")
        .label("Filter notes")
        .w_full()
        .single_line()
        .caret(kit.c.text_base, kit.selection())
        .on_edit(|s: &mut State| {
            &mut s.all_notes.as_mut().expect("the filter lives while the table is open").query
        })
        // Typing narrows the rows live, every keystroke (the ticket's filter box), from any
        // row the selection has moved to.
        .on_input_change(|s: &mut State, _| s.refresh_all_notes())
        // Up and Down move the chosen row, not the caret, in the single-line filter.
        .on_input_key(|s: &mut State, ev: &KeyEvent, _tx: &mut Tx| match ev.key {
            Key::Up => {
                s.move_notes_selection(-1);
                true
            }
            Key::Down => {
                s.move_notes_selection(1);
                true
            }
            _ => false,
        })
        .on_submit(|s: &mut State, _| s.open_chosen_note());

    // The column header: mono uppercase in the quietest ink, laid out over the columns below
    // — the rank's lane empty, `title` over the title column, `tags` over the tags lane
    // (gone under the fold, where the tag rides inline), `edited` at the right gutter —
    // over a hairline of its own.
    let columns = row()
        .key("notes-columns")
        .w_full()
        .px(12.0)
        .py(4.0)
        .center_y()
        .border_sides([0.0, 0.0, 1.0, 0.0], kit.c.border_weak)
        .child(el().key("notes-col-rank").w(RANK_GUTTER))
        .child(
            text("TITLE")
                .key("notes-col-title")
                .font(status_style())
                .color(kit.c.text_faint),
        )
        .child(el().key("notes-col-fill").grow(1.0))
        .children((!narrow).then(|| {
            text("TAGS")
                .key("notes-col-tags")
                .font(status_style())
                .color(kit.c.text_faint)
                .w(TAGS_COLUMN)
        }))
        .child(
            row()
                .key("notes-col-edited-lane")
                .w(DATE_COLUMN)
                .justify_end()
                .child(
                    text("EDITED")
                        .key("notes-col-edited")
                        .font(status_style())
                        .color(kit.c.text_faint),
                ),
        );

    let rows = n.rows.iter().enumerate().map(|(i, listed)| {
        let shown = if listed.title.is_empty() { "untitled" } else { listed.title.as_str() };
        // The rank: the row's place in recency's order, two digits, always present.
        let rank = format!("{:02}", i + 1);
        // The edited date: the absolute short form in a wide window, the relative one under
        // the fold, where the table's room goes to the title.
        let edited = if narrow {
            relative_date(unix_now() - listed.updated_at)
        } else {
            short_date(listed.updated_at)
        };
        let mut list_row = row()
            .key(format!("notes-row-{i}"))
            .role("option")
            .label(shown)
            .w_full()
            .px(12.0)
            .py(8.0)
            .center_y()
            .radius(0.0)
            // The chosen row sits on the design's elevated surface — never an accent
            // (ticket 04).
            .fill(if i == n.selected { kit.c.layer_01 } else { Color::TRANSPARENT })
            // Every row carries the hairline rule under it (ticket 04).
            .border_sides([0.0, 0.0, 1.0, 0.0], kit.c.border_weak)
            .on_press_tx(move |s: &mut State, _| s.open_listed(i))
            // The rank in the outer margin, in its fixed narrow gutter.
            .child(
                text(rank)
                    .key(format!("notes-row-rank-{i}"))
                    .font(status_style())
                    .color(kit.c.text_faint)
                    .w(RANK_GUTTER),
            )
            // The title keeps the room it has, cut with an ellipsis, so a long one never
            // wraps the row to two lines.
            .child(
                text(shown)
                    .key(format!("notes-row-title-{i}"))
                    .font(note_style())
                    .color(kit.c.text_base)
                    .grow(1.0)
                    .shrink()
                    .mr(8.0)
                    .truncate(),
            );
        // The note's tags as `#tag`s: the tags column in a wide window, inline after the
        // title under the fold; a note with none shows no tags.
        let tags = listed
            .tags
            .split_whitespace()
            .map(|tag| format!("#{tag}"))
            .collect::<Vec<_>>()
            .join(" ");
        if !tags.is_empty() {
            let tag = text(tags)
                .key(format!("notes-row-tags-{i}"))
                .font(status_style())
                .color(kit.c.text_muted);
            list_row = list_row.child(if narrow { tag } else { tag.w(TAGS_COLUMN).truncate() });
        }
        // The edited date at the window's right gutter — the row's last cell, its lane
        // fixed in a wide window so the tags column holds one x on every row; natural
        // under the fold, where the relative form is the row's only date.
        let date = text(edited)
            .key(format!("notes-row-date-{i}"))
            .font(status_style())
            .color(kit.c.text_faint);
        list_row.child(if narrow {
            date
        } else {
            row()
                .key(format!("notes-row-edited-{i}"))
                .w(DATE_COLUMN)
                .justify_end()
                .child(date)
        })
    });

    let hint = if n.query.text.is_empty() { "no notes yet" } else { "no matches" };
    let listed = if n.rows.is_empty() {
        col()
            .key("notes-rows")
            .role("listbox")
            .label("All Notes")
            .grow(1.0)
            .min_h(0.0)
            .child(
                // The empty body keeps the table's one rule, so the foot never loses the
                // line above it.
                row()
                    .key("notes-empty")
                    .w_full()
                    .px(12.0)
                    .py(8.0)
                    .border_sides([0.0, 0.0, 1.0, 0.0], kit.c.border_weak)
                    .child(text(hint).font(note_style()).color(kit.c.text_muted)),
            )
    } else {
        col()
            .key("notes-rows")
            .role("listbox")
            .label("All Notes")
            .grow(1.0)
            .min_h(0.0)
            .scroll(ScrollSpec { stick_bottom: false })
            .children(rows)
    };

    // The foot's left end counts what the query listed; its right says the order's rule, so
    // a rank is never mistaken for importance.
    let count = match n.rows.len() {
        1 => "1 note".to_owned(),
        len => format!("{len} notes"),
    };

    // The filter line sits directly under the head strip, its text left-aligned at the
    // table's text column, past the rank gutter.
    let filter_line = col()
        .key("notes-filter-line")
        .w_full()
        .px(12.0)
        .pl(12.0 + RANK_GUTTER)
        .pt(8.0)
        .pb(6.0)
        .child(filter);

    col()
        .key("all-notes")
        .role("dialog")
        .label("All Notes")
        .w_full()
        .h_full()
        // The strip's one ground: the design's surface (ticket 04).
        .fill(kit.c.bg_deep)
        // The modal layer owns Esc (and a click outside, which a full-window surface never
        // gets): it is the one dismissal the note's own fields cannot swallow.
        .modal(true, |s: &mut State| s.close_all_notes())
        .child(overlay_head(kit, "notes", "ctrl+o · all notes", "esc"))
        .child(filter_line)
        .child(columns)
        .child(listed)
        .child(overlay_foot(
            kit,
            "notes",
            &count,
            "notes-foot-count",
            "rank is recency, not importance",
            "notes-foot-rule",
        ))
}

/// The autosave pump, run at the start of every frame: a change's first frame starts the
/// debounce, a wake lands the frame that writes it. A save dims the status line's save dot,
/// so the frame it lands in re-renders; a still-waiting one changes nothing the view reads.
fn poll(s: &mut State, now: f64, tx: &mut Tx) -> bool {
    if s.dirty && s.dirty_since.is_none() {
        s.dirty_since = Some(now);
    }
    match s.dirty_since {
        Some(since) if now - since >= AUTOSAVE_DEBOUNCE => {
            s.save();
            true
        }
        Some(since) => {
            tx.wake_at(since + AUTOSAVE_DEBOUNCE);
            false
        }
        None => false,
    }
}

/// Keys the focused field passed on: the Palette chord, the All Notes chord, the Outline pane's
/// toggle, the forced save, `?` while the overlay holds focus away from every field (its own
/// toggle), and Esc for a Palette, the Outline pane or a list that somehow outlived its own
/// modal dismissal. While a modal surface is the one thing on screen — the keymap overlay or
/// the All Notes list — no other chord acts until `?`/Esc closes it.
fn on_key(s: &mut State, ev: &KeyEvent, tx: &mut Tx) -> bool {
    // The passphrase prompt is the one surface while the store is locked (ticket 15): no
    // chord acts — the field holds focus and Enter is its submit, and there is nothing
    // else for a chord to open over it.
    if s.lock.is_some() {
        return false;
    }
    if s.overlay {
        return match &ev.key {
            Key::Text(t) if t.as_str() == "?" => {
                s.close_overlay();
                true
            }
            _ => false,
        };
    }
    // The All Notes list is the surface while it is open: the filter field below it holds
    // focus, Esc dismisses it, and no other chord acts (the Palette's and the list's
    // ctrl-chords included) until it is closed.
    if s.all_notes.is_some() {
        return match &ev.key {
            Key::Escape => {
                s.close_all_notes();
                true
            }
            _ => false,
        };
    }
    // The theme picker is the surface while it is open (ticket 11): the note's editor holds
    // no focus, so the arrows and Enter arrive here — Up and Down move the chosen theme, Enter
    // applies it at once, Esc closes without changing anything (the modal's own dismissal
    // runs the same close), and no other chord acts until it is closed.
    if s.theme_picker.is_some() {
        return match &ev.key {
            Key::Up => {
                s.move_theme_selection(-1);
                true
            }
            Key::Down => {
                s.move_theme_selection(1);
                true
            }
            Key::Enter => {
                let i = s.theme_picker.as_ref().expect("the picker just held the choice").selected;
                s.choose_theme_at(i);
                true
            }
            Key::Escape => {
                s.close_theme_picker();
                true
            }
            _ => false,
        };
    }
    // The export picker is the surface while it is open (ticket 13): the note's editor
    // holds no focus, so the arrows and Enter arrive here — Up and Down move the chosen
    // kind, Enter opens that kind's save dialog, Esc closes without writing anything, and
    // no other chord acts until it is closed.
    if s.export_picker.is_some() {
        return match &ev.key {
            Key::Up => {
                s.move_export_selection(-1);
                true
            }
            Key::Down => {
                s.move_export_selection(1);
                true
            }
            Key::Enter => {
                let i = s.export_picker.as_ref().expect("the picker just held the choice").selected;
                s.choose_export_at(i, tx);
                true
            }
            Key::Escape => {
                s.close_export_picker();
                true
            }
            _ => false,
        };
    }
    match &ev.key {
        Key::Command('p') => {
            s.open_palette();
            true
        }
        Key::Command('o') if ev.mods.shift => {
            s.outline = !s.outline;
            true
        }
        Key::Command('o') => {
            s.open_all_notes();
            true
        }
        Key::Command('n') => {
            s.new_note();
            true
        }
        Key::Command('t') => {
            s.open_theme_picker();
            true
        }
        Key::Command('e') => {
            s.open_export_picker();
            true
        }
        Key::Command('s') => {
            s.save();
            true
        }
        Key::Text(t) if t.as_str() == "?" => {
            s.open_overlay();
            true
        }
        Key::Escape if s.palette.is_some() => {
            s.close_palette();
            true
        }
        Key::Escape if s.outline => {
            s.outline = false;
            true
        }
        _ => false,
    }
}

/// The mixed note the inline-render scenes show: every construct the ticket names, one note.
const MIXED_NOTE: &str = "\
# harbor lights

ships after dark keep their own weather.

- [ ] chart the pier
- [x] warm the lantern

| port | notes |
| ---- | ----- |
| pier | lanterns |
| quay | fog |

```rust
fn main() {
    println!(\"harbor\");
}
```

> the tide keeps its own list.

---
";

/// The nested note the Outline scenes show: four headings across three levels, prose, a task
/// list and more prose between them.
const OUTLINE_NOTE: &str = "\
# harbor lights

ships after dark keep their own weather.

## the pier

- [ ] chart the pier

### lantern check

warm the lantern.

## the quay

fog.
";

/// Named states for `--snap` goldens: the inline-render surfaces as the tooling renders them.
/// Headless runs open a throwaway store, so no scene touches a real note.
const SCENES: &[(&str, fn(&mut State))] = &[
    ("typed", |s| {
        s.load_source("# wax tablets\n\nwipe, write, wipe.\n");
    }),
    ("inline", |s| {
        // The mixed note with the cursor mid-note: the paragraph under the cursor shows its
        // raw source, everything else renders formatted.
        s.load_source(MIXED_NOTE);
        let at = s.blocks[1].content.len();
        s.focus_block(1, at);
    }),
    ("palette", |s| {
        // A fixed clock keeps the seeded recency deterministic.
        let now = 1_700_000_000.0;
        s.store
            .save_note("---\ntitle: wax tablets\ntags: [capture]\n---\n\nwipe, write, wipe.\n", now)
            .expect("the seeded note saves");
        s.store
            .save_note("# harbor lights\n\nships after dark.\n", now + 60.0)
            .expect("the seeded note saves");
        s.store
            .save_note("an old note about wax seals, from before the tablets\n", now - 86_400.0)
            .expect("the seeded note saves");
        s.open_palette();
        {
            let p = s.palette.as_mut().expect("the Palette just opened");
            p.query.replace_text("wax");
        }
        s.refresh_palette();
    }),
    // The status line's three looks. `--at 0.4` keeps the dirty scenes inside the 0.5 s
    // autosave debounce, so the dot is still bright when the frame is taken.
    ("status-dirty", |s| {
        s.load_source("# wax tablets\n\nwipe, write, wipe.\n");
        s.dirty = true;
        s.dirty_since = None;
    }),
    ("status-flushed", |s| {
        s.load_source("# wax tablets\n\nwipe, write, wipe.\n");
        s.save();
    }),
    ("status-long-title", |s| {
        s.load_source(
            "a note whose first line runs on and on far past the width of the window, longer than the status line has any room for, so the title has to be cut\n\nbody\n",
        );
        s.dirty = true;
        s.dirty_since = None;
    }),
    ("keymap", |s| {
        s.load_source("# wax tablets\n\nwipe, write, wipe.\n");
        s.open_overlay();
    }),
    // Ticket 05's edit-anywhere surfaces: the cursor mid-note inside each heavy construct.
    ("midnote-table", |s| {
        // The GFM table's raw source under the cursor, mid-note.
        s.load_source(MIXED_NOTE);
        s.focus_block(3, 0);
    }),
    ("midnote-fence", |s| {
        // The code fence's raw source under the cursor, mid-note.
        s.load_source(MIXED_NOTE);
        s.focus_block(4, 0);
    }),
    ("midnote-merged", |s| {
        // What Backspace at the task list's first byte leaves: the paragraph above and the
        // list merged into one block's source, two constructs under one cursor.
        s.load_source(MIXED_NOTE);
        s.focus_block(2, 0);
        s.merge_with_block_above();
    }),
    ("midnote-empty", |s| {
        // An empty block between content, holding the cursor: the blank seam inline render
        // edits inside.
        s.load_source("para one\n\npara two\n");
        s.blocks.insert(1, Block { content: String::new(), tail: "\n\n".into() });
        s.focus_block(1, 0);
    }),
    // Ticket 07's All Notes surfaces: the full-window list, unfiltered and filtered. Seeded
    // at clocks relative to now, so the rows' relative dates hold however much later the
    // golden runs.
    ("all-notes", |s| {
        let now = unix_now();
        s.store
            .save_note("---\ntitle: wax tablets\ntags: [capture, quick]\n---\n\nwipe, write, wipe.\n", now - 2.0 * 86_400.0)
            .expect("the seeded note saves");
        s.store
            .save_note("# harbor lights\n\nships after dark keep their own weather.\n", now)
            .expect("the seeded note saves");
        s.store
            .save_note("an old note about wax seals, from before the tablets\n", now - 3.0 * 3_600.0)
            .expect("the seeded note saves");
        s.load_source("# the note in hand\n\nstill open behind the list.\n");
        s.open_all_notes();
    }),
    ("all-notes-filtered", |s| {
        let now = unix_now();
        s.store
            .save_note("---\ntitle: wax tablets\ntags: [capture, quick]\n---\n\nwipe, write, wipe.\n", now - 2.0 * 86_400.0)
            .expect("the seeded note saves");
        s.store
            .save_note("# harbor lights\n\nships after dark keep their own weather.\n", now)
            .expect("the seeded note saves");
        s.store
            .save_note("an old note about wax seals, from before the tablets\n", now - 3.0 * 3_600.0)
            .expect("the seeded note saves");
        s.load_source("# the note in hand\n\nstill open behind the list.\n");
        s.open_all_notes();
        {
            let n = s.all_notes.as_mut().expect("the list just opened");
            n.query.replace_text("wax");
        }
        s.refresh_all_notes();
    }),
    // Ticket 10's Outline surfaces: the pane over a nested multi-heading note, the cursor in
    // the pier's list so "## the pier" is the highlighted row, and the pane over a note with
    // no headings at all.
    ("outline", |s| {
        s.load_source(OUTLINE_NOTE);
        s.outline = true;
        s.focus_block(3, 0); // the pier's task list: the pane highlights the section it sits in
    }),
    ("outline-empty", |s| {
        s.load_source("ships after dark keep their own weather.\n");
        s.outline = true;
    }),
    // Ticket 11's gallery goldens: the mixed note — every construct one surface holds — under
    // each of the six dark themes, the cursor mid-note as the inline scene leaves it. One
    // representative surface (the ticket's box), six palettes.
    ("theme-gruvbox", |s| gallery_scene(s, ThemeId::Gruvbox)),
    ("theme-catppuccin-mocha", |s| gallery_scene(s, ThemeId::CatppuccinMocha)),
    ("theme-nord", |s| gallery_scene(s, ThemeId::Nord)),
    ("theme-tokyo-night", |s| gallery_scene(s, ThemeId::TokyoNight)),
    ("theme-dracula", |s| gallery_scene(s, ThemeId::Dracula)),
    ("theme-rose-pine", |s| gallery_scene(s, ThemeId::RosePine)),
    // The picker itself, the one new surface of the ticket: the gallery over the gruvbox note,
    // the active theme's row chosen.
    ("theme-picker", |s| {
        gallery_scene(s, ThemeId::Gruvbox);
        s.open_theme_picker();
    }),
    // Tickets 15 and 06's surfaces, the prompt drawn as the leaf: the launch prompt as it
    // appears unlocking a sealed store; the refusal under the hairline once a passphrase was
    // wrong; the first launch choosing its passphrase; and `once more` (ADR-0010), the second
    // field after the first Enter. Pinned by hand — a scene's state is the unlocked one, so
    // the prompt is put on it.
    ("unlock", |s| {
        s.lock = Some(Lock {
            field: lock_field(),
            again: None,
            choosing: false,
            refused: None,
            then: None,
        });
    }),
    ("unlock-refused", |s| {
        let mut field = lock_field();
        field.replace_text("wax and lan");
        s.lock = Some(Lock {
            field,
            again: None,
            choosing: false,
            refused: Some(Refusal::Wrong),
            then: None,
        });
    }),
    ("unlock-first", |s| {
        s.lock = Some(Lock {
            field: lock_field(),
            again: None,
            choosing: true,
            refused: None,
            then: None,
        });
    }),
    ("unlock-once-more", |s| {
        let mut field = lock_field();
        field.replace_text("wax and lanterns");
        field.focused = false;
        s.lock = Some(Lock {
            field,
            again: Some(lock_field()),
            choosing: true,
            refused: None,
            then: None,
        });
    }),
];

/// One gallery scene's body: the mixed note under theme `id`, the cursor mid-note as the
/// inline scene leaves it — the representative surface each theme's golden renders.
fn gallery_scene(s: &mut State, id: ThemeId) {
    s.theme = id;
    s.load_source(MIXED_NOTE);
    s.focus_block(1, s.blocks[1].content.len());
}

fn main() {
    // A path argument that will not read is answered here, before any window exists: the
    // error on stderr, the path named, a nonzero exit — a clean error, never a crash
    // (ticket 06). `init` re-reads the file once the windowed run starts; this check is the
    // one a displayless command line gets.
    if let Mode::File(path) = mode_from_env() {
        if let Err(e) = std::fs::read_to_string(&path) {
            fail_to_open(&path, &e);
        }
    }
    let spec = AppSpec::<State> {
        scenes: SCENES,
        poll: Some(poll),
        on_key: Some(on_key),
        // The typography ticket's chosen window (ticket 09): a default wide enough to frame
        // the measure, a minimum that keeps the surfaces whole, and the app's own embedded
        // faces behind the named sans and mono slots.
        min_size: Some(typography::MIN_WINDOW),
        fonts: typography::FONT_FILES,
        families: typography::FAMILIES,
        ..AppSpec::new("tabula", typography::WINDOW, init, view)
    };
    rune::App::new(spec)
        // Closing the window flushes the note (spec, "Autosave"); the state's own Drop does
        // the same when the app quits.
        .on_close(|s: &mut State, _| s.save())
        .run();
}

#[cfg(test)]
mod tests {
    use super::*;
    use rune::{Env, FileDialogKind, Ime, Mods, Runtime};
    use tempfile::TempDir;

    /// The passphrase every test store here is sealed with (ADR-0004).
    const PASSPHRASE: &str = "wax and lanterns";

    /// The full app over `state` at `size`, driven through the app's own text system — the
    /// same faces and family slots the windowed run and the headless tooling render with
    /// (ticket 09), so what the tests assert is what the window shows. Never a mock (spec,
    /// "Testing Decisions"): real state, real store, the real view.
    fn rt_with(state: State, size: (f32, f32)) -> Runtime<State> {
        let mut rt = Runtime::with_text(
            state,
            view,
            size,
            Env { system_dark: true, scale: 1.0 },
            typography::text_system(),
        );
        rt.poll = Some(poll);
        rt.on_key = Some(on_key);
        rt.frame(0.0);
        rt
    }

    /// The full app over a real SQLite database in a fresh temp directory at the window the
    /// app opens — the same shape the XDG data home gives the real app.
    fn rt_over(dir: &TempDir) -> Runtime<State> {
        rt_with(State::open(&dir.path().join("notes.db"), PASSPHRASE), typography::WINDOW)
    }

    /// The element keyed `key`, as the last frame presented it.
    fn element(rt: &Runtime<State>, key: &str) -> rune::ElementInfo {
        rt.elements()
            .into_iter()
            .find(|e| e.key.as_deref() == Some(key))
            .unwrap_or_else(|| panic!("{key} is on screen"))
    }

    /// The row the All Notes table has selected, by its key's index (ticket 09): the
    /// `notes-row-N` whose fill is the design's elevated surface — the one ↵ opens.
    fn selected_row(rt: &Runtime<State>) -> Option<usize> {
        let chosen = rt.state.theme.kit().c.layer_01;
        rt.elements()
            .into_iter()
            .filter_map(|e| {
                let key = e.key.as_deref()?;
                let index = key.strip_prefix("notes-row-")?;
                (e.fill == chosen && index.chars().all(|c| c.is_ascii_digit()))
                    .then(|| index.parse().ok())
                    .flatten()
            })
            .max()
    }

    /// What the focused block's editor shows: the block's raw markdown source.
    fn note_text(rt: &Runtime<State>) -> String {
        element(rt, "note-edit").text.unwrap_or_default()
    }

    /// The theme's hover token as the runtime's blend mode resolves it. The kit's translucent
    /// tokens are authored for sRGB blending; a window (and the headless Runtime, by default)
    /// that blends in linear light re-solves their alpha over the theme's background — the
    /// same `for_blend` the kit itself runs under, so the expected fill is exactly the one on
    /// screen (rune-core `theme.rs`, "Tokens resolve for the blend mode of the window").
    fn blended_hover(rt: &Runtime<State>) -> rune::Color {
        rune::theme::with_blend(rt.srgb_blend(), || rt.state.theme.kit().c.hover)
    }

    /// Whether some element on screen has role `role` and shows `text`.
    fn shows(rt: &Runtime<State>, role: &str, text: &str) -> bool {
        rt.elements().into_iter().any(|e| e.role == role && e.text.as_deref() == Some(text))
    }

    /// The element with role `role` that shows `text`, as the last frame presented it — the
    /// way rendered markdown blocks (keyless, role-named) are inspected.
    fn info_of(rt: &Runtime<State>, role: &str, text: &str) -> rune::ElementInfo {
        rt.elements()
            .into_iter()
            .find(|e| e.role == role && e.text.as_deref() == Some(text))
            .unwrap_or_else(|| panic!("a {role} showing {text:?} is on screen"))
    }

    /// Types `s` into the focused field, Return included, then commits the frame.
    fn type_keys(rt: &mut Runtime<State>, s: &str) {
        for ch in s.chars() {
            let key = if ch == '\n' { Key::Enter } else { Key::Text(ch.to_string()) };
            rt.key(KeyEvent { key, mods: Mods::default() });
        }
        rt.frame(1.0 / 60.0);
    }

    /// Presses a Ctrl chord (`c`) and commits the frame.
    fn cmd(rt: &mut Runtime<State>, c: char) {
        rt.key(KeyEvent { key: Key::Command(c), mods: Mods::default() });
        rt.frame(1.0 / 60.0);
    }

    /// Presses one key and commits the frame.
    fn press(rt: &mut Runtime<State>, key: Key) {
        rt.key(KeyEvent { key, mods: Mods::default() });
        rt.frame(1.0 / 60.0);
    }

    /// Every launch opens Focus mode: a blank note surface above the status-line strip, both
    /// findable by key, laid out across the window.
    #[test]
    fn a_fresh_launch_renders_focus_mode() {
        let rt = rt_over(&TempDir::new().unwrap());
        let (w, h) = typography::WINDOW;

        let (_, status_y) = rt.find("status-line").expect("the status line is findable by key");
        let status = rt.presented("status-line").expect("the status line is presented").0;
        assert_eq!(status, [0.0, h - STATUS_LINE_HEIGHT, w, STATUS_LINE_HEIGHT]);
        assert!(status_y > h - STATUS_LINE_HEIGHT, "the status line sits at the bottom");

        let note = rt.presented("note").expect("the note surface is presented").0;
        assert_eq!(note, [0.0, 0.0, w, h - STATUS_LINE_HEIGHT], "the note surface fills everything above the status line");
        assert_eq!(note_text(&rt), "", "and the note it holds is blank");
    }

    /// Typing by keys and by IME enters the note, and undo and redo work over both.
    #[test]
    fn typing_by_keys_and_ime_enters_the_note_with_undo_and_redo() {
        let mut rt = rt_over(&TempDir::new().unwrap());

        type_keys(&mut rt, "hello");
        rt.ime(Ime::Preedit(" wor".into(), Some((4, 4)), Vec::new()));
        rt.ime(Ime::Commit(" world".into()));
        rt.frame(1.0 / 60.0);
        assert_eq!(note_text(&rt), "hello world", "keys and the IME's commit both enter the note");

        cmd(&mut rt, 'z');
        assert_ne!(note_text(&rt), "hello world", "undo takes the last edit back");
        rt.key(KeyEvent { key: Key::Command('z'), mods: Mods { shift: true, ..Mods::default() } });
        rt.frame(1.0 / 60.0);
        assert_eq!(note_text(&rt), "hello world", "redo restores it");
    }

    /// Autosave writes the note once typing stills; Ctrl+S writes it now.
    #[test]
    fn autosave_writes_after_typing_stillness_and_ctrl_s_forces_a_write() {
        let dir = TempDir::new().unwrap();
        let saved = || Store::open(dir.path().join("notes.db"), PASSPHRASE).unwrap();

        let mut rt = rt_over(&dir);
        type_keys(&mut rt, "first thought");
        rt.frame(0.2);
        assert_eq!(saved().note_count().unwrap(), 0, "before the debounce, nothing is written");

        rt.frame(AUTOSAVE_DEBOUNCE + 0.1);
        let hits = saved().search("first", 10, unix_now()).expect("search runs");
        assert_eq!(hits.len(), 1, "the debounced write landed");
        assert_eq!(saved().note_source(hits[0].id).unwrap(), "first thought");

        type_keys(&mut rt, " more");
        rt.frame(0.1); // well under the debounce
        cmd(&mut rt, 's');
        assert_eq!(saved().note_source(hits[0].id).unwrap(), "first thought more", "Ctrl+S writes at once");
        assert_eq!(saved().note_count().unwrap(), 1, "the forced write updates the note in place");
    }

    /// Ending the session flushes whatever the debounce hadn't written yet.
    #[test]
    fn ending_the_session_flushes_the_unsaved_note() {
        let dir = TempDir::new().unwrap();

        let mut rt = rt_over(&dir);
        type_keys(&mut rt, "held to the end");
        rt.frame(0.1); // the debounce has not passed
        assert_eq!(Store::open(dir.path().join("notes.db"), PASSPHRASE).unwrap().note_count().unwrap(), 0);

        drop(rt); // the session ends: the app state, store in hand, goes down
        let hits = Store::open(dir.path().join("notes.db"), PASSPHRASE)
            .unwrap()
            .search("held", 10, unix_now())
            .expect("search runs");
        assert_eq!(hits.len(), 1, "the note was flushed on the way out");
        assert_eq!(
            Store::open(dir.path().join("notes.db"), PASSPHRASE).unwrap().note_source(hits[0].id).unwrap(),
            "held to the end"
        );
    }

    /// The full loop: type a note, end the session, start fresh, find it in the Palette, open
    /// it — inline render shows the first block's raw source under the cursor, the rest
    /// formatted.
    #[test]
    fn a_fresh_session_finds_and_reopens_the_note_whole() {
        let dir = TempDir::new().unwrap();
        let source = "# wax tablets\n\nwipe, write, wipe.\n";

        let mut first = rt_over(&dir);
        type_keys(&mut first, source);
        drop(first); // the session ends

        let mut rt = rt_over(&dir); // a fresh launch opens a blank note
        assert_eq!(note_text(&rt), "", "the fresh note is blank");

        cmd(&mut rt, 'p');
        element(&rt, "palette");
        type_keys(&mut rt, "wax");
        assert_eq!(
            element(&rt, "palette-row-0").label.as_deref(),
            Some("wax tablets"),
            "the Palette lists the note by the title derived from its first line"
        );

        rt.key(KeyEvent { key: Key::Enter, mods: Mods::default() });
        rt.frame(1.0 / 60.0);
        assert!(rt.find("palette").is_none(), "Enter opens the chosen note and the Palette closes");
        assert_eq!(note_text(&rt), "# wax tablets", "the reopened note's first block shows its raw source");
        assert!(
            shows(&rt, "text", "wipe, write, wipe."),
            "the second block renders formatted"
        );
    }

    /// Esc closes the Palette with nothing opened, and the note in progress is untouched.
    #[test]
    fn esc_closes_the_palette_without_opening_anything() {
        let mut rt = rt_over(&TempDir::new().unwrap());
        type_keys(&mut rt, "a note in progress");

        cmd(&mut rt, 'p');
        type_keys(&mut rt, "note");
        rt.key(KeyEvent { key: Key::Escape, mods: Mods::default() });
        rt.frame(1.0 / 60.0);
        assert!(rt.find("palette").is_none(), "Esc closes the Palette");
        assert_eq!(note_text(&rt), "a note in progress", "the note in progress is untouched");
    }

    /// Up and Down move the Palette's chosen hit; a click opens the hit it landed on.
    #[test]
    fn the_palette_moves_by_arrows_and_opens_by_click() {
        let dir = TempDir::new().unwrap();
        // Two notes seeded straight into the store at fixed clocks: the exact-title match ranks
        // over the body match however new it is, so the hit order is deterministic.
        let seed = Store::open(dir.path().join("notes.db"), PASSPHRASE).unwrap();
        seed.save_note("# wax\n", 1_700_000_000.0).unwrap();
        seed.save_note("prose prose wax prose\n", 1_700_000_001.0).unwrap();
        drop(seed);

        let mut rt = rt_over(&dir);
        cmd(&mut rt, 'p');
        type_keys(&mut rt, "wax");
        assert_eq!(element(&rt, "palette-row-0").label.as_deref(), Some("wax"), "the title match ranks first");
        assert!(rt.find("palette-row-1").is_some(), "two hits are listed");

        rt.key(KeyEvent { key: Key::Down, mods: Mods::default() });
        for _ in 0..30 { rt.frame(1.0 / 60.0); } // the selection's fill color settles
        let chosen = rt.state.theme.kit().c.layer_01;
        assert_eq!(element(&rt, "palette-row-1").fill, chosen, "Down moved the choice to the second hit, on the design's elevated surface");
        assert_ne!(element(&rt, "palette-row-0").fill, chosen, "and off the first");

        let (x, y) = rt.find("palette-row-0").expect("the first hit is findable");
        rt.pointer_down(x, y);
        rt.pointer_up(x, y);
        rt.frame(1.0 / 60.0);
        assert!(rt.find("palette").is_none(), "the click opened the note and closed the Palette");
        assert_eq!(note_text(&rt), "# wax", "the clicked hit's note is the one open");
    }

    /// Ticket 07's command row: while the query fuzzy-matches "backup", the backup verb pins
    /// one command row above the hits — mono, `›`-led, `run` at its right — and only while it
    /// matches — with the keyboard's choice starting on it, so Enter runs the command and its
    /// foot writes the file it wrote, the Palette staying open to say so.
    #[test]
    fn the_backup_row_pins_above_the_hits_while_the_query_matches_its_name() {
        let dir = TempDir::new().unwrap();
        // Two notes seeded straight into the store at fixed clocks: one spells the command's
        // name in its own body, so "back" lists it as a hit under the command's row.
        let seed = Store::open(dir.path().join("notes.db"), PASSPHRASE).unwrap();
        seed.save_note("the backup ritual\n", 1_700_000_000.0).unwrap();
        seed.save_note("# wax tablets\n", 1_700_000_001.0).unwrap();
        drop(seed);

        let mut rt = rt_over(&dir);
        cmd(&mut rt, 'p');
        type_keys(&mut rt, "back");
        // The command row: exactly one, at the top, its text the verb, its hint what Enter
        // does — mono, `›`-led, the mark on the accent.
        assert_eq!(
            element(&rt, "palette-row-0").label.as_deref(),
            Some("backup"),
            "a query that fuzzy-matches the verb's name pins its row above the hits"
        );
        assert_eq!(
            rt.elements().into_iter().filter(|e| e.label.as_deref() == Some("backup")).count(),
            1,
            "exactly one command row is on screen"
        );
        assert_eq!(
            element(&rt, "palette-command-name").text.as_deref(),
            Some("backup"),
            "the row's text is the verb's name"
        );
        assert_eq!(
            element(&rt, "palette-command-mark").text.as_deref(),
            Some("›"),
            "the row is led by the mark"
        );
        assert_eq!(
            element(&rt, "palette-command-mark").text_color,
            Some(rt.state.theme.kit().c.text_accent),
            "the mark carries the one accent, an ink never a surface"
        );
        assert_eq!(
            element(&rt, "palette-command-name").text_color,
            Some(rt.state.theme.kit().c.text_base),
            "the verb's name carries the prose ink"
        );
        assert_eq!(
            element(&rt, "palette-command-hint").text.as_deref(),
            Some("run"),
            "the right-hand hint says what Enter does"
        );
        assert_eq!(
            element(&rt, "palette-row-1").label.as_deref(),
            Some("the backup ritual"),
            "the note the query also matches is still listed, under the command"
        );

        // A query that misses the name knows nothing of it: the rows are the notes' alone,
        // and the separating hairline leaves with the row.
        for _ in 0..4 { press(&mut rt, Key::Backspace); } // backspace "back" away
        type_keys(&mut rt, "wax");
        assert_eq!(
            element(&rt, "palette-row-0").label.as_deref(),
            Some("wax tablets"),
            "a query that misses the name lists hits alone — no command row"
        );
        assert!(
            rt.elements().into_iter().all(|e| e.key.as_deref() != Some("palette-command-hint")),
            "no hint, no mark, no row — the command block and its rule are gone"
        );

        // Back under the verb's name, the choice starts on the command's row, and Enter
        // runs it: the snapshot lands in the backups directory beside the live database,
        // and the Palette's foot names the file it wrote.
        for _ in 0..3 { press(&mut rt, Key::Backspace); }
        type_keys(&mut rt, "back");
        let backups = dir.path().join("backups");
        assert!(!backups.exists(), "nothing is written until the command runs");
        press(&mut rt, Key::Enter);
        assert!(
            rt.find("palette").is_some(),
            "Enter runs the command and the Palette stays open to report it"
        );
        let entries: Vec<_> = std::fs::read_dir(&backups)
            .unwrap()
            .filter_map(|e| e.ok())
            .collect();
        assert_eq!(entries.len(), 1, "the one snapshot is the one file in it");
        let name = entries[0].file_name().to_string_lossy().into_owned();
        assert!(
            name.starts_with("notes-backup-"),
            "the snapshot is timestamped beside the live database: {name}"
        );
        assert_eq!(
            element(&rt, "palette-foot-file").text.as_deref(),
            Some(format!(" \u{b7} {name}").as_str()),
            "the foot writes the result: the snapshot file's own name"
        );
        assert_eq!(
            element(&rt, "palette-foot-written").text.as_deref(),
            Some("written"),
            "the result says it was written"
        );
        assert_eq!(
            element(&rt, "palette-foot-written").text_color,
            Some(rt.state.theme.kit().c.text_accent),
            "the word written carries the accent ink"
        );
        assert_eq!(
            element(&rt, "palette-foot-count").text.as_deref(),
            Some("1 verb \u{b7} 1 note"),
            "the foot's right end still counts what the query listed"
        );

        // The result stays until the query changes: one more character and the foot is the
        // keys' own legend again.
        type_keys(&mut rt, "u");
        assert!(
            rt.elements().into_iter().all(|e| e.key.as_deref() != Some("palette-foot-file")),
            "a changed query clears the result line"
        );
        assert_eq!(
            element(&rt, "palette-foot-keys").text.as_deref(),
            Some("\u{2191}\u{2193} move \u{b7} \u{21b5} open"),
            "the foot carries the keys again"
        );

        // The snapshot opens as a store in its own right, holding exactly what the live one
        // does, and the note behind the command is exactly where it was.
        let copy = Store::open(entries[0].path(), PASSPHRASE).unwrap();
        assert!(copy.integrity_ok().unwrap(), "the snapshot is integrity-checked");
        assert_eq!(copy.note_count().unwrap(), 2);
        let titles: Vec<String> =
            copy.list_notes().unwrap().into_iter().map(|note| note.title).collect();
        assert_eq!(
            titles,
            ["wax tablets", "the backup ritual"],
            "the store's own notes came along, recent first, searchable and whole"
        );
        assert_eq!(note_text(&rt), "", "the blank note in progress is untouched");
    }

    /// Enter on a chosen hit — not the command's row — still opens the note: the command pins
    /// above the hits without ever replacing them.
    #[test]
    fn enter_on_a_hit_under_the_backup_row_opens_the_note_and_writes_nothing() {
        let dir = TempDir::new().unwrap();
        let seed = Store::open(dir.path().join("notes.db"), PASSPHRASE).unwrap();
        seed.save_note("the backup ritual\n", 1_700_000_000.0).unwrap();
        drop(seed);

        let mut rt = rt_over(&dir);
        cmd(&mut rt, 'p');
        type_keys(&mut rt, "back");
        press(&mut rt, Key::Down);
        assert_eq!(
            element(&rt, "palette-row-1").label.as_deref(),
            Some("the backup ritual"),
            "Down moved the choice past the command's row, onto the hit"
        );
        press(&mut rt, Key::Enter);
        assert!(rt.find("palette").is_none(), "Enter opened the chosen hit");
        assert_eq!(note_text(&rt), "the backup ritual", "the hit's note is the one open");
        assert!(
            !dir.path().join("backups").exists(),
            "opening a note writes no backup"
        );
    }

    /// A click on the backup verb's command row runs it, exactly as Enter does (ticket 07) —
    /// and the Palette stays open over its own report.
    #[test]
    fn a_click_on_the_backup_row_runs_it() {
        let dir = TempDir::new().unwrap();
        let mut rt = rt_over(&dir);
        cmd(&mut rt, 'p');
        type_keys(&mut rt, "bkup"); // the fuzzy finder's own looseness spells the name
        assert_eq!(element(&rt, "palette-row-0").label.as_deref(), Some("backup"));

        let (x, y) = rt.find("palette-row-0").expect("the command's row is findable");
        rt.pointer_down(x, y);
        rt.pointer_up(x, y);
        rt.frame(1.0 / 60.0);
        assert!(rt.find("palette").is_some(), "the click ran the command and the Palette stays to report it");
        let entries: Vec<_> = std::fs::read_dir(dir.path().join("backups"))
            .unwrap()
            .filter_map(|e| e.ok())
            .collect();
        assert_eq!(entries.len(), 1);
        let name = entries[0].file_name().to_string_lossy().into_owned();
        assert_eq!(
            element(&rt, "palette-foot-file").text.as_deref(),
            Some(format!(" \u{b7} {name}").as_str()),
            "the foot names the snapshot the click wrote"
        );
    }

    /// The backup verb flushes the buffer first (ticket 07): keystrokes still unsaved in the
    /// open note — inside the autosave debounce, no less — are in the snapshot, and the note
    /// carries on exactly where it was.
    #[test]
    fn the_backup_command_flushes_the_open_note_into_the_snapshot() {
        let dir = TempDir::new().unwrap();
        let mut rt = rt_over(&dir);
        type_keys(&mut rt, "# wax tablets");
        // A few frames in, the debounce has not fired: the store does not have the note yet.
        rt.frame(0.1);
        assert_eq!(
            rt.state.store.note_count().unwrap(),
            0,
            "the note is still only in the buffer"
        );

        cmd(&mut rt, 'p');
        type_keys(&mut rt, "backup");
        press(&mut rt, Key::Enter);
        let entries: Vec<_> = std::fs::read_dir(dir.path().join("backups"))
            .unwrap()
            .filter_map(|e| e.ok())
            .collect();
        let copy = Store::open(entries[0].path(), PASSPHRASE).unwrap();
        assert_eq!(copy.note_count().unwrap(), 1, "the buffer flushed before the snapshot");
        assert_eq!(
            copy.note_source(copy.list_notes().unwrap()[0].id).unwrap(),
            "# wax tablets",
            "the snapshot holds the open note's every keystroke"
        );
        assert_eq!(
            rt.state.store.note_count().unwrap(),
            1,
            "the live store holds the note too — the flush was the command's own save"
        );
        assert_eq!(note_text(&rt), "# wax tablets", "the note carries on where it was");
    }

    /// The backup verb's command row never appears for a file note (ticket 05): backup is a
    /// store verb, and the Palette over a file note never offers it — the store's own command
    /// rows (ticket 07) decide what a file note may ask of the store. Nothing is written, the
    /// file least of all.
    #[test]
    fn the_backup_row_never_appears_for_a_file_note() {
        let dir = TempDir::new().unwrap();
        let file = dir.path().join("note.md");
        std::fs::write(&file, "# wax tablets\n\nwipe, write, wipe.\n").unwrap();
        let seed = Store::open(dir.path().join("notes.db"), PASSPHRASE).unwrap();
        seed.save_note("# harbor lights\n", 1_700_000_000.0).unwrap();
        drop(seed);

        let state = State::open_file(&file, &dir.path().join("notes.db"), PASSPHRASE).unwrap();
        let mut rt = rt_with(state, typography::WINDOW);
        cmd(&mut rt, 'p');
        type_keys(&mut rt, "backup");
        assert!(
            !rt.elements().into_iter().any(|e| e.label.as_deref() == Some("backup")),
            "no command row is offered over a file note"
        );
        assert!(shows(&rt, "text", "no matches"), "the query is just a note search");
        assert!(!dir.path().join("backups").exists(), "nothing was written");
        assert_eq!(
            std::fs::read_to_string(&file).unwrap(),
            "# wax tablets\n\nwipe, write, wipe.\n",
            "the file is untouched"
        );
    }

    /// Ticket 08, the delete verb's command row: it appears only while the query fuzzy-matches
    /// its name AND the open note is a store note that has already been written. A fresh,
    /// never-saved note has nothing to delete, so no row is offered over it — mono, `!`-led,
    /// the mark on the accent, the name in the prose ink, the hint in the quietest.
    #[test]
    fn the_delete_row_appears_only_for_a_saved_store_note() {
        let dir = TempDir::new().unwrap();
        let seed = Store::open(dir.path().join("notes.db"), PASSPHRASE).unwrap();
        seed.save_note("# wax tablets\n\nwipe, write, wipe.\n", 1_700_000_000.0).unwrap();
        drop(seed);

        // A fresh note the store has never written: no row, whatever the query spells.
        let mut rt = rt_over(&dir);
        cmd(&mut rt, 'p');
        type_keys(&mut rt, "del");
        assert!(
            !rt.elements().into_iter().any(|e| e.label.as_deref() == Some(DELETE_COMMAND)),
            "no delete row over a note the store has never written"
        );
        assert!(shows(&rt, "text", "no matches"), "the query is just a note search");
        press(&mut rt, Key::Escape);

        // The saved note opened from the store: the row is there, exactly one.
        cmd(&mut rt, 'p');
        type_keys(&mut rt, "wax");
        press(&mut rt, Key::Enter);
        cmd(&mut rt, 'p');
        type_keys(&mut rt, "del");
        assert_eq!(
            element(&rt, "palette-row-0").label.as_deref(),
            Some(DELETE_COMMAND),
            "a query that fuzzy-matches the verb's name pins its row above the hits"
        );
        assert_eq!(
            rt.elements().into_iter().filter(|e| e.label.as_deref() == Some(DELETE_COMMAND)).count(),
            1,
            "exactly one delete row is on screen"
        );
        assert_eq!(
            element(&rt, "palette-delete-mark").text.as_deref(),
            Some("!"),
            "the row is led by the destructive verb's own mark"
        );
        assert_eq!(
            element(&rt, "palette-delete-mark").text_color,
            Some(rt.state.theme.kit().c.text_accent),
            "the mark carries the one accent, an ink never a surface"
        );
        assert_eq!(
            element(&rt, "palette-delete-name").text.as_deref(),
            Some(DELETE_COMMAND),
            "the row's text is the verb's name"
        );
        assert_eq!(
            element(&rt, "palette-delete-name").text_color,
            Some(rt.state.theme.kit().c.text_base),
            "the verb's name carries the prose ink"
        );
        assert_eq!(
            element(&rt, "palette-delete-hint").text.as_deref(),
            Some("confirm"),
            "the right-hand hint names what Enter does"
        );
        assert_eq!(
            element(&rt, "palette-delete-hint").text_color,
            Some(rt.state.theme.kit().c.text_faint),
            "the hint carries the quietest ink"
        );
        assert_eq!(
            element(&rt, "palette-foot-count").text.as_deref(),
            Some("1 verb \u{b7} 0 notes"),
            "the foot's right end counts the verb the query listed"
        );

        // The row leaves the moment the query stops spelling it.
        for _ in 0..3 {
            press(&mut rt, Key::Backspace);
        }
        assert!(
            !rt.elements().into_iter().any(|e| e.key.as_deref() == Some("palette-delete-mark")),
            "no mark, no row — the command block is gone"
        );
    }

    /// Enter on the delete verb's row turns the row itself into the question (ticket 08) —
    /// no second overlay, no dialog — and any key but Enter cancels it: the row is the
    /// command again, the note is exactly where it was, and the store's file has not lost a
    /// byte. Esc cancels and closes the Palette as usual.
    #[test]
    fn cancelling_the_delete_confirm_leaves_the_note_and_the_store_byte_identical() {
        let dir = TempDir::new().unwrap();
        let seed = Store::open(dir.path().join("notes.db"), PASSPHRASE).unwrap();
        seed.save_note("# wax tablets\n\nwipe, write, wipe.\n", 1_700_000_000.0).unwrap();
        drop(seed);

        let mut rt = rt_over(&dir);
        cmd(&mut rt, 'p');
        type_keys(&mut rt, "wax");
        press(&mut rt, Key::Enter); // the saved note is the buffer now
        let before = std::fs::read(dir.path().join("notes.db")).unwrap();

        cmd(&mut rt, 'p');
        type_keys(&mut rt, "del");
        assert_eq!(element(&rt, "palette-row-0").label.as_deref(), Some(DELETE_COMMAND));
        press(&mut rt, Key::Enter);
        // The question: the same row, its own text and its own answer at the right.
        assert_eq!(
            element(&rt, "palette-delete-name").text.as_deref(),
            Some("delete this note? no undo"),
            "the row became the question"
        );
        assert_eq!(
            element(&rt, "palette-delete-answer").text.as_deref(),
            Some("\u{21b5} yes \u{b7} esc keeps it"),
            "the right-hand hint names the two keys that answer"
        );
        assert_eq!(
            element(&rt, "palette-delete-answer").text_color,
            Some(rt.state.theme.kit().c.text_faint),
            "the answer hint carries the quietest ink"
        );
        assert!(
            rt.find("palette").is_some(),
            "the confirm is the row, not a second surface over it"
        );
        assert_eq!(note_text(&rt), "# wax tablets", "nothing has happened to the note");

        // Any key but Enter cancels: the row is the command again, the Palette stays.
        press(&mut rt, Key::Down);
        assert_eq!(
            element(&rt, "palette-delete-name").text.as_deref(),
            Some(DELETE_COMMAND),
            "the question became the command again"
        );
        assert!(rt.find("palette").is_some(), "a cancelled confirm keeps the Palette open");

        // Esc closes the Palette as usual, the note exactly where it was.
        press(&mut rt, Key::Escape);
        assert!(rt.find("palette").is_none(), "Esc closed the Palette");
        assert_eq!(note_text(&rt), "# wax tablets", "the note is untouched");
        assert_eq!(
            std::fs::read(dir.path().join("notes.db")).unwrap(),
            before,
            "the store's file is byte for byte what it was"
        );
        let fresh = Store::open(dir.path().join("notes.db"), PASSPHRASE).unwrap();
        assert_eq!(
            fresh.note_count().unwrap(),
            1,
            "a fresh launch finds the note exactly where it was"
        );
    }

    /// The confirming Enter (ticket 08, ADR-0006): the note's row leaves the store — nothing
    /// about it is findable, not through a fresh launch either — the other notes survive, and
    /// the app lands on a blank leaf the buffer never writes back to: what is typed next is a
    /// note of its own, never a resurrection.
    #[test]
    fn confirming_the_delete_removes_the_note_and_lands_on_a_blank_leaf() {
        let dir = TempDir::new().unwrap();
        let seed = Store::open(dir.path().join("notes.db"), PASSPHRASE).unwrap();
        seed.save_note("# wax tablets\n\nwipe, write, wipe.\n", 1_700_000_000.0).unwrap();
        seed.save_note("# harbor lights\n\nships after dark.\n", 1_700_000_001.0).unwrap();
        drop(seed);

        let mut rt = rt_over(&dir);
        cmd(&mut rt, 'p');
        type_keys(&mut rt, "wax");
        press(&mut rt, Key::Enter);

        cmd(&mut rt, 'p');
        type_keys(&mut rt, "del");
        press(&mut rt, Key::Enter); // the question stands in the row
        press(&mut rt, Key::Enter); // the confirming Enter deletes

        assert!(rt.find("palette").is_none(), "the Palette closed over the leaf that follows");
        assert_eq!(note_text(&rt), "", "the leaf is blank");
        assert_eq!(element(&rt, "status-title").text.as_deref(), Some("untitled"));
        assert_eq!(element(&rt, "status-words").text.as_deref(), Some("0 words"));

        // The note is gone from the store, the other note survives it.
        assert_eq!(rt.state.store.note_count().unwrap(), 1);
        assert!(
            rt.state.store.search("wipe", 10, unix_now()).unwrap().is_empty(),
            "the deleted note is findable by neither its body..."
        );
        assert!(
            rt.state.store.search("tablets", 10, unix_now()).unwrap().is_empty(),
            "...nor its title"
        );
        let fresh = Store::open(dir.path().join("notes.db"), PASSPHRASE).unwrap();
        let titles: Vec<String> = fresh
            .list_notes()
            .unwrap()
            .into_iter()
            .map(|note| note.title)
            .collect();
        assert_eq!(titles, ["harbor lights"], "a fresh launch lists the other note alone");

        // The buffer never writes to the deleted note again: typing on the blank leaf is a
        // new note of its own once the debounce writes it.
        type_keys(&mut rt, "# a new leaf");
        rt.frame(0.1); // the debounce's clock starts on the frame after the last keystroke
        rt.frame(AUTOSAVE_DEBOUNCE + 0.1);
        assert_eq!(
            rt.state.store.note_count().unwrap(),
            2,
            "the blank leaf's typing became its own note"
        );
        assert_eq!(
            rt.state.store.search("wipe", 10, unix_now()).unwrap().len(),
            0,
            "the deleted note stays deleted"
        );
        assert_eq!(
            rt.state.store.search("leaf", 10, unix_now()).unwrap().len(),
            1,
            "and the new note is findable under its own words"
        );
    }

    /// The delete verb's command row never appears for a file note (ticket 08): the app does
    /// not own the buffer of a file it was handed, so it never offers to destroy one — the
    /// file least of all.
    #[test]
    fn the_delete_row_never_appears_for_a_file_note() {
        let dir = TempDir::new().unwrap();
        let file = dir.path().join("note.md");
        std::fs::write(&file, "# wax tablets\n\nwipe, write, wipe.\n").unwrap();
        let seed = Store::open(dir.path().join("notes.db"), PASSPHRASE).unwrap();
        seed.save_note("# harbor lights\n", 1_700_000_000.0).unwrap();
        drop(seed);

        let state = State::open_file(&file, &dir.path().join("notes.db"), PASSPHRASE).unwrap();
        let mut rt = rt_with(state, typography::WINDOW);
        cmd(&mut rt, 'p');
        type_keys(&mut rt, "delete");
        assert!(
            !rt.elements().into_iter().any(|e| e.label.as_deref() == Some(DELETE_COMMAND)),
            "no delete row is offered over a file note"
        );
        assert!(
            shows(&rt, "text", "no matches"),
            "the query is just a note search over the store"
        );
        assert_eq!(
            std::fs::read_to_string(&file).unwrap(),
            "# wax tablets\n\nwipe, write, wipe.\n",
            "the file is untouched"
        );
        assert_eq!(
            rt.state.store.note_count().unwrap(),
            1,
            "the store kept every note it holds"
        );
    }

    /// The status line shows the title and save dot at its left, the word count and the `?`
    /// hint at its right, and nothing else: a blank note reads "untitled" with zero words.
    #[test]
    fn the_status_line_shows_title_save_dot_word_count_and_hint() {
        let mut rt = rt_over(&TempDir::new().unwrap());

        assert_eq!(element(&rt, "status-title").text.as_deref(), Some("untitled"), "a blank note is untitled");
        assert_eq!(element(&rt, "status-words").text.as_deref(), Some("0 words"));
        assert!(rt.find("keymap-hint").is_some(), "the ? hint sits at the right end");

        type_keys(&mut rt, "# wax tablets");
        press(&mut rt, Key::Enter);
        type_keys(&mut rt, "wipe, write, wipe.");
        assert_eq!(
            element(&rt, "status-title").text.as_deref(),
            Some("wax tablets"),
            "the title derives from the note's first line, heading markers stripped"
        );
        assert_eq!(element(&rt, "status-words").text.as_deref(), Some("6 words"));
    }

    /// The save dot is bright while the buffer holds unsaved keystrokes and dims again once
    /// they are written, as typing happens.
    #[test]
    fn the_save_dot_is_bright_while_dirty_and_dims_once_flushed() {
        let dir = TempDir::new().unwrap();
        let mut rt = rt_over(&dir);
        let kit = rt.state.theme.kit();
        assert_eq!(element(&rt, "save-dot").fill, kit.c.text_muted, "a fresh note is clean: the dot is dim");

        type_keys(&mut rt, "a thought");
        rt.frame(0.1); // still inside the debounce
        assert_eq!(element(&rt, "save-dot").fill, kit.c.text_base, "unsaved keystrokes make the dot bright");

        rt.frame(AUTOSAVE_DEBOUNCE + 0.1);
        assert_eq!(element(&rt, "save-dot").fill, kit.c.text_muted, "the debounced write dims it again");
    }

    /// Ticket 08's headless theme box: every surface's rendered colors read from the active
    /// palette — the gruvbox kit's background, layer and ink tokens are exactly what the
    /// frame painted, and none of them is the framework's neutral default.
    #[test]
    fn every_surface_reads_the_active_palette() {
        let rt = rt_over(&TempDir::new().unwrap());
        let kit = rt.state.theme.kit();

        // The note surface and the window behind it are the theme's background.
        assert_eq!(element(&rt, "focus-mode").fill, kit.c.bg_base, "the window carries the gruvbox background");
        assert_eq!(element(&rt, "note").fill, kit.c.bg_base, "and so does the note surface");

        // The status line lifts one layer off it, its pieces in the theme's muted ink.
        assert_eq!(element(&rt, "status-line").fill, kit.c.bg_deep, "the status line sits on the theme's surface");
        assert_eq!(element(&rt, "status-title").text_color, Some(kit.c.text_muted), "its title is the theme's muted ink");
        assert_eq!(element(&rt, "status-words").text_color, Some(kit.c.text_muted), "its word count too");
        assert_eq!(element(&rt, "save-dot").fill, kit.c.text_muted, "a clean note's dot is the muted ink");

        // And the gruvbox palette actually applies: nothing on screen is the framework's own
        // dark theme.
        assert_ne!(element(&rt, "focus-mode").fill, rune::tok::theme(true).bg);
        assert_ne!(element(&rt, "focus-mode").fill, Kit::neutral(true).c.bg_base);
        assert_ne!(element(&rt, "status-title").text_color, Some(rune::tok::theme(true).text_secondary));
    }

    /// The overlays carry the theme too: the keymap overlay floats a layer above the gruvbox
    /// note, its chords in the theme's base ink, its explanations muted (ticket 08).
    #[test]
    fn the_keymap_overlay_carries_the_theme() {
        let mut rt = rt_over(&TempDir::new().unwrap());
        let kit = rt.state.theme.kit();
        rt.key(KeyEvent { key: Key::Text("?".into()), mods: Mods::default() });
        rt.frame(1.0 / 60.0);

        assert_eq!(element(&rt, "keymap-overlay").fill, kit.c.bg_deep, "the overlay grounds on the theme's surface");
        assert_eq!(element(&rt, "keymap-chord-0").text_color, Some(kit.c.text_base), "a chord is the base ink");
        assert_eq!(element(&rt, "keymap-what-0").text_color, Some(kit.c.text_muted), "its explanation is muted");
    }

    /// Markdown elements take their colors from the active palette (ticket 08): over the
    /// mixed note, rendered prose carries the theme's base ink, and the code fence floats on
    /// the theme's first layer with its syntax colours derived from the theme's ink — so no
    /// rendered construct is painted outside the gruvbox palette.
    #[test]
    fn markdown_elements_take_their_colors_from_the_palette() {
        let mut rt = rt_over_source(&TempDir::new().unwrap(), MIXED_NOTE);
        let kit = rt.state.theme.kit();
        settle(&mut rt);

        let prose = info_of(&rt, "text", "ships after dark keep their own weather.");
        assert_eq!(prose.text_color, Some(kit.c.text_base), "rendered prose is the theme's base ink");
        assert_ne!(prose.text_color, Some(rune::tok::theme(true).text), "not the framework's ink");

        let code = rt
            .elements()
            .into_iter()
            .find(|e| e.role == "code")
            .expect("the fenced code block renders");
        assert_eq!(code.fill, kit.c.layer_01, "the code block floats on the theme's first layer");

        // And the syntax colours inside it follow the theme: the muted token lightness steps
        // from the gruvbox ink, so every highlighted keyword reads gruvbox, not neutral.
        let syntax = rune_kit::syntax::SyntaxTheme::from_kit(&kit);
        assert_ne!(syntax.color(rune_kit::syntax::Syntax::Keyword), rune_kit::syntax::SyntaxTheme::neutral(true).color(rune_kit::syntax::Syntax::Keyword));
        assert_eq!(syntax.color(rune_kit::syntax::Syntax::Comment), kit.c.text_muted.mix(kit.c.text_faint, 0.4), "comments are the theme's quieter greys");
    }

    /// A title longer than the status line's room is cut with an ellipsis, and the word count
    /// keeps its place at the right edge.
    #[test]
    fn a_long_title_is_cut_not_pushed_off_the_window() {
        let mut rt = rt_over(&TempDir::new().unwrap());
        let long = "a note whose first line runs on and on far past the width of the window, longer than the status line has any room for, so the title must be cut";
        type_keys(&mut rt, long);

        let [x, _, w, _] = rt.presented("status-title").expect("the title is presented").0;
        let [wx, _, ww, _] = rt.presented("status-words").expect("the word count is presented").0;
        assert!(w > 0.0, "the title keeps the room it has");
        assert!(x + w <= wx + 0.5, "the cut title never reaches the word count");
        assert!(wx + ww <= typography::WINDOW.0 - 12.0, "the word count keeps its place at the right edge");
        assert_eq!(
            element(&rt, "status-title").text.as_deref(),
            Some(long),
            "the authored string survives the cut"
        );
    }

    /// `?` toggles the keymap overlay without typing into the note, and Esc closes it; the
    /// caret returns to the note either way.
    #[test]
    fn question_toggles_the_keymap_overlay_and_esc_closes_it() {
        let mut rt = rt_over(&TempDir::new().unwrap());
        type_keys(&mut rt, "hi");

        rt.key(KeyEvent { key: Key::Text("?".into()), mods: Mods::default() });
        rt.frame(1.0 / 60.0);
        assert!(rt.find("keymap-overlay").is_some(), "? opens the keymap overlay");
        assert_eq!(note_text(&rt), "hi", "the ? never lands in the note");

        rt.key(KeyEvent { key: Key::Text("?".into()), mods: Mods::default() });
        rt.frame(1.0 / 60.0);
        assert!(rt.find("keymap-overlay").is_none(), "? again closes it");
        type_keys(&mut rt, "!");
        assert_eq!(note_text(&rt), "hi!", "the caret is back in the note");

        rt.key(KeyEvent { key: Key::Text("?".into()), mods: Mods::default() });
        rt.frame(1.0 / 60.0);
        rt.key(KeyEvent { key: Key::Escape, mods: Mods::default() });
        rt.frame(1.0 / 60.0);
        assert!(rt.find("keymap-overlay").is_none(), "Esc closes the overlay");
        type_keys(&mut rt, ".");
        assert_eq!(note_text(&rt), "hi!.", "and the caret returns to the note");
    }

    /// The overlay lists the shipped keymap verbatim — every chord the app handles, and
    /// nothing beyond it.
    #[test]
    fn the_overlay_lists_the_shipped_keymap_verbatim() {
        let mut rt = rt_over(&TempDir::new().unwrap());
        rt.key(KeyEvent { key: Key::Text("?".into()), mods: Mods::default() });
        rt.frame(1.0 / 60.0);

        for (i, (chord, what)) in KEYMAP.iter().enumerate() {
            assert_eq!(
                element(&rt, &format!("keymap-chord-{i}")).text.as_deref(),
                Some(*chord),
                "row {i} shows the chord"
            );
            assert_eq!(
                element(&rt, &format!("keymap-what-{i}")).text.as_deref(),
                Some(*what),
                "row {i} says what the chord does"
            );
        }
        assert!(
            rt.find(&format!("keymap-row-{}", KEYMAP.len())).is_none(),
            "the overlay lists nothing beyond the shipped keymap"
        );
    }

    /// While the Palette is open, `?` is just a search character: it types into the query.
    #[test]
    fn question_types_into_the_palette_query_like_any_search_character() {
        let mut rt = rt_over(&TempDir::new().unwrap());
        cmd(&mut rt, 'p');
        type_keys(&mut rt, "?");
        assert!(rt.find("keymap-overlay").is_none(), "the Palette keeps the keypress");
        assert_eq!(element(&rt, "palette-query").text.as_deref(), Some("?"));
    }

    /// Pressing the `?` hint on the status line opens the overlay, like the key it names.
    #[test]
    fn pressing_the_hint_opens_the_overlay() {
        let mut rt = rt_over(&TempDir::new().unwrap());
        let (x, y) = rt.find("keymap-hint").expect("the hint is on screen");
        rt.pointer_down(x, y);
        rt.pointer_up(x, y);
        rt.frame(1.0 / 60.0);
        assert!(rt.find("keymap-overlay").is_some(), "pressing the ? hint opens the keymap overlay");

        rt.key(KeyEvent { key: Key::Escape, mods: Mods::default() });
        rt.frame(1.0 / 60.0);
        assert!(rt.find("keymap-overlay").is_none(), "Esc still closes it");
    }

    /// Every block renders formatted except the one holding the cursor, which shows its raw
    /// source and stays editable (the ticket's first box, write-forward).
    #[test]
    fn all_blocks_render_formatted_and_the_focused_block_shows_raw_source() {
        let mut rt = rt_over(&TempDir::new().unwrap());

        type_keys(&mut rt, "para one");
        press(&mut rt, Key::Enter);
        type_keys(&mut rt, "para two");

        // Block 0 left the cursor: it renders formatted, and its text is on screen as prose.
        assert!(shows(&rt, "text", "para one"), "the block above the cursor renders formatted");
        // Block 1 holds the cursor: its raw source is in the editor, editable.
        assert_eq!(note_text(&rt), "para two", "the focused block shows its raw source");
        type_keys(&mut rt, " and more");
        assert_eq!(note_text(&rt), "para two and more", "the raw source stays editable");
    }

    /// Enter at a block's end starts a new block: the note's source grows a blank line between
    /// the old block's last line and the new one, and the new one takes the cursor.
    #[test]
    fn enter_at_a_blocks_end_starts_a_new_block() {
        let dir = TempDir::new().unwrap();
        let mut rt = rt_over(&dir);

        type_keys(&mut rt, "para one");
        press(&mut rt, Key::Enter);
        type_keys(&mut rt, "para two");
        assert!(rt.find("block-1").is_some(), "the new block exists");
        assert_eq!(note_text(&rt), "para two", "the new block holds the cursor");

        rt.frame(AUTOSAVE_DEBOUNCE + 0.1);
        let hits = Store::open(dir.path().join("notes.db"), PASSPHRASE)
            .unwrap()
            .search("para", 10, unix_now())
            .expect("search runs");
        assert_eq!(hits.len(), 1, "the note saved once");
        assert_eq!(
            Store::open(dir.path().join("notes.db"), PASSPHRASE).unwrap().note_source(hits[0].id).unwrap(),
            "para one\n\npara two",
            "the source keeps both blocks with one blank line between them"
        );
    }

    /// Enter mid-block breaks the block's own line instead: the raw source is where multi-line
    /// constructs (tables, fences) are built line by line.
    #[test]
    fn enter_mid_block_breaks_the_blocks_own_line() {
        let mut rt = rt_over(&TempDir::new().unwrap());
        type_keys(&mut rt, "alpha");
        press(&mut rt, Key::Left);
        press(&mut rt, Key::Enter);
        assert_eq!(note_text(&rt), "alph\na", "Enter inside the block breaks its line");
    }

    /// Steps the clock until every spring has settled, so laid-out rects are final.
    fn settle(rt: &mut Runtime<State>) {
        for _ in 0..30 {
            rt.frame(1.0 / 60.0);
        }
    }

    /// Appending only touches the last block: earlier blocks keep their keys, their rendered
    /// text and their laid-out places — nothing above the typing remounts (the ticket's
    /// stable-keys box).
    #[test]
    fn appending_only_touches_the_last_block() {
        let mut rt = rt_over(&TempDir::new().unwrap());

        type_keys(&mut rt, "para one");
        press(&mut rt, Key::Enter); // block 0 renders; block 1 takes the cursor
        settle(&mut rt);
        let before = rt.presented("block-0").expect("the rendered block is presented").0;

        type_keys(&mut rt, "para two");
        settle(&mut rt);
        let after = rt.presented("block-0").expect("the rendered block is presented").0;
        assert_eq!(after, before, "typing in the last block never moves an earlier one");
        assert!(shows(&rt, "text", "para one"), "and its rendered text is unchanged");

        press(&mut rt, Key::Enter); // and appending a whole new block doesn't either
        type_keys(&mut rt, "para three");
        settle(&mut rt);
        let appended = rt.presented("block-0").expect("the rendered block is presented").0;
        assert_eq!(appended, before, "a new block after the rest never moves an earlier one");
        assert!(rt.find("block-2").is_some(), "the appended block is the last one");
        assert!(rt.find("block-3").is_none(), "no block beyond it exists");
    }

    /// The arrows navigate blocks: Up out of a block's first line lands at the end of the block
    /// above, Down out of its last line at the start of the block below.
    #[test]
    fn arrows_navigate_blocks() {
        let mut rt = rt_over(&TempDir::new().unwrap());
        type_keys(&mut rt, "one");
        press(&mut rt, Key::Enter);
        type_keys(&mut rt, "two");
        press(&mut rt, Key::Enter);
        type_keys(&mut rt, "three");
        assert_eq!(note_text(&rt), "three", "the cursor starts in the last block");

        press(&mut rt, Key::Up);
        assert_eq!(note_text(&rt), "two", "Up out of the last block's first line crosses up");
        assert_eq!(element(&rt, "note-edit").edit_range, Some([3, 3]), "and lands at that block's end");

        press(&mut rt, Key::Up);
        assert_eq!(note_text(&rt), "one");
        assert_eq!(element(&rt, "note-edit").edit_range, Some([3, 3]), "Up again crosses once more, at the block's end");

        press(&mut rt, Key::Down);
        assert_eq!(note_text(&rt), "two", "Down out of the last line crosses down");
        assert_eq!(element(&rt, "note-edit").edit_range, Some([0, 0]), "and lands at that block's start");

        press(&mut rt, Key::Down);
        assert_eq!(note_text(&rt), "three", "Down again crosses into the last block");
        assert_eq!(element(&rt, "note-edit").edit_range, Some([0, 0]));
    }

    /// Clicking a rendered block puts the cursor in it, at the source byte nearest the
    /// click: its height picks the source line, its width the byte inside it (the ticket's
    /// full click-to-byte mapping, 05's ground). The left edge of a line is its first byte,
    /// the right edge its last, a click between lands between.
    #[test]
    fn clicking_a_rendered_block_focuses_it_at_the_nearest_byte() {
        let mut rt = rt_over(&TempDir::new().unwrap());
        let fence_source = "```\nline one\nline two\nline three";

        // A note whose second block is a four-line code fence, then leave it: it renders
        // formatted, and the click lands in its lower lines.
        type_keys(&mut rt, "intro");
        press(&mut rt, Key::Enter);
        type_keys(&mut rt, "```");
        press(&mut rt, Key::Enter); // the fence is open: Enter breaks lines inside it
        type_keys(&mut rt, "line one");
        press(&mut rt, Key::Enter);
        type_keys(&mut rt, "line two");
        press(&mut rt, Key::Enter);
        type_keys(&mut rt, "line three");
        assert!(shows(&rt, "text", "intro"), "the first block renders while the fence is being written");

        // Leave the fence block by clicking the rendered paragraph above it: the fence block
        // renders formatted, four source lines tall.
        let (px, py) = rt.find("block-0").expect("the rendered paragraph is findable");
        rt.pointer_down(px, py);
        rt.pointer_up(px, py);
        rt.frame(1.0 / 60.0);
        assert_eq!(note_text(&rt), "intro", "the click put the cursor in the paragraph block");
        settle(&mut rt); // the fence block's mount height settles before the click is placed

        // The block's bottom-right corner: the last source line, at its very end.
        let [x, y, w, h] = rt.presented("block-1").expect("the rendered fence is presented").0;
        rt.pointer_down(x + w * 0.98, y + h * 0.8);
        rt.pointer_up(x + w * 0.98, y + h * 0.8);
        rt.frame(1.0 / 60.0);
        assert_eq!(note_text(&rt), fence_source, "the click put the cursor in the fence block");
        assert_eq!(
            element(&rt, "note-edit").edit_range,
            Some([fence_source.len(), fence_source.len()]),
            "the block's right edge is the clicked line's end"
        );
        type_keys(&mut rt, "!");
        assert_eq!(note_text(&rt), "```\nline one\nline two\nline three!", "typing continues the clicked line");
        press(&mut rt, Key::Backspace);

        // The two edges and a quarter of the way in: each click leaves the block first (a
        // focused block's editor takes its own clicks), then lands back in it.
        for (frac, what) in [(0.02, "the block's left edge is the clicked line's first byte"), (0.98, "the block's right edge is the clicked line's end"), (0.25, "a left-quarter click lands in the line's nearer half")] {
            let (px, py) = rt.find("block-0").expect("the rendered paragraph is findable");
            rt.pointer_down(px, py);
            rt.pointer_up(px, py);
            rt.frame(1.0 / 60.0);
            settle(&mut rt); // the fence block re-renders before the click is placed

            let [x, y, w, h] = rt.presented("block-1").expect("the rendered fence is presented").0;
            rt.pointer_down(x + w * frac, y + h * 0.8);
            rt.pointer_up(x + w * frac, y + h * 0.8);
            rt.frame(1.0 / 60.0);
            let [caret, _] = element(&rt, "note-edit").edit_range.expect("the caret is placed");
            let last_line = fence_source.rfind('\n').map(|at| at + 1).unwrap_or(0);
            let line_end = fence_source.len();
            assert!(caret >= last_line && caret <= line_end, "{what}, at byte {caret}");
            if frac < 0.5 {
                assert!(caret < (last_line + line_end) / 2, "{what}, at byte {caret}");
            }
        }
    }

    /// The mixed note typed through the Runtime: every construct the ticket names renders —
    /// headings, task lists, GFM tables, syntax-colored code fences, quotes and rules — while
    /// the block holding the cursor shows its raw source (the ticket's headless box).
    #[test]
    fn a_mixed_note_types_through_and_renders_its_constructs() {
        let mut rt = rt_over(&TempDir::new().unwrap());

        // A heading, then a paragraph.
        type_keys(&mut rt, "# harbor lights");
        press(&mut rt, Key::Enter);
        type_keys(&mut rt, "ships after dark keep their own weather.");
        press(&mut rt, Key::Enter);

        // A task list: two items, each its own block.
        type_keys(&mut rt, "- [ ] chart the pier");
        press(&mut rt, Key::Enter);
        type_keys(&mut rt, "- [x] warm the lantern");
        press(&mut rt, Key::Enter);

        // A GFM table, typed row by row: while every line is a pipe row, Enter keeps taking
        // rows; the blank line after the last row lets go.
        type_keys(&mut rt, "| port | notes |");
        press(&mut rt, Key::Enter);
        assert!(note_text(&rt).contains('\n'), "Enter inside a table-in-progress breaks its line");
        type_keys(&mut rt, "| ---- | ----- |");
        press(&mut rt, Key::Enter);
        type_keys(&mut rt, "| pier | lanterns |");
        press(&mut rt, Key::Enter);
        press(&mut rt, Key::Enter); // off the empty line: the table lets go

        // A fenced rust block: the fence stays open until its closer, Enter breaking lines the
        // while.
        type_keys(&mut rt, "```rust");
        press(&mut rt, Key::Enter);
        assert!(note_text(&rt).starts_with("```rust\n"), "Enter inside an open fence breaks its line");
        type_keys(&mut rt, "fn main() {");
        press(&mut rt, Key::Enter);
        type_keys(&mut rt, "println!(\"harbor\");");
        press(&mut rt, Key::Enter);
        type_keys(&mut rt, "}");
        press(&mut rt, Key::Enter);
        type_keys(&mut rt, "```");
        press(&mut rt, Key::Enter); // the fence closed: a new block starts

        // A quote and a rule.
        type_keys(&mut rt, "> the tide keeps its own list.");
        press(&mut rt, Key::Enter);
        type_keys(&mut rt, "---");
        press(&mut rt, Key::Enter); // the rule renders; a new block takes the cursor
        press(&mut rt, Key::Up); // and the cursor goes back into the rule: raw source on screen

        assert_eq!(note_text(&rt), "---", "the block holding the cursor shows its raw source");
        assert!(shows(&rt, "heading", "harbor lights"), "the heading renders");
        assert!(shows(&rt, "text", "ships after dark keep their own weather."), "the paragraph renders");
        assert!(rt.elements().into_iter().filter(|e| e.role == "checkbox").count() >= 2, "the task list renders its checkboxes");
        assert!(shows(&rt, "text", "chart the pier"), "the unchecked task renders");
        assert!(shows(&rt, "text", "warm the lantern"), "the checked task renders");
        assert!(rt.elements().into_iter().any(|e| e.role == "table"), "the GFM table renders");
        assert!(rt.elements().into_iter().any(|e| e.role == "code"), "the code fence renders");
        assert!(rt.elements().into_iter().any(|e| e.role == "blockquote"), "the quote renders");
    }

    /// The full app over a note whose source is already written — the same split the
    /// Palette's open path takes, the cursor in the first block's raw source.
    fn rt_over_source(dir: &TempDir, source: &str) -> Runtime<State> {
        let store = Store::open(dir.path().join("notes.db"), PASSPHRASE).unwrap();
        rt_with(State::over(store, source), typography::WINDOW)
    }

    /// Whether some element on screen has role `role` and shows text containing `part`.
    fn shows_containing(rt: &Runtime<State>, role: &str, part: &str) -> bool {
        rt.elements().into_iter().any(|e| e.role == role && e.text.as_deref().is_some_and(|t| t.contains(part)))
    }

    /// Clicking puts the cursor in any block of a note mid-flight — heading, task list, GFM
    /// table, fenced code, quote, rule — each showing its raw source under the cursor while
    /// the rest renders (the ticket's mid-note editing box).
    #[test]
    fn clicking_mid_note_puts_the_cursor_in_any_block() {
        let mut rt = rt_over_source(&TempDir::new().unwrap(), MIXED_NOTE);
        settle(&mut rt);

        let sources = [
            "# harbor lights",
            "ships after dark keep their own weather.",
            "- [ ] chart the pier\n- [x] warm the lantern",
            "| port | notes |\n| ---- | ----- |\n| pier | lanterns |\n| quay | fog |",
            "```rust\nfn main() {\n    println!(\"harbor\");\n}\n```",
            "> the tide keeps its own list.",
            "---",
        ];
        for (i, source) in sources.iter().enumerate() {
            let (x, y) = rt.find(&format!("block-{i}")).unwrap_or_else(|| panic!("block {i} is findable"));
            rt.pointer_down(x, y);
            rt.pointer_up(x, y);
            rt.frame(1.0 / 60.0);
            assert_eq!(note_text(&rt), *source, "the click into block {i} put the cursor in it");
        }
    }

    /// The arrows walk the whole note block by block: Down crosses every boundary (moving the
    /// caret within multi-line blocks first), Up walks back the same way.
    #[test]
    fn the_arrows_walk_the_whole_note_block_by_block() {
        let mut rt = rt_over_source(&TempDir::new().unwrap(), MIXED_NOTE);
        assert_eq!(note_text(&rt), "# harbor lights", "the cursor starts in the first block");

        for _ in 0..20 {
            press(&mut rt, Key::Down);
        }
        assert_eq!(note_text(&rt), "---", "Down walks to the last block, the rule");

        for _ in 0..20 {
            press(&mut rt, Key::Up);
        }
        assert_eq!(note_text(&rt), "# harbor lights", "Up walks back to the first block");
    }

    /// Construct transitions preserve all text: a paragraph becomes a list when its source
    /// gains a marker, a list becomes a paragraph when the marker is deleted — the same text
    /// either way, only the construct reading it changed (the ticket).
    #[test]
    fn construct_transitions_preserve_all_text() {
        let mut rt = rt_over(&TempDir::new().unwrap());

        // A paragraph becomes a list: type the marker at its first byte.
        type_keys(&mut rt, "plain words");
        press(&mut rt, Key::Home);
        type_keys(&mut rt, "- ");
        assert_eq!(note_text(&rt), "- plain words", "the typed marker joined the source");
        press(&mut rt, Key::End);
        press(&mut rt, Key::Enter); // the list block renders; a new block takes the cursor
        assert!(shows(&rt, "text", "plain words"), "the list item's text renders");
        assert!(
            rt.elements().into_iter().any(|e| e.role == "listitem"),
            "the block renders as a list now, not a paragraph"
        );

        // The list becomes a paragraph again: delete the marker from the same source.
        press(&mut rt, Key::Up); // back into the block, at its end
        press(&mut rt, Key::Home);
        press(&mut rt, Key::Delete);
        press(&mut rt, Key::Delete);
        assert_eq!(note_text(&rt), "plain words", "the deleted marker took nothing but itself");
        press(&mut rt, Key::End);
        press(&mut rt, Key::Enter);
        settle(&mut rt);
        assert!(shows(&rt, "text", "plain words"), "the same text renders as a paragraph");
        assert!(
            !rt.elements().into_iter().any(|e| e.role == "listitem"),
            "no list is left on screen"
        );
    }

    /// Backspace at a block's start merges it with the block above, separator and all — no
    /// byte of either is lost — and the merged source is undoable and redoable (the ticket's
    /// merge and undo boxes).
    #[test]
    fn backspace_at_a_blocks_start_merges_with_the_block_above() {
        let dir = TempDir::new().unwrap();
        let mut rt = rt_over(&dir);

        type_keys(&mut rt, "alpha");
        press(&mut rt, Key::Enter);
        type_keys(&mut rt, "beta");
        press(&mut rt, Key::Home);
        press(&mut rt, Key::Backspace);
        assert_eq!(note_text(&rt), "alpha\n\nbeta", "the merge joined both sources, separator and all");
        assert_eq!(
            element(&rt, "note-edit").edit_range,
            Some([7, 7]),
            "the cursor stays at the byte it sat at, inside the joined source"
        );
        assert!(rt.find("block-1").is_none(), "the block below is gone from the model");

        // The merged source is exactly what autosave writes.
        rt.frame(AUTOSAVE_DEBOUNCE + 0.1);
        let hits = Store::open(dir.path().join("notes.db"), PASSPHRASE)
            .unwrap()
            .search("alpha", 10, unix_now())
            .expect("search runs");
        assert_eq!(hits.len(), 1);
        assert_eq!(
            Store::open(dir.path().join("notes.db"), PASSPHRASE).unwrap().note_source(hits[0].id).unwrap(),
            "alpha\n\nbeta"
        );

        // Undo puts the two blocks back; redo merges them again.
        cmd(&mut rt, 'z');
        assert_eq!(note_text(&rt), "beta", "undo restores the block below, cursor and all");
        assert!(shows(&rt, "text", "alpha"), "the block above renders formatted again");
        assert!(rt.find("block-1").is_some(), "both blocks are back");
        rt.key(KeyEvent { key: Key::Command('z'), mods: Mods { shift: true, ..Mods::default() } });
        rt.frame(1.0 / 60.0);
        assert_eq!(note_text(&rt), "alpha\n\nbeta", "redo merges them again");
    }

    /// Backspace on an empty block between content deletes it, cursor to the end of the block
    /// above; the same backspace deletes an empty block *above*; undo and redo cover both
    /// deletions (the ticket's edge cases and undo boxes).
    #[test]
    fn backspace_deletes_empty_blocks_and_undo_covers_it() {
        let mut rt = rt_over(&TempDir::new().unwrap());
        type_keys(&mut rt, "before");
        press(&mut rt, Key::Enter);
        press(&mut rt, Key::Enter); // an empty block between content
        type_keys(&mut rt, "after");
        assert!(rt.find("block-1").is_some(), "the empty block sits between content");

        // Into the empty block, and its blank run goes away.
        press(&mut rt, Key::Up);
        assert_eq!(note_text(&rt), "", "the cursor crossed into the empty block");
        press(&mut rt, Key::Backspace);
        assert_eq!(note_text(&rt), "before", "the empty block is gone, cursor at the block above's end");
        assert_eq!(element(&rt, "note-edit").edit_range, Some([6, 6]));
        assert!(rt.find("block-2").is_none(), "the block model lost the empty block");

        // Undo restores it, redo deletes it again.
        cmd(&mut rt, 'z');
        assert_eq!(note_text(&rt), "", "undo restores the empty block, cursor in it");
        assert!(rt.find("block-2").is_some(), "all three blocks are back");
        cmd(&mut rt, 'y');
        assert_eq!(note_text(&rt), "before", "Ctrl+Y redoes the deletion");

        // The other side: an empty block above the cursor goes away too.
        cmd(&mut rt, 'z'); // restore the empty block again
        press(&mut rt, Key::Down); // into the block below it
        assert_eq!(note_text(&rt), "after");
        press(&mut rt, Key::Backspace);
        assert_eq!(note_text(&rt), "after", "the empty block above went away, the cursor stayed put");
        assert_eq!(element(&rt, "note-edit").edit_range, Some([0, 0]));
    }

    /// Undo and redo span block splits: typing in the new block undoes first (the editor's
    /// own history), then the split itself — and redo, by Shift+Ctrl+Z or Ctrl+Y, takes the
    /// split again without resurrecting the typing that was undone before it.
    #[test]
    fn undo_and_redo_span_block_splits() {
        let mut rt = rt_over(&TempDir::new().unwrap());
        type_keys(&mut rt, "para one");
        press(&mut rt, Key::Enter);
        type_keys(&mut rt, "para two");

        cmd(&mut rt, 'z');
        assert_eq!(note_text(&rt), "", "the new block's typing undoes first");
        assert!(rt.find("block-1").is_some(), "the split itself is still there");

        cmd(&mut rt, 'z');
        assert_eq!(note_text(&rt), "para one", "the split undoes next, whole blocks");
        assert!(rt.find("block-1").is_none(), "the note is one block again");

        rt.key(KeyEvent { key: Key::Command('z'), mods: Mods { shift: true, ..Mods::default() } });
        rt.frame(1.0 / 60.0);
        assert!(rt.find("block-1").is_some(), "redo takes the split again");
        assert_eq!(note_text(&rt), "", "and the typing undone before it stays undone");

        cmd(&mut rt, 'z'); // undo the split again, then redo it by the other chord
        cmd(&mut rt, 'y');
        assert!(rt.find("block-1").is_some(), "Ctrl+Y redoes the split too");
    }

    /// The empty note stays clean under block operations: Enter splits empty blocks without
    /// losing anything, Backspace deletes them, undo walks the whole chain back and redo
    /// forward (the ticket's edge cases and undo boxes).
    #[test]
    fn an_empty_note_stays_clean_under_block_operations() {
        let mut rt = rt_over(&TempDir::new().unwrap());

        press(&mut rt, Key::Enter);
        press(&mut rt, Key::Enter);
        assert!(rt.find("block-2").is_some(), "Enter on an empty note split two empty blocks");
        press(&mut rt, Key::Backspace);
        press(&mut rt, Key::Backspace);
        assert_eq!(note_text(&rt), "", "the note is one empty block again");
        assert!(rt.find("block-1").is_none());

        cmd(&mut rt, 'z');
        assert!(rt.find("block-1").is_some(), "undo restores the first empty block");
        cmd(&mut rt, 'z');
        assert!(rt.find("block-2").is_some(), "and then the second");
        rt.key(KeyEvent { key: Key::Command('z'), mods: Mods { shift: true, ..Mods::default() } });
        rt.frame(1.0 / 60.0);
        assert!(rt.find("block-2").is_none(), "redo deletes the second again");
        assert_eq!(note_text(&rt), "", "and the note stays clean throughout");
    }

    /// A GFM table edits cleanly as raw source mid-note: the click puts the cursor in the
    /// table block, the edit lands in its source, and leaving the block renders the table
    /// with the edit while every surrounding construct keeps rendering (the ticket).
    #[test]
    fn a_table_edits_cleanly_as_source_without_breaking_the_render() {
        let mut rt = rt_over_source(&TempDir::new().unwrap(), MIXED_NOTE);
        settle(&mut rt);

        // Click the table block's bottom-right: the last row's last byte.
        let [x, y, w, h] = rt.presented("block-3").expect("the rendered table is presented").0;
        rt.pointer_down(x + w * 0.98, y + h * 0.9);
        rt.pointer_up(x + w * 0.98, y + h * 0.9);
        rt.frame(1.0 / 60.0);
        assert_eq!(
            note_text(&rt),
            "| port | notes |\n| ---- | ----- |\n| pier | lanterns |\n| quay | fog |",
            "the table block holds its raw source under the cursor"
        );

        // The edit lands inside the last cell: a Left steps back over its closing pipe, and
        // the typed word joins the cell the way a table's reader expects.
        press(&mut rt, Key::Left);
        type_keys(&mut rt, "tonight");
        assert!(shows(&rt, "heading", "harbor lights"), "the heading above still renders");
        assert!(rt.elements().into_iter().any(|e| e.role == "code"), "the fence below still renders");
        assert!(shows(&rt, "text", "the tide keeps its own list."), "the quote below still renders");

        // Leaving the block renders the table again, the edit in it.
        let (hx, hy) = rt.find("block-0").expect("the heading is findable");
        rt.pointer_down(hx, hy);
        rt.pointer_up(hx, hy);
        rt.frame(1.0 / 60.0);
        settle(&mut rt);
        assert!(rt.elements().into_iter().any(|e| e.role == "table"), "the table renders again");
        assert!(shows(&rt, "text", "fog tonight"), "the edited cell carries the edit");
        assert!(shows(&rt, "text", "pier"), "and the untouched cells are as they were");
    }

    /// A fenced code block edits cleanly as raw source mid-note: the cursor lands on the
    /// clicked code line, the edit lands in the source, and leaving the block renders the
    /// fence with the edit while the surrounding constructs keep rendering (the ticket).
    #[test]
    fn a_fence_edits_cleanly_as_source_without_breaking_the_render() {
        let mut rt = rt_over_source(&TempDir::new().unwrap(), MIXED_NOTE);
        settle(&mut rt);

        // Click the fence block's right side at the println line's height.
        let [x, y, w, h] = rt.presented("block-4").expect("the rendered fence is presented").0;
        rt.pointer_down(x + w * 0.98, y + h * 0.5);
        rt.pointer_up(x + w * 0.98, y + h * 0.5);
        rt.frame(1.0 / 60.0);
        assert_eq!(
            note_text(&rt),
            "```rust\nfn main() {\n    println!(\"harbor\");\n}\n```",
            "the fence block holds its raw source under the cursor"
        );

        // The edit lands on the clicked code line, in the raw source.
        type_keys(&mut rt, " // lit");
        assert_eq!(
            note_text(&rt),
            "```rust\nfn main() {\n    println!(\"harbor\"); // lit\n}\n```"
        );
        assert!(rt.elements().into_iter().any(|e| e.role == "table"), "the table above still renders");
        assert!(shows(&rt, "text", "the tide keeps its own list."), "the quote below still renders");

        // Leaving the block renders the fence again, the edit in it.
        let (hx, hy) = rt.find("block-0").expect("the heading is findable");
        rt.pointer_down(hx, hy);
        rt.pointer_up(hx, hy);
        rt.frame(1.0 / 60.0);
        settle(&mut rt);
        assert!(rt.elements().into_iter().any(|e| e.role == "code"), "the fence renders again");
        assert!(shows_containing(&rt, "text", "// lit"), "the edited code line carries the edit");
    }

    /// The unclosed fence at the end of the file stays clean: the click puts the cursor in
    /// its block, Enter keeps breaking lines while it is open, typing the closer closes it,
    /// and the next Enter starts a new block — the note's source round-trips whole (the
    /// ticket's edge cases).
    #[test]
    fn an_unclosed_fence_at_the_files_end_edits_cleanly() {
        let dir = TempDir::new().unwrap();
        let mut rt = rt_over_source(&dir, "para\n\n```rust\ncode\n");
        settle(&mut rt);

        // Click into the open fence: its block runs to the file's end, trailing newline and
        // all, and Enter keeps breaking lines because the fence is still taking code.
        let (_, fy) = rt.find("block-1").expect("the open fence's block is findable");
        rt.pointer_down(320.0, fy);
        rt.pointer_up(320.0, fy);
        rt.frame(1.0 / 60.0);
        assert_eq!(note_text(&rt), "```rust\ncode\n", "the unclosed fence holds everything past it");
        press(&mut rt, Key::End);
        press(&mut rt, Key::Enter);
        assert_eq!(note_text(&rt), "```rust\ncode\n\n", "Enter inside an open fence breaks its line");

        // Typing the closer closes it — on its own line, since the block's own last byte is
        // the newline the open fence swallowed. Down then reaches the block's true end, and
        // Enter starts a new block instead of breaking the line.
        type_keys(&mut rt, "```");
        assert!(note_text(&rt).ends_with("\n```\n"), "the closer sits on its own line");
        press(&mut rt, Key::Down);
        press(&mut rt, Key::End);
        press(&mut rt, Key::Enter);
        assert_eq!(note_text(&rt), "", "the fence closed: Enter starts a new block");
        assert!(rt.find("block-2").is_some(), "the new block exists after the fence");
        assert!(rt.elements().into_iter().any(|e| e.role == "code"), "the closed fence renders");

        // And the whole edited source round-trips through the store.
        rt.frame(AUTOSAVE_DEBOUNCE + 0.1);
        let hits = Store::open(dir.path().join("notes.db"), PASSPHRASE)
            .unwrap()
            .search("code", 10, unix_now())
            .expect("search runs");
        assert_eq!(hits.len(), 1);
        assert_eq!(
            Store::open(dir.path().join("notes.db"), PASSPHRASE).unwrap().note_source(hits[0].id).unwrap(),
            "para\n\n```rust\ncode\n```\n\n\n",
            "the unclosed fence's whole session round-trips byte for byte"
        );
    }

    /// File mode's full app over a `.md` file in a fresh temp directory (ticket 06): the
    /// file's source on disk, the store beside it for the Palette's database reads — never a
    /// mock (spec, "Testing Decisions").
    fn rt_over_file(dir: &TempDir, name: &str, source: &str) -> Runtime<State> {
        let file = dir.path().join(name);
        std::fs::write(&file, source).expect("the note file is written");
        let state =
            State::open_file(&file, &dir.path().join("notes.db"), PASSPHRASE).expect("the file opens as the buffer");
        rt_with(state, typography::WINDOW)
    }

    /// What the `.md` file on disk holds right now.
    fn file_bytes(dir: &TempDir, name: &str) -> String {
        std::fs::read_to_string(dir.path().join(name)).expect("the note file is on disk")
    }

    /// The store beside a file-mode session, for asserting what SQLite holds.
    fn file_session_store(dir: &TempDir) -> Store {
        Store::open(dir.path().join("notes.db"), PASSPHRASE).expect("the store opens")
    }

    /// A path argument opens the file as the buffer: an edit autosaves back into the file,
    /// atomically and byte for byte — frontmatter untouched — and no database write occurs
    /// while the file buffer is open (ticket 06's first box).
    #[test]
    fn file_mode_saves_edits_back_to_the_file_and_never_writes_the_database() {
        let dir = TempDir::new().unwrap();
        // A database note seeded first: the session must leave it exactly as it is.
        let seed = file_session_store(&dir);
        let seeded = seed
            .save_note("# a database note\n\nuntouched.\n", 1_700_000_000.0)
            .expect("the seeded note saves");
        drop(seed);

        let source = "---\ntitle: wax tablets\ntags: [capture]\nauthor: raz\n---\n\n# wax tablets\n\nwipe, write, wipe.\n";
        let mut rt = rt_over_file(&dir, "note.md", source);

        // The file's whole source is the buffer: the frontmatter block holds the cursor, raw
        // and verbatim under it.
        assert_eq!(note_text(&rt), "---\ntitle: wax tablets\ntags: [capture]\nauthor: raz\n---");

        // Click into the body block and edit it.
        settle(&mut rt);
        let (x, y) = rt.find("block-2").expect("the body block is findable");
        rt.pointer_down(x, y);
        rt.pointer_up(x, y);
        rt.frame(1.0 / 60.0);
        assert_eq!(note_text(&rt), "wipe, write, wipe.", "the click put the cursor in the body block");
        press(&mut rt, Key::End);
        type_keys(&mut rt, " again");

        rt.frame(0.1); // inside the debounce
        assert_eq!(file_bytes(&dir, "note.md"), source, "before the debounce, the file is as it was");

        rt.frame(AUTOSAVE_DEBOUNCE + 0.1);
        assert_eq!(
            file_bytes(&dir, "note.md"),
            "---\ntitle: wax tablets\ntags: [capture]\nauthor: raz\n---\n\n# wax tablets\n\nwipe, write, wipe. again\n",
            "the debounced save landed in the file, byte for byte — frontmatter and all"
        );

        // SQLite was never written: the seed is the store's one note, exactly as it was.
        let store = file_session_store(&dir);
        assert_eq!(store.note_count().expect("the count reads"), 1, "the file-mode session wrote no note");
        assert_eq!(
            store.note_source(seeded).expect("the seeded note reads back"),
            "# a database note\n\nuntouched.\n"
        );
    }

    /// `Ctrl+S` forces the file-mode write at once, and the session's end flushes whatever the
    /// debounce had not — the file's own two save paths (ticket 06's first box).
    #[test]
    fn ctrl_s_and_the_sessions_end_flush_the_file_mode_buffer() {
        let dir = TempDir::new().unwrap();
        let mut rt = rt_over_file(&dir, "note.md", "para one\n");
        press(&mut rt, Key::End); // the loaded buffer's cursor sits at its first byte

        type_keys(&mut rt, " and more");
        rt.frame(0.1); // inside the debounce
        assert_eq!(file_bytes(&dir, "note.md"), "para one\n", "nothing is written yet");

        cmd(&mut rt, 's');
        assert_eq!(file_bytes(&dir, "note.md"), "para one and more\n", "Ctrl+S writes the file at once");

        type_keys(&mut rt, "!");
        rt.frame(0.1); // the debounce has not passed again
        drop(rt); // the session ends
        assert_eq!(file_bytes(&dir, "note.md"), "para one and more!\n", "the session's end flushes the file");

        // And the session never wrote a note to the store.
        assert_eq!(file_session_store(&dir).note_count().expect("the count reads"), 0);
    }

    /// The Palette still works over database notes while the file buffer is open, and
    /// switching to one flushes the file first; the session that follows writes where the file
    /// session never did (ticket 06's third box).
    #[test]
    fn the_palette_opens_database_notes_and_switching_flushes_the_file_first() {
        let dir = TempDir::new().unwrap();
        let seed = file_session_store(&dir);
        let seeded =
            seed.save_note("# harbor lights\n\nships after dark.\n", 1_700_000_000.0).expect("the seeded note saves");
        drop(seed);

        let mut rt = rt_over_file(&dir, "note.md", "para one\n");
        press(&mut rt, Key::End); // the loaded buffer's cursor sits at its first byte
        type_keys(&mut rt, " more");
        rt.frame(0.1); // inside the debounce: the file buffer is dirty, nothing written yet

        cmd(&mut rt, 'p');
        type_keys(&mut rt, "harbor");
        assert_eq!(
            element(&rt, "palette-row-0").label.as_deref(),
            Some("harbor lights"),
            "the Palette lists database notes while the file buffer is open"
        );
        press(&mut rt, Key::Enter);

        assert_eq!(file_bytes(&dir, "note.md"), "para one more\n", "the switch flushed the file first");
        assert!(rt.find("palette").is_none(), "the Palette closed on the switch");
        assert_eq!(note_text(&rt), "# harbor lights", "the chosen database note is the one open");

        // The buffer the switch landed in is the store's: an edit saves into SQLite, and the
        // file keeps its own last write.
        press(&mut rt, Key::End);
        type_keys(&mut rt, " tonight");
        rt.frame(0.1); // the debounce clock starts, as it does after any typing
        rt.frame(AUTOSAVE_DEBOUNCE + 0.1);
        let store = file_session_store(&dir);
        assert_eq!(
            store.note_source(seeded).expect("the chosen note reads back"),
            "# harbor lights tonight\n\nships after dark.\n",
            "the store session's edit saved into the database"
        );
        assert_eq!(file_bytes(&dir, "note.md"), "para one more\n", "the file was not written again");
        assert_eq!(store.note_count().expect("the count reads"), 1);
    }

    /// A missing path is an error the caller surfaces, never a fabricated buffer — and it is
    /// answered before the store is even opened (ticket 06's fourth box).
    #[test]
    fn a_missing_path_is_a_clean_error_never_a_buffer() {
        let dir = TempDir::new().unwrap();
        let missing = dir.path().join("no-such-note.md");

        let err = match State::open_file(&missing, &dir.path().join("notes.db"), PASSPHRASE) {
            Ok(_) => panic!("the missing path errors, never a buffer"),
            Err(e) => e,
        };
        assert_eq!(err.kind(), std::io::ErrorKind::NotFound);
        assert!(!missing.exists(), "no file was fabricated for it");
        assert!(!dir.path().join("notes.db").exists(), "the store was never opened on the way");
    }

    /// Seeds `sources` into the store at `dir`, one per `(source, clock)` pair: the All Notes
    /// tests read them back through a fresh session over it.
    fn seed_notes(dir: &TempDir, seeds: &[(&str, f64)]) {
        let store = Store::open(dir.path().join("notes.db"), PASSPHRASE).expect("the seeding store opens");
        for (source, clock) in seeds {
            store.save_note(source, *clock).expect("the seeded note saves");
        }
    }

    /// Ctrl+O opens the All Notes table (ticket 09): full-window, ruled rows most recently
    /// edited first — each carrying its two-digit rank in the outer margin, its title, its
    /// `#tag`s and its edited date in the absolute short form — the lanes in order, the
    /// edited date at the window's right gutter, and the first row selected on the design's
    /// elevated surface.
    #[test]
    fn ctrl_o_opens_the_all_notes_table_with_rank_title_tags_and_edited() {
        let dir = TempDir::new().unwrap();
        let now = unix_now();
        seed_notes(
            &dir,
            &[
                ("# harbor lights\n\nships after dark keep their own weather.\n", now),
                (
                    "---\ntitle: wax tablets\ntags: [capture, quick]\n---\n\nwipe, write, wipe.\n",
                    now - 2.0 * 86_400.0,
                ),
            ],
        );

        let mut rt = rt_over(&dir);
        cmd(&mut rt, 'o');
        assert!(rt.find("all-notes").is_some(), "Ctrl+O opens the All Notes table");
        assert!(rt.find("notes-filter").is_some(), "the filter sits under the head strip");
        assert!(rt.find("notes-columns").is_some(), "the column header rules the rows below it");

        assert_eq!(
            element(&rt, "notes-row-0").label.as_deref(),
            Some("harbor lights"),
            "the most recently edited note leads the table"
        );
        assert_eq!(
            element(&rt, "notes-row-rank-0").text.as_deref(),
            Some("01"),
            "the first row's rank is its place in recency's order"
        );
        assert_eq!(element(&rt, "notes-row-title-0").text.as_deref(), Some("harbor lights"));
        assert!(rt.find("notes-row-tags-0").is_none(), "a note without tags shows an empty lane");
        assert_eq!(
            element(&rt, "notes-row-date-0").text.as_deref(),
            Some(short_date(now).as_str()),
            "a wide window shows the absolute short form"
        );
        let chosen = rt.state.theme.kit().c.layer_01;
        assert_eq!(element(&rt, "notes-row-0").fill, chosen, "the first row is selected when the table opens");
        assert_ne!(element(&rt, "notes-row-1").fill, chosen, "and only the first");

        assert_eq!(element(&rt, "notes-row-1").label.as_deref(), Some("wax tablets"));
        assert_eq!(element(&rt, "notes-row-rank-1").text.as_deref(), Some("02"));
        assert_eq!(
            element(&rt, "notes-row-date-1").text.as_deref(),
            Some(short_date(now - 2.0 * 86_400.0).as_str())
        );
        assert_eq!(
            element(&rt, "notes-row-tags-1").text.as_deref(),
            Some("#capture #quick"),
            "the frontmatter tags read back as the row's tag column"
        );
        assert!(rt.find("notes-row-2").is_none(), "every note is on the table, and nothing beyond them");

        // The lanes read left to right — rank, title, tags, edited date at the window's
        // right gutter — and the column header sits over the title's lane.
        let x = |key: &str| rt.presented(key).unwrap_or_else(|| panic!("{key} is presented")).0[0];
        assert!(
            x("notes-row-rank-1") < x("notes-row-title-1"),
            "the rank sits in its own gutter left of the title"
        );
        assert!(x("notes-row-title-1") < x("notes-row-tags-1"), "the tags sit in their own column");
        let date = rt.presented("notes-row-date-1").expect("the edited date is presented").0;
        assert!(
            (date[0] + date[2] - (typography::WINDOW.0 - 12.0)).abs() < 0.5,
            "the edited date ends at the window's right gutter"
        );
        assert!(
            (x("notes-col-title") - x("notes-row-title-1")).abs() < 0.5,
            "the header's `title` sits over the title column"
        );
        assert!(
            (x("notes-col-tags") - x("notes-row-tags-1")).abs() < 0.5,
            "the header's `tags` sits over the tags column"
        );
    }
    /// The list is most-recently-updated first, and the fuzzy filter narrows it live,
    /// keystroke by keystroke, by the same FTS the Palette searches (ticket 07's second box).
    #[test]
    fn the_list_is_recent_first_and_the_filter_narrows_live() {
        let dir = TempDir::new().unwrap();
        let now = unix_now();
        seed_notes(
            &dir,
            &[
                ("# oldest\n", now - 3.0 * 86_400.0),
                ("# newest wax\n", now),
                ("prose about wax seals\n", now - 60.0),
            ],
        );

        let mut rt = rt_over(&dir);
        cmd(&mut rt, 'o');
        assert_eq!(element(&rt, "notes-row-0").label.as_deref(), Some("newest wax"), "most recently updated first");
        assert_eq!(element(&rt, "notes-row-1").label.as_deref(), Some("prose about wax seals"));
        assert_eq!(element(&rt, "notes-row-2").label.as_deref(), Some("oldest"), "and the oldest note last");

        // Typing narrows the rows live: the non-matching note goes, and the table keeps its
        // own order — most recently edited first, the rank never the FTS's importance.
        type_keys(&mut rt, "wax");
        assert_eq!(element(&rt, "notes-row-0").label.as_deref(), Some("newest wax"), "the most recently edited match leads");
        assert_eq!(element(&rt, "notes-row-1").label.as_deref(), Some("prose about wax seals"), "the older match follows");
        assert!(rt.find("notes-row-2").is_none(), "the note that does not match is narrowed away");

        // Another term narrows once more: only the note with an `se…` word in it stays.
        type_keys(&mut rt, " se");
        assert_eq!(
            element(&rt, "notes-row-0").label.as_deref(),
            Some("prose about wax seals"),
            "the second term narrowed the list to its one match"
        );
        assert!(rt.find("notes-row-1").is_none(), "nothing else is left");

        // And a filter nothing matches says so.
        type_keys(&mut rt, "zz");
        assert!(rt.find("notes-row-0").is_none());
        assert!(shows(&rt, "text", "no matches"), "the empty list says why it is empty");
    }

    /// Enter opens the chosen row's note in Focus mode, and Esc returns to the note exactly as
    /// it was (ticket 07's third box).
    #[test]
    fn enter_opens_the_note_and_esc_returns_to_where_you_were() {
        let dir = TempDir::new().unwrap();
        let now = unix_now();
        seed_notes(&dir, &[("# wax tablets\n\nwipe, write, wipe.\n", now)]);

        let mut rt = rt_over(&dir);
        type_keys(&mut rt, "a note in progress");

        cmd(&mut rt, 'o');
        assert!(rt.find("all-notes").is_some(), "the list opens over the note in progress");
        rt.key(KeyEvent { key: Key::Escape, mods: Mods::default() });
        rt.frame(1.0 / 60.0);
        assert!(rt.find("all-notes").is_none(), "Esc closes the list");
        assert_eq!(note_text(&rt), "a note in progress", "Esc returns to where you were — the note untouched");

        cmd(&mut rt, 'o');
        rt.key(KeyEvent { key: Key::Enter, mods: Mods::default() });
        rt.frame(1.0 / 60.0);
        assert!(rt.find("all-notes").is_none(), "Enter opens the chosen note and the list closes");
        assert_eq!(note_text(&rt), "# wax tablets", "the opened note's first block shows raw source under the cursor");
        assert!(shows(&rt, "text", "wipe, write, wipe."), "the rest of it renders formatted");
        press(&mut rt, Key::End);
        type_keys(&mut rt, "!");
        assert_eq!(note_text(&rt), "# wax tablets!", "and the opened note is editable, the caret in it");
    }

    /// Down moves the selection from the filter into the rows and Up moves it back, Enter
    /// opens the row the keyboard chose, and a click opens the row it landed on — the
    /// table's two hands, like the Palette's (ticket 09's third box).
    #[test]
    fn the_arrows_move_the_selection_and_enter_or_a_click_opens_its_note() {
        let dir = TempDir::new().unwrap();
        let now = unix_now();
        seed_notes(&dir, &[("# first\n", now), ("# second\n", now - 60.0)]);

        let mut rt = rt_over(&dir);
        cmd(&mut rt, 'o');
        assert_eq!(element(&rt, "notes-row-0").label.as_deref(), Some("first"), "the most recently edited note leads");
        assert_eq!(selected_row(&rt), Some(0), "the first row is selected when the table opens");

        press(&mut rt, Key::Down);
        settle(&mut rt); // the selection's fill color settles
        assert_eq!(selected_row(&rt), Some(1), "Down moved the selection to the second row's key");
        let chosen = rt.state.theme.kit().c.layer_01;
        assert_eq!(element(&rt, "notes-row-1").fill, chosen, "the selected row sits on the design's elevated surface");
        assert_ne!(element(&rt, "notes-row-0").fill, chosen, "and only it");

        press(&mut rt, Key::Up);
        settle(&mut rt);
        assert_eq!(selected_row(&rt), Some(0), "Up moved the selection back to the first row's key");
        press(&mut rt, Key::Down);
        settle(&mut rt);
        assert_eq!(selected_row(&rt), Some(1), "Down moved it again");

        rt.key(KeyEvent { key: Key::Enter, mods: Mods::default() });
        rt.frame(1.0 / 60.0);
        assert!(rt.find("all-notes").is_none(), "Enter opens the selected row");
        assert_eq!(note_text(&rt), "# second", "the selected row's note is the one open");

        cmd(&mut rt, 'o');
        let (x, y) = rt.find("notes-row-0").expect("the first row is findable");
        rt.pointer_down(x, y);
        rt.pointer_up(x, y);
        rt.frame(1.0 / 60.0);
        assert!(rt.find("all-notes").is_none(), "the click opened the row it landed on");
        assert_eq!(note_text(&rt), "# first", "the clicked row's note is the one open");
    }

    /// The filter keeps the typing focus while the selection sits on a row (ticket 09):
    /// characters always go to the query, and every keystroke re-filters the rows and
    /// returns the selection to the first of them.
    #[test]
    fn typing_re_filters_from_whichever_row_is_selected() {
        let dir = TempDir::new().unwrap();
        let now = unix_now();
        seed_notes(
            &dir,
            &[
                ("# newest wax\n", now),
                ("# older wax seals\n", now - 60.0),
                ("# harbor lights\n", now - 2.0 * 60.0),
            ],
        );

        let mut rt = rt_over(&dir);
        cmd(&mut rt, 'o');
        press(&mut rt, Key::Down);
        settle(&mut rt);
        assert_eq!(selected_row(&rt), Some(1), "the selection sits on the second row");

        type_keys(&mut rt, "wax");
        assert!(rt.find("notes-row-2").is_none(), "the note that does not match is narrowed away");
        assert_eq!(selected_row(&rt), Some(0), "the first row of the narrowed table is the selected one again");
        assert_eq!(element(&rt, "notes-row-0").label.as_deref(), Some("newest wax"), "the query holds the typed characters");
        assert_eq!(
            element(&rt, "notes-foot-count").text.as_deref(),
            Some("2 notes"),
            "the foot counts what the query listed"
        );
        rt.key(KeyEvent { key: Key::Enter, mods: Mods::default() });
        rt.frame(1.0 / 60.0);
        assert_eq!(note_text(&rt), "# newest wax", "Enter opens the row the query re-selected");
    }

    /// Under [`typography::TABLE_FOLD`] points of window width (ticket 09's fourth box): the
    /// tag folds inline after the title — no tags column or its header — the edited date
    /// goes relative, and the rank keeps its margin at every width.
    #[test]
    fn a_narrow_window_folds_the_tag_inline_and_keeps_the_rank() {
        let dir = TempDir::new().unwrap();
        let now = unix_now();
        seed_notes(
            &dir,
            &[
                ("# harbor lights\n", now),
                (
                    "---\ntitle: wax tablets\ntags: [capture, quick]\n---\n\nwipe, write, wipe.\n",
                    now - 2.0 * 86_400.0,
                ),
            ],
        );

        let mut rt =
            rt_with(State::open(&dir.path().join("notes.db"), PASSPHRASE), typography::MIN_WINDOW);
        cmd(&mut rt, 'o');
        settle(&mut rt); // the fold reads the surface's laid-out width, which settles on open

        assert_eq!(
            element(&rt, "notes-row-date-1").text.as_deref(),
            Some("2 d ago"),
            "the narrow window's edited date is the relative form"
        );
        assert!(rt.find("notes-col-tags").is_none(), "the tags column is folded away, header and all");
        assert_eq!(
            element(&rt, "notes-row-tags-1").text.as_deref(),
            Some("#capture #quick"),
            "the tag still rides the row"
        );

        // The tag sits inline, on the title's own line and after it; the rank keeps its
        // margin — the one lane that never folds.
        let title = rt.presented("notes-row-title-1").expect("the title is presented").0;
        let tag = rt.presented("notes-row-tags-1").expect("the tag is presented").0;
        let rank = rt.presented("notes-row-rank-1").expect("the rank is presented").0;
        assert!(rank[0] < title[0], "the rank keeps its gutter left of the title");
        assert!(
            tag[1] < title[1] + title[3] && title[1] < tag[1] + tag[3],
            "the tag rides the title's own line, inline"
        );
        assert!(title[0] < tag[0], "and after it");
    }

    /// An empty store's list says so, and no other chord opens a surface over the open list
    /// until Esc closes it.
    #[test]
    fn an_empty_list_says_so_and_holds_the_window_until_esc() {
        let mut rt = rt_over(&TempDir::new().unwrap());

        cmd(&mut rt, 'o');
        assert!(shows(&rt, "text", "no notes yet"), "the empty store's list says so");

        cmd(&mut rt, 'p');
        assert!(rt.find("palette").is_none(), "no chord opens another surface over the list");
        rt.key(KeyEvent { key: Key::Text("?".into()), mods: Mods::default() });
        rt.frame(1.0 / 60.0);
        assert!(rt.find("keymap-overlay").is_none(), "not even the keymap overlay's key");

        rt.key(KeyEvent { key: Key::Escape, mods: Mods::default() });
        rt.frame(1.0 / 60.0);
        assert!(rt.find("all-notes").is_none(), "Esc still closes the list");
        assert_eq!(note_text(&rt), "", "and the blank note is where the caret returns");
    }

    /// The note column holds its measure (ticket 09): a wide window centres it with equal
    /// gutters, the default window frames it, and a window narrower than the measure shrinks
    /// it edge to edge — the margins chosen, not defaulted.
    #[test]
    fn the_note_column_holds_its_measure_against_the_window() {
        let source = "# wax tablets\n\nwipe, write, wipe.\n";
        let wide = (1200.0, 800.0);

        let dir = TempDir::new().unwrap();
        let store = Store::open(dir.path().join("notes.db"), PASSPHRASE).unwrap();
        let mut rt = rt_with(State::over(store, source), wide);
        settle(&mut rt);
        let [x, _, w, _] = rt.presented("blocks").expect("the note column is presented").0;
        assert_eq!(w, typography::MEASURE, "the column keeps its measure however wide the window");
        assert_eq!(x, (wide.0 - typography::MEASURE) / 2.0, "a wide window centres it with equal gutters");
        drop(rt);

        let mut rt = rt_over_source(&TempDir::new().unwrap(), source);
        settle(&mut rt);
        let [x, _, w, _] = rt.presented("blocks").expect("the note column is presented").0;
        assert_eq!(w, typography::MEASURE, "the default window frames the whole measure");
        assert_eq!(x, (typography::WINDOW.0 - typography::MEASURE) / 2.0, "with equal gutters");
        drop(rt);

        let dir = TempDir::new().unwrap();
        let store = Store::open(dir.path().join("notes.db"), PASSPHRASE).unwrap();
        let mut rt = rt_with(State::over(store, source), typography::MIN_WINDOW);
        settle(&mut rt);
        let [x, _, w, _] = rt.presented("blocks").expect("the note column is presented").0;
        assert_eq!((x, w), (0.0, typography::MIN_WINDOW.0), "a narrower window takes the measure edge to edge");
    }

    /// The headings step a deliberate ladder — every level taller than the one under it, the
    /// body between them at its own 24-point rhythm (ticket 09's hierarchy).
    #[test]
    fn headings_step_a_deliberate_hierarchy() {
        let source = "# one\n\n## two\n\n### three\n\n#### four\n\nbody text\n\ntail\n";
        let dir = TempDir::new().unwrap();
        let store = Store::open(dir.path().join("notes.db"), PASSPHRASE).unwrap();
        let mut state = State::over(store, source);
        // The cursor lands in the tail block, so every heading and the body render formatted.
        state.focus_block(5, 0);
        let mut rt = rt_with(state, typography::WINDOW);
        settle(&mut rt);

        let height = |t: &str| info_of(&rt, "heading", t).rect[3];
        let [h1, h2, h3, h4] = ["one", "two", "three", "four"].map(height);
        assert!(h1 > h2, "the h1 steps over the h2: {h1} > {h2}");
        assert!(h2 > h3, "the h2 steps over the h3: {h2} > {h3}");
        assert!(h3 > h4, "the h3 steps over the muted h4 rung: {h3} > {h4}");
        assert_eq!(
            info_of(&rt, "text", "body text").rect[3],
            note_style().line_px(),
            "the body keeps its own 24-point rhythm"
        );
    }

    /// Code edits in the mono family (ticket 09): the same source line, held under the
    /// cursor inside a fence, lays its caret where IBM Plex Mono's advances put it — a sans
    /// fallback would lay it exactly where the prose block's caret sits. The Runtime drives
    /// through the app's own text system, so this is the wiring the window uses.
    #[test]
    fn code_edits_in_the_mono_family() {
        assert_eq!(rt_over(&TempDir::new().unwrap()).text.families(), typography::FAMILIES,
            "the tests drive the app through its shipped sans and mono slots");

        let line = "fn main() {}";
        let source = format!("{line}\n\n```rust\n{line}\n```\n");
        let dir = TempDir::new().unwrap();

        let store = Store::open(dir.path().join("notes.db"), PASSPHRASE).unwrap();
        let mut state = State::over(store, &source);
        state.focus_block(0, line.len()); // the caret at the prose line's end
        let mut rt = rt_with(state, typography::WINDOW);
        settle(&mut rt);
        let prose_x = element(&rt, "note-edit").caret.expect("the prose caret shows")[0];
        drop(rt);

        let store = Store::open(dir.path().join("notes.db"), PASSPHRASE).unwrap();
        let mut state = State::over(store, &source);
        let fence_caret = "```rust\n".len() + line.len(); // the same line, inside the fence
        state.focus_block(1, fence_caret);
        let mut rt = rt_with(state, typography::WINDOW);
        settle(&mut rt);
        let mono_x = element(&rt, "note-edit").caret.expect("the fence's caret shows")[0];

        assert!(
            mono_x > prose_x + 10.0,
            "the fence's source edits in the mono: its caret sits at {mono_x}, the prose's at {prose_x}"
        );
    }

    /// Nothing overflows at the minimum window (ticket 09): the status line spans it whole,
    /// the note column shrinks edge to edge, and the Palette and the All Notes list fit inside
    /// it — no clipped chrome on any surface.
    #[test]
    fn every_surface_fits_the_minimum_window() {
        let (w, h) = typography::MIN_WINDOW;
        let dir = TempDir::new().unwrap();
        seed_notes(&dir, &[("# wax tablets\n\nwipe, write, wipe.\n", unix_now())]);
        let mut rt = rt_with(State::open(&dir.path().join("notes.db"), PASSPHRASE), (w, h));
        settle(&mut rt);

        let status = rt.presented("status-line").expect("the status line is presented").0;
        assert_eq!(status, [0.0, h - STATUS_LINE_HEIGHT, w, STATUS_LINE_HEIGHT], "the status line spans the minimum whole");
        let blocks = rt.presented("blocks").expect("the note column is presented").0;
        assert_eq!((blocks[0], blocks[2]), (0.0, w), "the note column shrinks edge to edge");

        let fits = |rect: [f32; 4]| {
            let [x, y, ew, eh] = rect;
            x >= 0.0 && y >= 0.0 && x + ew <= w + 0.5 && y + eh <= h + 0.5
        };

        cmd(&mut rt, 'p');
        settle(&mut rt);
        assert!(fits(rt.presented("palette").expect("the Palette is presented").0), "the Palette fits");
        type_keys(&mut rt, "wax");
        settle(&mut rt);
        assert!(fits(rt.presented("palette-row-0").expect("the Palette's first hit is presented").0), "and its hits do");
        rt.key(KeyEvent { key: Key::Escape, mods: Mods::default() });
        rt.frame(1.0 / 60.0);

        cmd(&mut rt, 'o');
        settle(&mut rt);
        assert!(fits(rt.presented("all-notes").expect("the list is presented").0), "the All Notes list fits");
        assert!(fits(rt.presented("notes-filter").expect("the filter is presented").0), "its filter does");
        assert!(fits(rt.presented("notes-row-0").expect("the first row is presented").0), "and its rows do");
        rt.key(KeyEvent { key: Key::Escape, mods: Mods::default() });
        rt.frame(1.0 / 60.0);

        // The Outline pane fits the minimum too (ticket 10): a fixed strip, its rows inside it.
        rt.key(KeyEvent { key: Key::Command('o'), mods: Mods { shift: true, ..Mods::default() } });
        settle(&mut rt);
        let pane = rt.presented("outline").expect("the pane is presented").0;
        assert!(fits(pane), "the pane fits the minimum window");
        assert_eq!(pane[2], OUTLINE_WIDTH, "a fixed strip beside the note");
        assert!(
            fits(rt.presented("outline-rows").expect("the pane's list is presented").0),
            "and the quiet pane it holds over a blank note does"
        );
    }

    /// Presses the Outline pane's toggle chord (Ctrl+Shift+O) and commits the frame.
    fn toggle_outline(rt: &mut Runtime<State>) {
        rt.key(KeyEvent { key: Key::Command('o'), mods: Mods { shift: true, ..Mods::default() } });
        rt.frame(1.0 / 60.0);
    }

    /// `Ctrl+Shift+O` toggles the Outline pane open and closed — the note never receives the
    /// chord — and Esc closes it, like every other surface (ticket 10's toggle box).
    #[test]
    fn ctrl_shift_o_toggles_the_outline_pane_and_esc_closes_it() {
        let mut rt = rt_over_source(&TempDir::new().unwrap(), OUTLINE_NOTE);
        assert!(rt.find("outline").is_none(), "the pane starts closed: Focus mode is sidebars-free");

        toggle_outline(&mut rt);
        assert!(rt.find("outline").is_some(), "Ctrl+Shift+O opens the pane");
        assert_eq!(note_text(&rt), "# harbor lights", "the chord never lands in the note");

        toggle_outline(&mut rt);
        assert!(rt.find("outline").is_none(), "the same chord closes it again");

        // And plain Ctrl+O still opens the All Notes list, never the pane.
        cmd(&mut rt, 'o');
        assert!(rt.find("all-notes").is_some(), "plain Ctrl+O keeps opening the All Notes list");
        rt.key(KeyEvent { key: Key::Escape, mods: Mods::default() });
        rt.frame(1.0 / 60.0);

        toggle_outline(&mut rt);
        rt.key(KeyEvent { key: Key::Escape, mods: Mods::default() });
        rt.frame(1.0 / 60.0);
        assert!(rt.find("outline").is_none(), "Esc closes the pane too");
        press(&mut rt, Key::End);
        type_keys(&mut rt, "!");
        assert_eq!(note_text(&rt), "# harbor lights!", "and the caret is back in the note");
    }

    /// The pane sits beside the note as a fixed-width strip: the note gives up that much width
    /// while the pane is open and takes the window whole again once it is closed.
    #[test]
    fn the_pane_sits_beside_the_note_and_the_note_takes_the_rest() {
        let mut rt = rt_over_source(&TempDir::new().unwrap(), OUTLINE_NOTE);
        let (w, h) = typography::WINDOW;
        settle(&mut rt);
        assert_eq!(
            rt.presented("note").expect("the note is presented").0,
            [0.0, 0.0, w, h - STATUS_LINE_HEIGHT],
            "with the pane closed the note takes the window whole"
        );

        toggle_outline(&mut rt);
        settle(&mut rt);
        assert_eq!(
            rt.presented("outline").expect("the pane is presented").0,
            [w - OUTLINE_WIDTH, 0.0, OUTLINE_WIDTH, h - STATUS_LINE_HEIGHT],
            "the pane is the side strip at the window's right"
        );
        // The note keeps the room the pane left — to the layout's rounding, not the point.
        let [nx, _, nw, nh] = rt.presented("note").expect("the note is presented").0;
        assert_eq!((nx, nh), (0.0, h - STATUS_LINE_HEIGHT), "the note keeps its edges and height");
        assert!((nw - (w - OUTLINE_WIDTH)).abs() < 0.5, "and the pane's width: it keeps {nw} of {w}");
    }

    /// The pane lists the note's headings by level — each one indented a chosen step past the
    /// level above it — and nothing else lists (ticket 10's first box).
    #[test]
    fn the_pane_lists_the_headings_by_level_indented() {
        let mut rt = rt_over_source(&TempDir::new().unwrap(), OUTLINE_NOTE);
        toggle_outline(&mut rt);
        settle(&mut rt);

        let shown = ["harbor lights", "the pier", "lantern check", "the quay"];
        for (i, shown) in shown.iter().enumerate() {
            assert_eq!(element(&rt, &format!("outline-row-{i}")).label.as_deref(), Some(*shown), "row {i} names its heading");
            assert_eq!(element(&rt, &format!("outline-text-{i}")).text.as_deref(), Some(*shown), "and shows its text");
        }
        assert!(rt.find("outline-row-4").is_none(), "the note's other blocks never list");

        // Each level sits one step past the one above, and a level returns to its own step.
        let x = |rt: &Runtime<State>, i: usize| rt.presented(&format!("outline-text-{i}")).unwrap().0[0];
        assert_eq!(x(&rt, 1) - x(&rt, 0), OUTLINE_INDENT, "the h2 sits a step past the h1");
        assert_eq!(x(&rt, 2) - x(&rt, 1), OUTLINE_INDENT, "the h3 past the h2");
        assert_eq!(x(&rt, 3), x(&rt, 1), "a second h2 sits where the first did");
    }

    /// Clicking a heading puts the cursor in that heading's block, at its source's first byte,
    /// and the pane follows the edit live: renaming the heading renames its row (ticket 10's
    /// first box, the jump).
    #[test]
    fn clicking_a_heading_jumps_the_cursor_to_its_block() {
        let mut rt = rt_over_source(&TempDir::new().unwrap(), OUTLINE_NOTE);
        toggle_outline(&mut rt);
        settle(&mut rt);

        let (x, y) = rt.find("outline-row-2").expect("the deep heading is findable");
        rt.pointer_down(x, y);
        rt.pointer_up(x, y);
        rt.frame(1.0 / 60.0);
        assert_eq!(note_text(&rt), "### lantern check", "the click jumped the cursor into the heading's block");
        assert_eq!(element(&rt, "note-edit").edit_range, Some([0, 0]), "at its source's first byte");

        // The pane follows the edit live.
        press(&mut rt, Key::End);
        type_keys(&mut rt, " tonight");
        assert_eq!(note_text(&rt), "### lantern check tonight");
        settle(&mut rt);
        assert_eq!(
            element(&rt, "outline-row-2").label.as_deref(),
            Some("lantern check tonight"),
            "the pane's row carries the rename"
        );
    }

    /// The pane highlights the heading containing the cursor — the last heading at or above the
    /// focused block — and the highlight follows the cursor wherever it goes; a cursor before
    /// the note's first heading highlights nothing (ticket 10's first box).
    #[test]
    fn the_pane_highlights_the_heading_containing_the_cursor() {
        let mut rt = rt_over_source(&TempDir::new().unwrap(), OUTLINE_NOTE);
        settle(&mut rt);

        // The cursor into the pier's task list, a non-heading block: its section's heading is
        // the highlighted one.
        let (bx, by) = rt.find("block-3").expect("the pier's list is findable");
        rt.pointer_down(bx, by);
        rt.pointer_up(bx, by);
        rt.frame(1.0 / 60.0);
        toggle_outline(&mut rt);
        settle(&mut rt);
        let hover = blended_hover(&rt);
        assert_eq!(element(&rt, "outline-row-1").fill, hover, "the section's heading is the highlighted row");
        assert_eq!(element(&rt, "outline-row-0").fill, Color::TRANSPARENT, "no other row is");
        assert_eq!(element(&rt, "outline-row-2").fill, Color::TRANSPARENT);
        assert_eq!(element(&rt, "outline-row-3").fill, Color::TRANSPARENT);

        // The highlight follows the cursor: Down into the lantern's own heading moves it.
        press(&mut rt, Key::Down);
        settle(&mut rt);
        assert_eq!(element(&rt, "outline-row-2").fill, hover, "the highlight followed the cursor down");
        assert_eq!(element(&rt, "outline-row-1").fill, Color::TRANSPARENT, "and off the row it left");

        // And a cursor before the note's first heading is in no section at all.
        let mut rt = rt_over_source(&TempDir::new().unwrap(), "before any heading\n\n# the heading\n\nbody\n");
        toggle_outline(&mut rt);
        settle(&mut rt);
        assert_eq!(element(&rt, "outline-row-0").fill, Color::TRANSPARENT, "a cursor before the first heading highlights nothing");
    }

    /// A note without headings keeps its pane quiet — never a hole — and a heading typed into
    /// the note lists as it is written, highlighted as the cursor's own section.
    #[test]
    fn a_note_without_headings_keeps_a_quiet_pane_until_one_is_written() {
        let mut rt = rt_over_source(&TempDir::new().unwrap(), "ships after dark keep their own weather.\n");
        toggle_outline(&mut rt);
        settle(&mut rt);
        assert!(rt.find("outline").is_some(), "the pane opens over any note");
        assert!(rt.find("outline-row-0").is_none(), "nothing lists when there is no heading");
        assert!(shows(&rt, "text", "no headings"), "the pane says why it is empty");

        type_keys(&mut rt, "## ");
        settle(&mut rt);
        assert_eq!(
            element(&rt, "outline-row-0").label.as_deref(),
            Some("ships after dark keep their own weather."),
            "a heading typed into the note lists as it is written"
        );
        assert_eq!(element(&rt, "outline-row-0").fill, blended_hover(&rt), "and the cursor's own section is the highlighted one");
    }

    /// The ticket's headless box, end to end: a multi-heading note navigates by its outline —
    /// the chord opens the pane, a click deep in the tree jumps the cursor to that heading's
    /// block with the pane highlighting where it landed, the arrows keep walking the note with
    /// the pane keeping step, and Esc closes the pane with the note exactly where the cursor
    /// is (ticket 10's third box).
    #[test]
    fn a_multi_heading_note_navigates_via_the_outline() {
        let mut rt = rt_over_source(&TempDir::new().unwrap(), OUTLINE_NOTE);
        settle(&mut rt);

        toggle_outline(&mut rt);
        settle(&mut rt);
        assert!(rt.find("outline").is_some(), "the chord opened the pane over the multi-heading note");
        assert!(rt.find("outline-row-3").is_some(), "every heading lists, the deep ones included");

        // A click deep in the tree jumps the cursor to that heading's block.
        let (x, y) = rt.find("outline-row-3").expect("the last heading is findable");
        rt.pointer_down(x, y);
        rt.pointer_up(x, y);
        rt.frame(1.0 / 60.0);
        assert_eq!(note_text(&rt), "## the quay", "the click jumped to the last heading's block");
        settle(&mut rt);
        let hover = blended_hover(&rt);
        assert_eq!(element(&rt, "outline-row-3").fill, hover, "and the pane highlights where the cursor landed");

        // The arrows keep walking the note, and the pane keeps step.
        press(&mut rt, Key::Down);
        settle(&mut rt);
        assert_eq!(note_text(&rt), "fog.", "the cursor crossed into the section's prose");
        assert_eq!(element(&rt, "outline-row-3").fill, hover, "its section's heading stays the highlighted one");

        // Esc closes the pane, the note and its cursor exactly where they are.
        rt.key(KeyEvent { key: Key::Escape, mods: Mods::default() });
        rt.frame(1.0 / 60.0);
        assert!(rt.find("outline").is_none(), "Esc closed the pane");
        press(&mut rt, Key::End);
        type_keys(&mut rt, " rolls in.");
        assert_eq!(note_text(&rt), "fog. rolls in.", "the caret stayed in the note's last block");
    }

    /// The `?` overlay documents the Outline pane's toggle (ticket 10's second box).
    #[test]
    fn the_keymap_overlay_documents_the_outline_toggle() {
        let mut rt = rt_over(&TempDir::new().unwrap());
        rt.key(KeyEvent { key: Key::Text("?".into()), mods: Mods::default() });
        rt.frame(1.0 / 60.0);

        let i = KEYMAP
            .iter()
            .position(|(chord, _)| *chord == "Ctrl+Shift+O")
            .expect("the shipped keymap holds the Outline pane's toggle");
        assert_eq!(
            element(&rt, &format!("keymap-chord-{i}")).text.as_deref(),
            Some("Ctrl+Shift+O"),
            "the overlay lists the pane's chord"
        );
        assert_eq!(
            element(&rt, &format!("keymap-what-{i}")).text.as_deref(),
            Some("toggle the Outline pane"),
            "and says what it does"
        );
    }

    /// Ticket 11's picker box, the keyboard half: Ctrl+T opens the gallery — six themes, each
    /// row its name and its three colours, the active theme's row chosen — Up and Down move
    /// the choice, wrapping at both ends, Esc closes without changing anything, and Enter
    /// applies the chosen theme at once.
    #[test]
    fn ctrl_t_opens_the_picker_the_arrows_move_and_esc_closes() {
        let mut rt = rt_over(&TempDir::new().unwrap());

        cmd(&mut rt, 't');
        assert!(rt.find("theme-picker").is_some(), "Ctrl+T opens the theme picker");
        assert_eq!(note_text(&rt), "", "the chord never lands in the note");
        for (i, id) in theme::ALL.iter().enumerate() {
            assert_eq!(element(&rt, &format!("theme-row-{i}")).label.as_deref(), Some(id.name()), "row {i} is {}", id.name());
            assert_eq!(element(&rt, &format!("theme-name-{i}")).text.as_deref(), Some(id.name()));
        }
        assert!(rt.find("theme-row-6").is_none(), "the gallery lists exactly the six themes");

        // The active theme's row is the chosen one the moment the picker opens.
        settle(&mut rt);
        let chosen = rt.state.theme.kit().c.layer_01;
        assert_eq!(element(&rt, "theme-row-0").fill, chosen, "the gruvbox row is chosen, it being the active theme");
        assert_eq!(element(&rt, "theme-row-1").fill, Color::TRANSPARENT, "no other row is");

        // Up and Down move the choice, wrapping at both ends.
        press(&mut rt, Key::Up);
        settle(&mut rt);
        assert_eq!(element(&rt, "theme-row-5").fill, chosen, "Up wraps the choice to the last theme");
        press(&mut rt, Key::Down);
        settle(&mut rt);
        assert_eq!(element(&rt, "theme-row-0").fill, chosen, "Down wraps it back to the first");

        // Esc closes without changing anything: the theme is the gruvbox it was, and the
        // caret is back in the note.
        press(&mut rt, Key::Escape);
        assert!(rt.find("theme-picker").is_none(), "Esc closes the picker");
        assert_eq!(rt.state.theme, ThemeId::Gruvbox, "Esc changed no theme");
        assert_eq!(element(&rt, "focus-mode").fill, ThemeId::Gruvbox.kit().c.bg_base, "the surface is gruvbox still");
        type_keys(&mut rt, "!");
        assert_eq!(note_text(&rt), "!", "the caret is back in the note");

        // Enter applies the keyboard-chosen theme at once and closes. The fills spring from
        // the old palette to the new one, so the asserts read them once settled — the theme
        // itself is the same-frame fact.
        cmd(&mut rt, 't');
        press(&mut rt, Key::Down);
        press(&mut rt, Key::Enter);
        assert!(rt.find("theme-picker").is_none(), "Enter closes the picker");
        assert_eq!(rt.state.theme, ThemeId::CatppuccinMocha, "Enter applied the chosen theme");
        settle(&mut rt);
        let kit = ThemeId::CatppuccinMocha.kit();
        assert_eq!(element(&rt, "focus-mode").fill, kit.c.bg_base, "the whole window re-themed");
        assert_eq!(element(&rt, "status-line").fill, kit.c.bg_deep, "the status line follows");
        // The Esc flow left the buffer dirty; flush it, so the dot's two inks are the settled
        // new theme's own.
        cmd(&mut rt, 's');
        settle(&mut rt);
        assert_eq!(element(&rt, "save-dot").fill, kit.c.text_muted, "the clean dot dims in the new theme's ink");
    }

    /// A click on a gallery row applies that theme at once — the picker's other hand.
    #[test]
    fn a_click_on_a_gallery_row_applies_that_theme() {
        let mut rt = rt_over(&TempDir::new().unwrap());
        cmd(&mut rt, 't');
        let (x, y) = rt.find("theme-row-2").expect("the nord row is findable");
        rt.pointer_down(x, y);
        rt.pointer_up(x, y);
        rt.frame(1.0 / 60.0);
        assert!(rt.find("theme-picker").is_none(), "the click applied the theme and closed the picker");
        assert_eq!(rt.state.theme, ThemeId::Nord, "the click applied the chosen theme");
        settle(&mut rt); // the fills spring to nord's palette
        let kit = ThemeId::Nord.kit();
        assert_eq!(element(&rt, "focus-mode").fill, kit.c.bg_base, "the note surface is nord's");
        type_keys(&mut rt, "hi");
        assert_eq!(note_text(&rt), "hi", "the caret is back in the note");
    }

    /// The choice persists across launches (ticket 11's third box): picking a theme writes
    /// the app config under the path the launch adopts, and the next launch — the same
    /// adopt-config path `init` takes — opens with that theme on screen.
    #[test]
    fn the_choice_persists_across_launches_through_the_app_config() {
        let dir = TempDir::new().unwrap();
        let config = dir.path().join("config");

        // The first session: choose nord through the picker.
        let mut rt = rt_with(State::open(&dir.path().join("notes.db"), PASSPHRASE).adopt_config(&config), typography::WINDOW);
        assert_eq!(rt.state.theme, ThemeId::Gruvbox, "a launch with no config opens the default theme");
        cmd(&mut rt, 't');
        let (x, y) = rt.find("theme-row-2").expect("the nord row is findable");
        rt.pointer_down(x, y);
        rt.pointer_up(x, y);
        rt.frame(1.0 / 60.0);
        drop(rt); // the session ends

        // The app config holds the choice, spelled the way a hand could read.
        assert_eq!(std::fs::read_to_string(&config).unwrap(), "theme = nord\n");

        // The next launch opens with the remembered theme on screen.
        let rt = rt_with(State::open(&dir.path().join("notes.db"), PASSPHRASE).adopt_config(&config), typography::WINDOW);
        assert_eq!(rt.state.theme, ThemeId::Nord, "the launch adopts the config's theme");
        assert_eq!(
            element(&rt, "focus-mode").fill,
            ThemeId::Nord.kit().c.bg_base,
            "the remembered theme is the one on screen"
        );
    }

    /// While the picker is open no other chord acts, and the note behind it is inert until
    /// Esc returns to it — the same hold the All Notes list keeps (spec: Esc closes overlays).
    #[test]
    fn no_chord_opens_another_surface_over_the_picker() {
        let mut rt = rt_over(&TempDir::new().unwrap());
        cmd(&mut rt, 't');

        cmd(&mut rt, 'p');
        assert!(rt.find("palette").is_none(), "Ctrl+P does not open the Palette over the picker");
        cmd(&mut rt, 'o');
        assert!(rt.find("all-notes").is_none(), "nor the All Notes list");
        rt.key(KeyEvent { key: Key::Text("?".into()), mods: Mods::default() });
        rt.frame(1.0 / 60.0);
        assert!(rt.find("keymap-overlay").is_none(), "not even the keymap overlay's key");

        press(&mut rt, Key::Escape);
        assert!(rt.find("theme-picker").is_none(), "Esc closes the picker");
        type_keys(&mut rt, "hi");
        assert_eq!(note_text(&rt), "hi", "and the note is where the caret returns");
    }

    /// Ticket 11's first box, the breadth half: all six themes apply cleanly to every
    /// surface — the note and window, the status line, the rendered markdown including code,
    /// the Palette, the All Notes list, the Outline pane, the keymap overlay and the picker
    /// itself each read the theme's own kit, and no theme paints the framework's neutral
    /// default anywhere. (The tofu/clipping half of the box is the goldens' to judge.)
    #[test]
    fn all_six_themes_apply_cleanly_to_every_surface() {
        for id in theme::ALL {
            let kit = id.kit();
            let store = Store::open(TempDir::new().unwrap().path().join("notes.db"), PASSPHRASE).unwrap();
            let mut state = State::over(store, MIXED_NOTE);
            state.theme = *id;
            // The cursor in the last block (the rule), so every construct above it renders
            // formatted — the sweep reads the paragraph's ink.
            state.focus_block(state.blocks.len() - 1, 0);
            let mut rt = rt_with(state, typography::WINDOW);
            settle(&mut rt);

            // The note surface, the window behind it and the status line.
            assert_eq!(element(&rt, "focus-mode").fill, kit.c.bg_base, "{}: the window carries the theme's background", id.name());
            assert_eq!(element(&rt, "note").fill, kit.c.bg_base, "{}: and the note surface", id.name());
            assert_eq!(element(&rt, "status-line").fill, kit.c.bg_deep, "{}: the status line sits on the theme's surface", id.name());
            assert_eq!(element(&rt, "save-dot").fill, kit.c.text_muted, "{}: the clean dot is the theme's muted ink", id.name());

            // The rendered markdown: prose in the theme's base ink, the code fence on its layer.
            let prose = info_of(&rt, "text", "ships after dark keep their own weather.");
            assert_eq!(prose.text_color, Some(kit.c.text_base), "{}: prose reads the theme's ink", id.name());
            let code = rt.elements().into_iter().find(|e| e.role == "code").expect("the fence renders");
            assert_eq!(code.fill, kit.c.layer_01, "{}: the code fence floats on the theme's layer", id.name());

            // And every surface is the theme's, never the framework's neutral default.
            assert_ne!(element(&rt, "focus-mode").fill, Kit::neutral(true).c.bg_base, "{}: not the framework's background", id.name());
            assert_ne!(prose.text_color, Some(rune::tok::theme(true).text), "{}: not the framework's ink", id.name());

            // The chrome surfaces: the Palette, the All Notes list, the Outline pane, the
            // keymap overlay and the picker itself.
            cmd(&mut rt, 'p');
            assert_eq!(element(&rt, "palette").fill, kit.c.bg_deep, "{}: the Palette grounds on the theme's surface", id.name());
            press(&mut rt, Key::Escape);

            cmd(&mut rt, 'o');
            assert_eq!(element(&rt, "all-notes").fill, kit.c.bg_deep, "{}: the All Notes list grounds on the theme's surface", id.name());
            press(&mut rt, Key::Escape);

            rt.key(KeyEvent { key: Key::Command('o'), mods: Mods { shift: true, ..Mods::default() } });
            rt.frame(1.0 / 60.0);
            assert_eq!(element(&rt, "outline").fill, kit.c.layer_01, "{}: the Outline pane lifts the theme's layer", id.name());
            rt.key(KeyEvent { key: Key::Escape, mods: Mods::default() });
            rt.frame(1.0 / 60.0);

            rt.key(KeyEvent { key: Key::Text("?".into()), mods: Mods::default() });
            rt.frame(1.0 / 60.0);
            assert_eq!(element(&rt, "keymap-overlay").fill, kit.c.bg_deep, "{}: the keymap overlay grounds on the theme's surface", id.name());
            rt.key(KeyEvent { key: Key::Escape, mods: Mods::default() });
            rt.frame(1.0 / 60.0);

            cmd(&mut rt, 't');
            settle(&mut rt);
            assert_eq!(element(&rt, "theme-picker").fill, kit.c.bg_deep, "{}: the picker grounds on the theme's surface", id.name());
            assert_eq!(element(&rt, &format!("theme-row-{}", id.position())).fill, kit.c.layer_01, "{}: its own row is the chosen one, on the design's elevated surface", id.name());
        }
    }

    /// The `?` overlay documents the picker's chord (ticket 11's keymap box).
    #[test]
    fn the_keymap_overlay_documents_the_theme_picker() {
        let mut rt = rt_over(&TempDir::new().unwrap());
        rt.key(KeyEvent { key: Key::Text("?".into()), mods: Mods::default() });
        rt.frame(1.0 / 60.0);

        let i = KEYMAP.iter().position(|(chord, _)| *chord == "Ctrl+T").expect("the shipped keymap holds the picker's chord");
        assert_eq!(element(&rt, &format!("keymap-chord-{i}")).text.as_deref(), Some("Ctrl+T"), "the overlay lists the picker's chord");
        assert_eq!(element(&rt, &format!("keymap-what-{i}")).text.as_deref(), Some("pick the theme"), "and says what it does");
    }

    /// Ticket 12's first box through ticket 13's chord: `Ctrl+E` opens the export picker —
    /// markdown and PDF its two rows — and the chosen markdown row opens the native save
    /// dialog: Save kind, markdown filter, the note's title slugified as the default file
    /// name, the answered path receiving the stored source byte for byte. The chord flushes
    /// the buffer first, so the export and the store hold the same bytes.
    #[test]
    fn ctrl_e_exports_the_note_byte_for_byte_through_the_save_dialog() {
        let dir = TempDir::new().unwrap();
        let mut rt = rt_over(&dir);

        type_keys(&mut rt, "# wax tablets");
        press(&mut rt, Key::Enter);
        type_keys(&mut rt, "wipe, write, wipe.");
        rt.frame(0.1); // inside the debounce: the buffer holds what the store does not

        cmd(&mut rt, 'e');
        assert!(rt.find("export-picker").is_some(), "Ctrl+E opens the export picker");
        assert_eq!(element(&rt, "export-name-0").text.as_deref(), Some("markdown"), "markdown is the picker's first row, its name in prose");
        assert_eq!(element(&rt, "export-name-1").text.as_deref(), Some("PDF"), "PDF is the picker's second row");
        settle(&mut rt);
        let chosen = rt.state.theme.kit().c.layer_01;
        assert_eq!(element(&rt, "export-row-0").fill, chosen, "the markdown row is the chosen one when the picker opens, on the design's elevated surface");

        // A click on the markdown row chooses it: the picker closes, the save dialog opens.
        let (x, y) = rt.find("export-row-0").expect("the markdown row is findable");
        rt.pointer_down(x, y);
        rt.pointer_up(x, y);
        rt.frame(1.0 / 60.0);
        assert!(rt.find("export-picker").is_none(), "choosing a row closes the picker");

        let (kind, options) = rt.file_dialog().expect("the markdown row opened the save dialog");
        assert_eq!(kind, FileDialogKind::Save, "the export asks for a destination to write");
        assert_eq!(options.title, "Export note");
        assert_eq!(options.file_name.as_deref(), Some("wax-tablets.md"), "the default file name is the title, slugified");
        assert_eq!(
            options.filters,
            vec![("Markdown".to_owned(), vec!["md".to_owned()])],
            "the dialog offers markdown files"
        );

        let out = dir.path().join("exported.md");
        rt.resolve_file_dialog(Some(out.clone())).unwrap();
        rt.frame(1.0 / 60.0);

        // The export is the stored source: the flush and the export hold the same bytes.
        let store = Store::open(dir.path().join("notes.db"), PASSPHRASE).unwrap();
        let hits = store.search("wax", 10, unix_now()).expect("search runs");
        assert_eq!(hits.len(), 1, "the chord flushed the buffer into the store on its way");
        let stored = store.note_source(hits[0].id).unwrap();
        assert_eq!(stored, "# wax tablets\n\nwipe, write, wipe.");
        assert_eq!(
            std::fs::read(&out).unwrap(),
            stored.as_bytes(),
            "the exported file is byte-identical to the stored source"
        );
        assert_eq!(note_text(&rt), "wipe, write, wipe.", "and the note is exactly where it was");
    }

    /// A note with frontmatter exports it verbatim — the block and the body are the export's
    /// bytes — and the frontmatter's `title` names the export's file (ticket 12's first and
    /// second boxes).
    #[test]
    fn a_note_with_frontmatter_exports_it_verbatim() {
        let source = "---\ntitle: harbor lights\ntags: [capture]\nauthor: raz\n---\n\nships after dark.\n";
        let dir = TempDir::new().unwrap();
        let mut rt = rt_over_source(&dir, source);

        cmd(&mut rt, 'e');
        press(&mut rt, Key::Enter); // the markdown row is the chosen one as the picker opens
        let (_, options) = rt.file_dialog().expect("the save dialog opened");
        assert_eq!(options.file_name.as_deref(), Some("harbor-lights.md"), "the frontmatter's title names the export");

        let out = dir.path().join("harbor-lights.md");
        rt.resolve_file_dialog(Some(out)).unwrap();
        rt.frame(1.0 / 60.0);

        assert_eq!(
            std::fs::read(dir.path().join("harbor-lights.md")).unwrap(),
            source.as_bytes(),
            "frontmatter and body, every byte of the source, are the export's"
        );
    }

    /// A file note's export writes in place (ticket 10, user story 10): no dialog ever opens —
    /// the buffer flushes into its own file through the file-mode path, atomically and byte
    /// for byte — and the status line echoes `in place · <path>`, the word on the accent and
    /// the path in the faintest ink, until the next keystroke takes it away. The store is
    /// never written on the way.
    #[test]
    fn a_file_notes_export_writes_in_place_with_no_dialog_and_the_status_line_echoes_it() {
        let dir = TempDir::new().unwrap();
        let source = "# wax tablets\n\nwipe, write, wipe.\n";
        let mut rt = rt_over_file(&dir, "note.md", source);
        let kit = rt.state.theme.kit();

        press(&mut rt, Key::End); // the loaded buffer's cursor sits at its first byte
        type_keys(&mut rt, " again"); // typed, not yet flushed
        rt.frame(0.1); // inside the debounce: the file does not have it yet

        cmd(&mut rt, 'e');
        press(&mut rt, Key::Enter); // markdown, the chosen row as the picker opens
        rt.frame(1.0 / 60.0);

        assert!(
            rt.file_dialog().is_none(),
            "no dialog: the export of a note the user already owns is a write, not a question"
        );
        assert_eq!(
            file_bytes(&dir, "note.md"),
            "# wax tablets again\n\nwipe, write, wipe.\n",
            "the export wrote the file in place — the bytes on screen are the bytes on disk"
        );
        assert_eq!(
            element(&rt, "echo-in-place").text.as_deref(),
            Some("in place"),
            "the status line echoes the write"
        );
        assert_eq!(
            element(&rt, "echo-in-place").text_color,
            Some(kit.c.text_accent),
            "the echoed word is on the theme's one accent"
        );
        let echo_path = element(&rt, "echo-path");
        let echoed = echo_path.text.as_deref().expect("the path is echoed");
        assert!(echoed.ends_with("note.md"), "the echoed path is the file's own: {echoed}");
        assert_eq!(
            element(&rt, "echo-path").text_color,
            Some(kit.c.text_faint),
            "the echoed path is in the faintest ink"
        );
        assert_eq!(
            file_session_store(&dir).note_count().expect("the count reads"),
            0,
            "no store write happened on the way"
        );

        // The next keystroke takes the echo away.
        type_keys(&mut rt, "!");
        assert!(rt.find("echo-in-place").is_none(), "the echo clears on the next keystroke");
        assert_eq!(note_text(&rt), "# wax tablets again!", "the keystroke landed in the note");
    }

    /// A typed-then-exported file note's bytes are the bytes on screen (ticket 10): the
    /// export flushes the buffer first, so across blocks the file receives exactly what the
    /// editor holds — block separators and all — with nothing lost to the debounce.
    #[test]
    fn a_typed_then_exported_file_notes_bytes_match_what_is_on_screen() {
        let dir = TempDir::new().unwrap();
        let mut rt = rt_over_file(&dir, "note.md", "");

        type_keys(&mut rt, "harbor");
        press(&mut rt, Key::Enter);
        type_keys(&mut rt, "lights");
        rt.frame(0.1); // inside the debounce: nothing is written yet
        assert_eq!(file_bytes(&dir, "note.md"), "", "nothing is written yet");

        cmd(&mut rt, 'e');
        press(&mut rt, Key::Enter); // markdown, the chosen row as the picker opens
        rt.frame(1.0 / 60.0);

        assert_eq!(
            file_bytes(&dir, "note.md"),
            "harbor\n\nlights",
            "the file holds exactly the two blocks on screen, separator and all"
        );
        assert_eq!(note_text(&rt), "lights", "the focused block still shows its raw source");
    }

    /// A file note wears its chip (ticket 10, user story 9): mono `file` on a 1px line at the
    /// design's one 3px radius besides key caps, no fill, ahead of the title — and a store
    /// note never shows it. The title still leads the line behind it: the chip is one added
    /// word, the line not reorganised.
    #[test]
    fn a_file_note_wears_the_file_chip_and_a_store_note_never_does() {
        let dir = TempDir::new().unwrap();
        let rt = rt_over_file(&dir, "note.md", "# wax tablets\n\nwipe, write, wipe.\n");
        let kit = rt.state.theme.kit();

        assert_eq!(
            element(&rt, "file-chip-text").text.as_deref(),
            Some("file"),
            "the chip reads 'file'"
        );
        assert_eq!(
            element(&rt, "file-chip-text").text_color,
            Some(kit.c.text_base),
            "the word is the theme's base ink, mono 11.5 like the rest of the line"
        );
        let chip = element(&rt, "file-chip");
        assert_eq!(chip.radius, 3.0, "the chip's 3px radius is the one the design allows besides key caps");
        assert_eq!(chip.fill, Color::TRANSPARENT, "no fill behind it");
        // The chip sits ahead of the title, the dot keeping its place at the left end.
        let [chip_x, _, _, _] = chip.rect;
        let [title_x, _, _, _] = element(&rt, "status-title").rect;
        let [dot_x, _, _, _] = element(&rt, "save-dot").rect;
        assert!(dot_x < chip_x, "the save dot keeps its place at the left end");
        assert!(chip_x < title_x, "the chip leads the title");

        // A store note never shows it.
        let store = rt_over(&TempDir::new().unwrap());
        assert!(store.find("file-chip").is_none(), "a store note wears no chip");
        assert!(store.find("echo-in-place").is_none(), "and carries no echo");
    }

    /// Cancelling the save dialog writes nothing (ticket 12): no file lands anywhere, the
    /// note keeps its place, and the flush the chord made is the only thing that happened.
    #[test]
    fn cancelling_the_export_writes_nothing() {
        let dir = TempDir::new().unwrap();
        let mut rt = rt_over(&dir);

        type_keys(&mut rt, "a thought");
        rt.frame(0.1); // inside the debounce
        cmd(&mut rt, 'e');
        press(&mut rt, Key::Enter); // into the markdown export's dialog
        assert!(rt.file_dialog().is_some(), "the dialog is open before the cancel");
        rt.resolve_file_dialog(None).unwrap();
        rt.frame(1.0 / 60.0);

        let exported: Vec<_> = std::fs::read_dir(dir.path())
            .unwrap()
            .filter_map(|e| e.ok())
            .filter(|e| e.path().extension().is_some_and(|x| x == "md" || x == "pdf"))
            .collect();
        assert!(exported.is_empty(), "cancelling the export wrote no file of either kind");
        assert_eq!(note_text(&rt), "a thought", "the note is exactly where it was");
        let hits = Store::open(dir.path().join("notes.db"), PASSPHRASE)
            .unwrap()
            .search("thought", 10, unix_now())
            .expect("search runs");
        assert_eq!(hits.len(), 1, "the chord's flush is the only thing that happened");
    }

    /// The `?` overlay documents the export chord (ticket 12's keymap box).
    #[test]
    fn the_keymap_overlay_documents_the_export() {
        let mut rt = rt_over(&TempDir::new().unwrap());
        rt.key(KeyEvent { key: Key::Text("?".into()), mods: Mods::default() });
        rt.frame(1.0 / 60.0);

        let i = KEYMAP
            .iter()
            .position(|(chord, _)| *chord == "Ctrl+E")
            .expect("the shipped keymap holds the export's chord");
        assert_eq!(
            element(&rt, &format!("keymap-chord-{i}")).text.as_deref(),
            Some("Ctrl+E"),
            "the overlay lists the export's chord"
        );
        assert_eq!(
            element(&rt, &format!("keymap-what-{i}")).text.as_deref(),
            Some("export the note as markdown or PDF"),
            "and says what it does — both kinds the picker offers (ticket 13)"
        );
    }

    /// Ticket 13's first box, end to end: `Ctrl+E`, the PDF row, the save dialog, and a
    /// valid PDF with selectable text on the answered path — the note's own text extracted
    /// back out of the exported file, no external tool anywhere on the way. The chord
    /// flushes the buffer first, so the PDF renders exactly the note the store holds.
    #[test]
    fn ctrl_e_pdf_row_exports_a_pdf_with_selectable_text() {
        let dir = TempDir::new().unwrap();
        let mut rt = rt_over(&dir);

        type_keys(&mut rt, "# harbor lights");
        press(&mut rt, Key::Enter);
        type_keys(&mut rt, "ships after dark keep their own weather.");
        rt.frame(0.1); // inside the debounce: the buffer holds what the store does not

        cmd(&mut rt, 'e');
        press(&mut rt, Key::Down); // the PDF row takes the choice
        press(&mut rt, Key::Enter);
        let (kind, options) = rt.file_dialog().expect("the PDF row opened the save dialog");
        assert_eq!(kind, FileDialogKind::Save, "the PDF export asks for a destination to write");
        assert_eq!(options.title, "Export note as PDF");
        assert_eq!(options.file_name.as_deref(), Some("harbor-lights.pdf"), "the default file name is the title, slugified, with .pdf on the end");
        assert_eq!(
            options.filters,
            vec![("PDF".to_owned(), vec!["pdf".to_owned()])],
            "the dialog offers PDF files"
        );

        let out = dir.path().join("harbor-lights.pdf");
        rt.resolve_file_dialog(Some(out.clone())).unwrap();
        rt.frame(1.0 / 60.0);

        let bytes = std::fs::read(&out).expect("the answered path holds the export");
        assert!(bytes.starts_with(b"%PDF-"), "the file on disk is a PDF");
        let text = pdf_extract::extract_text_from_mem(&bytes).expect("the PDF's text extracts");
        assert!(text.contains("harbor lights"), "the heading's text is in the exported PDF");
        assert!(text.contains("ships after dark keep their own weather."), "the paragraph's text is in the exported PDF");

        // The flush and the export rendered the same note, and the note is where it was.
        let store = Store::open(dir.path().join("notes.db"), PASSPHRASE).unwrap();
        let hits = store.search("harbor", 10, unix_now()).expect("search runs");
        assert_eq!(hits.len(), 1, "the chord flushed the buffer into the store on its way");
        assert_eq!(store.note_source(hits[0].id).unwrap(), "# harbor lights\n\nships after dark keep their own weather.");
        assert_eq!(note_text(&rt), "ships after dark keep their own weather.", "and the note is exactly where it was");
    }

    /// File mode's PDF export is export-as elsewhere too: the exported PDF holds the file's
    /// note, and the file itself and the store are exactly where they were.
    #[test]
    fn file_mode_exports_the_note_as_pdf_elsewhere() {
        let dir = TempDir::new().unwrap();
        let source = "---\ntitle: wax tablets\n---\n\nwipe, write, wipe.\n";
        let mut rt = rt_over_file(&dir, "note.md", source);

        cmd(&mut rt, 'e');
        press(&mut rt, Key::Down);
        press(&mut rt, Key::Enter);
        let (kind, options) = rt.file_dialog().expect("the PDF row opened the save dialog");
        assert_eq!(kind, FileDialogKind::Save);
        assert_eq!(options.file_name.as_deref(), Some("wax-tablets.pdf"), "the frontmatter's title names the export");

        let elsewhere = dir.path().join("elsewhere.pdf");
        rt.resolve_file_dialog(Some(elsewhere.clone())).unwrap();
        rt.frame(1.0 / 60.0);

        let bytes = std::fs::read(&elsewhere).expect("the export landed");
        assert!(bytes.starts_with(b"%PDF-"), "the file on disk is a PDF");
        let text = pdf_extract::extract_text_from_mem(&bytes).expect("the PDF's text extracts");
        assert!(text.contains("wipe, write, wipe."), "the file's note is the text the PDF holds");
        assert_eq!(file_bytes(&dir, "note.md"), source, "the buffer's own file is exactly where it was");
        assert_eq!(
            file_session_store(&dir).note_count().expect("the count reads"),
            0,
            "no store write happened on the way"
        );
    }

    /// Esc closes the export picker without a dialog ever opening: nothing is written, the
    /// buffer is exactly where it was, and the caret is back in the note.
    #[test]
    fn esc_closes_the_export_picker_without_writing_anything() {
        let dir = TempDir::new().unwrap();
        let mut rt = rt_over(&dir);
        type_keys(&mut rt, "a thought");
        rt.frame(0.1); // inside the debounce

        cmd(&mut rt, 'e');
        assert!(rt.find("export-picker").is_some(), "the picker is open before the Esc");
        press(&mut rt, Key::Escape);
        rt.frame(1.0 / 60.0);
        assert!(rt.find("export-picker").is_none(), "Esc closes the export picker");
        assert!(rt.file_dialog().is_none(), "no save dialog ever opened");
        assert_eq!(note_text(&rt), "a thought", "the note is exactly where it was");
        type_keys(&mut rt, "!");
        assert_eq!(note_text(&rt), "a thought!", "the caret is back in the note");
        let exported: Vec<_> = std::fs::read_dir(dir.path())
            .unwrap()
            .filter_map(|e| e.ok())
            .filter(|e| e.path().extension().is_some_and(|x| x == "md" || x == "pdf"))
            .collect();
        assert!(exported.is_empty(), "nothing was written on the way out");
    }

    /// While the export picker is open no other chord acts, and the note behind it is inert
    /// until Esc returns to it — the same hold every modal surface keeps (spec: Esc closes
    /// overlays).
    #[test]
    fn no_chord_opens_another_surface_over_the_export_picker() {
        let mut rt = rt_over(&TempDir::new().unwrap());
        cmd(&mut rt, 'e');

        cmd(&mut rt, 'p');
        assert!(rt.find("palette").is_none(), "Ctrl+P does not open the Palette over the export picker");
        cmd(&mut rt, 'o');
        assert!(rt.find("all-notes").is_none(), "nor the All Notes list");
        cmd(&mut rt, 't');
        assert!(rt.find("theme-picker").is_none(), "nor the theme picker");
        rt.key(KeyEvent { key: Key::Text("?".into()), mods: Mods::default() });
        rt.frame(1.0 / 60.0);
        assert!(rt.find("keymap-overlay").is_none(), "not even the keymap overlay's key");

        press(&mut rt, Key::Escape);
        assert!(rt.find("export-picker").is_none(), "Esc closes the picker");
        type_keys(&mut rt, "hi");
        assert_eq!(note_text(&rt), "hi", "and the note is where the caret returns");
    }

    /// Ticket 04's strip language, the Palette: the head carries the chord and the name at
    /// its left and the dismiss hint at its right over a hairline, the foot the keys and —
    /// since ticket 07 — the count of what the query listed, all mono, all theme tokens, on
    /// the design's one ground.
    #[test]
    fn the_palette_wears_the_strip_head_and_foot() {
        let dir = TempDir::new().unwrap();
        let seed = Store::open(dir.path().join("notes.db"), PASSPHRASE).unwrap();
        seed.save_note("# wax tablets\n", 1_700_000_000.0).unwrap();
        drop(seed);

        let mut rt = rt_over(&dir);
        cmd(&mut rt, 'p');
        assert_eq!(
            element(&rt, "palette-head-label").text.as_deref(),
            Some("ctrl+p · palette"),
            "the head names the chord and the surface"
        );
        assert_eq!(element(&rt, "palette-head-hint").text.as_deref(), Some("esc"), "and carries the dismiss hint");
        assert_eq!(
            element(&rt, "palette-foot-keys").text.as_deref(),
            Some("↑↓ move · ↵ open"),
            "the foot carries the keys"
        );
        assert_eq!(
            element(&rt, "palette-foot-count").text.as_deref(),
            Some("0 notes"),
            "an empty query counts no rows"
        );

        type_keys(&mut rt, "wax");
        assert_eq!(
            element(&rt, "palette-foot-count").text.as_deref(),
            Some("1 note"),
            "the count names what the query listed"
        );
    }

    /// Ticket 04's strip language, the All Notes table: the head names the chord, and —
    /// since ticket 09 — the foot counts the notes at its left and says recency's rule at
    /// its right, so a rank is never mistaken for importance.
    #[test]
    fn the_all_notes_table_wears_the_strip_head_and_foot() {
        let dir = TempDir::new().unwrap();
        let now = unix_now();
        seed_notes(&dir, &[("# one\n", now), ("# two\n", now - 60.0)]);

        let mut rt = rt_over(&dir);
        cmd(&mut rt, 'o');
        assert_eq!(element(&rt, "notes-head-label").text.as_deref(), Some("ctrl+o · all notes"));
        assert_eq!(element(&rt, "notes-head-hint").text.as_deref(), Some("esc"));
        assert_eq!(
            element(&rt, "notes-foot-count").text.as_deref(),
            Some("2 notes"),
            "the foot's left end counts the table's notes"
        );
        assert_eq!(
            element(&rt, "notes-foot-rule").text.as_deref(),
            Some("rank is recency, not importance"),
            "the foot's right end says the order's rule"
        );

        // The count follows the query, not the selection.
        type_keys(&mut rt, "one");
        assert_eq!(
            element(&rt, "notes-foot-count").text.as_deref(),
            Some("1 note"),
            "a narrowed table counts what the query listed"
        );
    }

    /// Ticket 04's strip language, the keymap overlay: the head names the toggle and says Esc
    /// closes, the foot counts the shipped chords.
    #[test]
    fn the_keymap_overlay_wears_the_strip_head_and_foot() {
        let mut rt = rt_over(&TempDir::new().unwrap());
        rt.key(KeyEvent { key: Key::Text("?".into()), mods: Mods::default() });
        rt.frame(1.0 / 60.0);
        assert_eq!(element(&rt, "keymap-head-label").text.as_deref(), Some("? · keymap"));
        assert_eq!(element(&rt, "keymap-head-hint").text.as_deref(), Some("esc closes"));
        assert_eq!(element(&rt, "keymap-foot-keys").text.as_deref(), Some("? toggles"));
        assert_eq!(
            element(&rt, "keymap-foot-count").text.as_deref(),
            Some("9 chords"),
            "nine chords and no more (spec, \"Keymap\")"
        );
    }

    /// Ticket 04's strip language, the theme picker: the head names the chord, the foot's
    /// legend names the three chips every row carries, and the active theme's row is the one
    /// marked CURRENT — in the accent ink, never a filled surface.
    #[test]
    fn the_theme_picker_wears_the_strip_and_marks_the_current_row() {
        let mut rt = rt_over(&TempDir::new().unwrap());
        cmd(&mut rt, 't');
        assert_eq!(element(&rt, "theme-head-label").text.as_deref(), Some("ctrl+t · theme"));
        assert_eq!(element(&rt, "theme-head-hint").text.as_deref(), Some("esc"));
        assert_eq!(element(&rt, "theme-foot-keys").text.as_deref(), Some("↑↓ move · ↵ apply"));
        assert_eq!(
            element(&rt, "theme-foot-legend").text.as_deref(),
            Some("ground · ink · accent"),
            "the legend names the chips"
        );

        assert!(rt.find("theme-swatch-bg-0").is_some(), "each row carries its three role chips");
        assert!(rt.find("theme-current-0").is_some(), "the active theme's row is the marked one");
        assert_eq!(element(&rt, "theme-current-0").text.as_deref(), Some("CURRENT"));
        assert_eq!(
            element(&rt, "theme-current-0").text_color,
            Some(rt.state.theme.kit().c.text_accent),
            "the mark is accent ink, not a filled surface"
        );
        assert!(rt.find("theme-current-1").is_none(), "and no other row is");
    }

    /// Ticket 04's strip language, the export picker: the head names the chord, each row its
    /// name in prose with the muted line under it, and the foot the chosen kind's default
    /// file at its left and the note's size and write key at its right.
    #[test]
    fn the_export_picker_wears_the_strip_and_names_the_default_file() {
        let dir = TempDir::new().unwrap();
        let mut rt = rt_over(&dir);
        type_keys(&mut rt, "# wax tablets");
        press(&mut rt, Key::Enter);
        type_keys(&mut rt, "wipe, write, wipe.");
        cmd(&mut rt, 'e');
        assert_eq!(element(&rt, "export-head-label").text.as_deref(), Some("ctrl+e · export"));
        assert_eq!(element(&rt, "export-head-hint").text.as_deref(), Some("esc"));
        assert_eq!(
            element(&rt, "export-name-0").text.as_deref(),
            Some("markdown"),
            "the row's name is prose"
        );
        assert_eq!(
            element(&rt, "export-what-0").text.as_deref(),
            Some("the stored source, byte for byte"),
            "with the muted line under it"
        );
        assert_eq!(
            element(&rt, "export-foot-file").text.as_deref(),
            Some("wax-tablets.md"),
            "the foot names the chosen kind's default file"
        );
        assert_eq!(
            element(&rt, "export-foot-count").text.as_deref(),
            Some("6 words · 1 KB · ↵ write"),
            "and the note's size with the write key"
        );

        // The PDF row takes the choice, and the foot follows it.
        press(&mut rt, Key::Down);
        assert_eq!(
            element(&rt, "export-foot-file").text.as_deref(),
            Some("wax-tablets.pdf"),
            "the foot names the chosen kind's own default file"
        );
    }

    /// The launch over a sealed store, end to end (tickets 15 and 06): the prompt is the
    /// whole surface — the leaf itself, eyebrow, hint, foot and no button anywhere — no
    /// chord acts over it, a wrong passphrase refuses cleanly — the one line under the
    /// hairline says so, the field keeps its place, and the store file is byte for byte what
    /// it was — and the right passphrase opens Focus mode with the store's notes findable
    /// again.
    #[test]
    fn a_launch_over_a_sealed_store_prompts_unlocks_and_refuses_cleanly() {
        let dir = TempDir::new().unwrap();
        let db = dir.path().join("notes.db");
        // The store exists, sealed, with a note in it.
        let seed = Store::open(&db, PASSPHRASE).unwrap();
        seed.save_note("# wax tablets\n\nwipe, write, wipe.\n", 1_700_000_000.0).unwrap();
        drop(seed);

        let mut rt = rt_with(State::launch(&db, None), typography::WINDOW);
        assert!(rt.find("passphrase-field").is_some(), "the launch opens on the passphrase prompt");
        assert!(rt.find("focus-mode").is_none(), "no note surface exists behind it");

        // The prompt wears the leaf (ticket 06): the eyebrow names the sealed store, the hint
        // row names what it wants and the key that acts, the foot is the quiet line, and no
        // button is anywhere on the surface.
        assert_eq!(
            element(&rt, "unlock-eyebrow").text.as_deref(),
            Some("tabula · sealed"),
            "a sealed store says so in the eyebrow"
        );
        assert_eq!(
            element(&rt, "unlock-hint").text.as_deref(),
            Some("unlock the store"),
            "the hint row says what the prompt wants"
        );
        assert_eq!(
            element(&rt, "unlock-key").text.as_deref(),
            Some("↵ unlock"),
            "and names the key that acts"
        );
        assert_eq!(
            element(&rt, "unlock-foot-left").text.as_deref(),
            Some("one field, then the leaf")
        );
        assert_eq!(element(&rt, "unlock-foot-right").text.as_deref(), Some("no button"));
        assert!(
            !rt.elements().into_iter().any(|e| e.role == "button"),
            "no button anywhere in the unlock prompt"
        );
        // The field sits on the page ground where the note's title will sit: the row is its
        // own 56 points, its hairline under it, and the measure's gutter is the note's own.
        let field = rt.presented("passphrase-field").expect("the field is presented").0;
        assert!((field[3] - 56.0).abs() < 0.5, "the field's row is roughly 56 points tall");
        let hairline = rt.presented("passphrase-hairline").expect("the hairline is presented").0;
        assert_eq!(hairline[3], 1.0, "the field's underline is a 1-point hairline");
        assert!(
            (hairline[1] - (field[1] + field[3])).abs() < 0.5,
            "the hairline is the field's underline, directly under it"
        );
        assert_eq!(
            rt.find("unlock-eyebrow").expect("the eyebrow is findable").0,
            rt.find("passphrase-field").expect("the field is findable").0,
            "the eyebrow and the field share the note's measure and gutter"
        );

        // No chord opens anything over the prompt.
        cmd(&mut rt, 'p');
        assert!(rt.find("palette").is_none(), "the Palette keeps no door onto a locked store");
        rt.key(KeyEvent { key: Key::Text("?".into()), mods: Mods::default() });
        rt.frame(1.0 / 60.0);
        assert!(rt.find("keymap-overlay").is_none(), "not even the keymap overlay's key");

        // A wrong passphrase refuses cleanly (ticket 06): the one line under the hairline,
        // in the warning ink, and the store file is byte for byte what it was.
        let before = std::fs::read(&db).unwrap();
        type_keys(&mut rt, "not the passphrase");
        press(&mut rt, Key::Enter);
        assert!(rt.find("passphrase-field").is_some(), "the field keeps its place");
        assert_eq!(
            element(&rt, "passphrase-refused").text.as_deref(),
            Some("that passphrase does not open this store"),
            "the refusal says what it was"
        );
        assert_eq!(
            element(&rt, "passphrase-refused").text_color,
            Some(rt.state.theme.kit().c.warning.fg),
            "the refusal is the one line in the warning ink"
        );
        assert_eq!(std::fs::read(&db).unwrap(), before, "the refusal wrote nothing");

        // The right passphrase opens Focus mode, and the store's notes are back.
        type_keys(&mut rt, PASSPHRASE);
        press(&mut rt, Key::Enter);
        assert!(rt.find("passphrase-field").is_none(), "the prompt is gone");
        assert!(rt.find("focus-mode").is_some(), "Focus mode is the surface now");
        cmd(&mut rt, 'p');
        type_keys(&mut rt, "wax");
        assert_eq!(
            element(&rt, "palette-row-0").label.as_deref(),
            Some("wax tablets"),
            "the sealed store's notes are findable again"
        );
    }

    /// A first launch chooses the passphrase, typed twice (tickets 15 and 06, ADR-0004 and
    /// ADR-0010): the eyebrow says it is a first launch, Enter on an empty field refuses —
    /// the store is never sealed to nothing, and never created by a refusal — and the first
    /// Enter stands the passphrase behind `once more` before the second seals the store under
    /// them both: the file at rest holds no readable byte of the note typed into it, and no
    /// other passphrase opens it.
    #[test]
    fn a_first_launch_chooses_the_passphrase_twice_and_the_store_is_opaque_at_rest() {
        let dir = TempDir::new().unwrap();
        let db = dir.path().join("notes.db");

        let mut rt = rt_with(State::launch(&db, None), typography::WINDOW);
        assert_eq!(
            element(&rt, "unlock-eyebrow").text.as_deref(),
            Some("tabula · first launch"),
            "a store that does not exist says so in the eyebrow"
        );
        assert_eq!(
            element(&rt, "unlock-hint").text.as_deref(),
            Some("choose a passphrase"),
            "the hint row says what the prompt wants"
        );
        assert_eq!(
            element(&rt, "unlock-key").text.as_deref(),
            Some("↵ next"),
            "and the key that acts is the one that moves to the second field"
        );
        press(&mut rt, Key::Enter);
        assert_eq!(
            element(&rt, "passphrase-refused").text.as_deref(),
            Some("a passphrase is needed"),
            "an empty passphrase seals nothing"
        );
        assert!(!db.exists(), "the refusal created no store");

        // The first Enter stands the passphrase: `once more` appears, the first field goes
        // quiet, and only the second Enter seals the store under them both.
        type_keys(&mut rt, PASSPHRASE);
        press(&mut rt, Key::Enter);
        assert!(rt.find("passphrase-again").is_some(), "the second field appears after the first Enter");
        assert_eq!(
            element(&rt, "unlock-once-more").text.as_deref(),
            Some("once more"),
            "the second field is labelled once more"
        );
        assert_eq!(
            element(&rt, "unlock-key").text.as_deref(),
            Some("↵ seal the store"),
            "the key that acts is now the one that seals"
        );
        assert!(!element(&rt, "passphrase-field").focused, "the first field goes quiet");
        assert!(element(&rt, "passphrase-again").focused, "the second field takes the keystrokes");
        assert!(rt.find("focus-mode").is_none(), "nothing is sealed yet — one Enter is not enough");

        type_keys(&mut rt, PASSPHRASE);
        press(&mut rt, Key::Enter);
        assert!(rt.find("focus-mode").is_some(), "the confirmed passphrase opens the store it seals");

        // A note typed into the unlocked app is opaque on disk (ADR-0004).
        type_keys(&mut rt, "# wax tablets");
        rt.frame(AUTOSAVE_DEBOUNCE + 0.1);
        drop(rt); // the session ends, flushing whatever is left

        let bytes = std::fs::read(&db).unwrap();
        assert!(
            !bytes.starts_with(b"SQLite format 3\x00"),
            "the file at rest is no readable database"
        );
        assert!(
            !String::from_utf8_lossy(&bytes).contains("wax tablets"),
            "no readable byte of the note is at rest"
        );
        let store = Store::open(&db, PASSPHRASE).unwrap();
        assert_eq!(store.note_count().unwrap(), 1, "the passphrase opens what it sealed");
        assert!(
            matches!(Store::open(&db, "another hand entirely"), Err(StoreError::WrongPassphrase)),
            "and no other passphrase does"
        );
    }

    /// A first run's mismatch (ticket 06, ADR-0010): the second field typed differently
    /// from the first refuses — the one line under the hairline says so — and the choice
    /// starts over: the second field goes away, the first keeps its place, cleared, and the
    /// passphrase is typed again from it. The store is never created by a refusal, and the
    /// launch's own prompt swallows Esc (ticket 05) — there is nothing behind it.
    #[test]
    fn a_first_runs_mismatch_refuses_and_starts_the_choice_over() {
        let dir = TempDir::new().unwrap();
        let db = dir.path().join("notes.db");

        let mut rt = rt_with(State::launch(&db, None), typography::WINDOW);
        press(&mut rt, Key::Escape);
        assert!(
            rt.find("passphrase-field").is_some(),
            "Esc leaves the launch's own prompt be — there is nothing behind it to cancel back to"
        );

        type_keys(&mut rt, PASSPHRASE);
        press(&mut rt, Key::Enter);
        assert!(rt.find("passphrase-again").is_some(), "once more is on screen");

        // The second field typed differently refuses, and the choice starts over.
        type_keys(&mut rt, "another hand entirely");
        press(&mut rt, Key::Enter);
        assert_eq!(
            element(&rt, "passphrase-refused").text.as_deref(),
            Some("the two passphrases do not match"),
            "the refusal names the mismatch"
        );
        assert!(rt.find("passphrase-again").is_none(), "the second field goes away");
        assert!(rt.find("passphrase-field").is_some(), "the first field keeps its place");
        assert!(element(&rt, "passphrase-field").focused, "and takes the keystrokes again");
        assert_eq!(
            element(&rt, "unlock-key").text.as_deref(),
            Some("↵ next"),
            "the hint row names the first field's key again"
        );
        assert!(!db.exists(), "a mismatch seals nothing");

        // Retyped and confirmed: the store opens sealed under the passphrase alone.
        type_keys(&mut rt, PASSPHRASE);
        press(&mut rt, Key::Enter);
        assert!(rt.find("passphrase-again").is_some(), "once more again");
        type_keys(&mut rt, PASSPHRASE);
        press(&mut rt, Key::Enter);
        assert!(rt.find("focus-mode").is_some(), "the store opens once the passphrase is confirmed");
        assert!(
            matches!(Store::open(&db, "another hand entirely"), Err(StoreError::WrongPassphrase)),
            "the mismatched passphrase never sealed anything"
        );
    }

    /// A file launch opens the file at the caret with no passphrase prompt at all (ticket 05,
    /// ADR-0007): the store stays sealed — its file byte for byte what it was, its note rows
    /// never written — while the buffer saves straight back to the file, exactly the File
    /// mode (GLOSSARY) a direct open gives.
    #[test]
    fn a_file_launch_opens_the_file_with_no_prompt_and_the_store_stays_sealed() {
        let dir = TempDir::new().unwrap();
        let db = dir.path().join("notes.db");
        let file = dir.path().join("note.md");
        std::fs::write(&file, "# wax tablets\n\nwipe, write, wipe.\n").unwrap();
        // A sealed store the file never touches, with a note of its own in it.
        let seed = Store::open(&db, PASSPHRASE).unwrap();
        seed.save_note("# harbor lights\n", 1_700_000_000.0).unwrap();
        drop(seed);
        let db_before = std::fs::read(&db).unwrap();

        let mut rt = rt_with(State::launch(&db, Some(file.clone())), typography::WINDOW);
        assert!(rt.find("passphrase-field").is_none(), "a file launch never prompts");
        assert_eq!(note_text(&rt), "# wax tablets", "the file opens at the caret, its first block the focused one");

        // An edit saves to the file, and the store's rows and bytes are never touched.
        press(&mut rt, Key::End);
        type_keys(&mut rt, " tonight");
        cmd(&mut rt, 's');
        assert_eq!(
            std::fs::read_to_string(&file).unwrap(),
            "# wax tablets tonight\n\nwipe, write, wipe.\n",
            "the file buffer saves to the file"
        );
        let store = Store::open(&db, PASSPHRASE).unwrap();
        assert_eq!(
            store.note_count().unwrap(),
            1,
            "the file buffer never wrote the store's note rows — the seeded note is its one row"
        );
        assert_eq!(std::fs::read(&db).unwrap(), db_before, "the sealed store's file is byte for byte what it was");
    }

    /// A store launch lands on a blank leaf, never the note typed last (ticket 05): the
    /// unlock opens Focus mode with one empty block and the cursor in it, the session
    /// before it still in the store — only not reloaded.
    #[test]
    fn a_store_launch_lands_on_a_blank_leaf_never_the_note_typed_last() {
        let dir = TempDir::new().unwrap();
        let db = dir.path().join("notes.db");
        // One session: choose (typed twice, ADR-0010), type a note, let it save.
        {
            let mut rt = rt_with(State::launch(&db, None), typography::WINDOW);
            type_keys(&mut rt, PASSPHRASE);
            press(&mut rt, Key::Enter);
            type_keys(&mut rt, PASSPHRASE);
            press(&mut rt, Key::Enter);
            type_keys(&mut rt, "# wax tablets");
            rt.frame(AUTOSAVE_DEBOUNCE + 0.1);
        }

        // The next launch over the same store: prompt, unlock, and a blank leaf.
        let mut rt = rt_with(State::launch(&db, None), typography::WINDOW);
        type_keys(&mut rt, PASSPHRASE);
        press(&mut rt, Key::Enter);
        assert!(rt.find("passphrase-field").is_none(), "the unlock is done");
        assert!(rt.find("focus-mode").is_some(), "Focus mode is the surface");
        assert_eq!(note_text(&rt), "", "the leaf after the unlock is blank — never the note typed last");

        // The typed note is where it was saved, only not reloaded.
        let store = Store::open(&db, PASSPHRASE).unwrap();
        assert_eq!(store.note_count().unwrap(), 1, "the session before is still in the store");
    }

    /// `Ctrl+N` from a typed note saves it first and presents a blank leaf (ticket 05): the
    /// keystrokes the store did not have yet are written wherever the note lives, and the
    /// new leaf is its own note — the saved one untouched behind it.
    #[test]
    fn ctrl_n_saves_the_typed_note_and_presents_a_blank_leaf() {
        let dir = TempDir::new().unwrap();
        let db = dir.path().join("notes.db");
        let mut rt = rt_with(State::launch(&db, None), typography::WINDOW);
        type_keys(&mut rt, PASSPHRASE);
        press(&mut rt, Key::Enter);
        type_keys(&mut rt, PASSPHRASE);
        press(&mut rt, Key::Enter);

        type_keys(&mut rt, "first thought");
        rt.frame(0.1); // inside the debounce: the store does not have it yet
        cmd(&mut rt, 'n');
        assert_eq!(note_text(&rt), "", "Ctrl+N presents a blank leaf");
        // Every read of the store is its own open, as the autosave tests' `saved()` is: the
        // session's own connection is the one writing.
        let saved = || Store::open(&db, PASSPHRASE).unwrap();
        let first = saved().search("first", 10, unix_now()).expect("search runs");
        assert_eq!(first.len(), 1, "the chord saved the typed note first");
        assert_eq!(saved().note_source(first[0].id).unwrap(), "first thought");

        // The blank leaf is a new note, not the saved one reopened.
        type_keys(&mut rt, "second thought");
        cmd(&mut rt, 's');
        assert_eq!(saved().note_count().unwrap(), 2, "the new leaf is its own note");
        assert_eq!(
            saved().note_source(first[0].id).unwrap(),
            "first thought",
            "the note saved on the way out is untouched behind it"
        );
    }

    /// A store surface invoked from a file note asks for the passphrase at that moment
    /// (ticket 05, ADR-0007): the Palette and the All Notes list put the unlock prompt in
    /// place — Esc cancels back to the file untouched, buffer intact and its bytes on disk
    /// identical — and the right passphrase continues into the surface the user asked for,
    /// where the store's notes are findable and the Backup row never appears.
    #[test]
    fn a_store_surface_from_a_file_note_prompts_unlocks_or_cancels_back_to_the_file() {
        let dir = TempDir::new().unwrap();
        let db = dir.path().join("notes.db");
        let file = dir.path().join("note.md");
        std::fs::write(&file, "# wax tablets\n\nwipe, write, wipe.\n").unwrap();
        let seed = Store::open(&db, PASSPHRASE).unwrap();
        seed.save_note("# harbor lights\n", 1_700_000_000.0).unwrap();
        drop(seed);
        let file_before = std::fs::read(&file).unwrap();

        let mut rt = rt_with(State::launch(&db, Some(file.clone())), typography::WINDOW);

        // The Palette is the store's surface asking: the prompt appears in place, the
        // Palette itself is not on screen yet, and Esc cancels back to the file.
        cmd(&mut rt, 'p');
        assert!(rt.find("passphrase-field").is_some(), "the Palette asks for the passphrase the moment it is invoked");
        assert!(rt.find("palette").is_none(), "the Palette itself is not on screen yet");
        press(&mut rt, Key::Escape);
        assert!(rt.find("passphrase-field").is_none(), "Esc cancels the prompt");
        assert_eq!(note_text(&rt), "# wax tablets", "the file note is exactly where it was");
        assert_eq!(std::fs::read(&file).unwrap(), file_before, "and the file on disk is byte for byte what it was");

        // The All Notes list asks the same way, and cancels the same way.
        cmd(&mut rt, 'o');
        assert!(rt.find("passphrase-field").is_some(), "the All Notes list asks too");
        assert!(rt.find("all-notes").is_none(), "the list itself is not on screen yet");
        press(&mut rt, Key::Escape);
        assert_eq!(note_text(&rt), "# wax tablets", "the cancel returns to the file again");

        // The right passphrase continues into the surface that asked: the store's notes are
        // findable in the Palette, and the Backup row never appears for a file note.
        cmd(&mut rt, 'p');
        type_keys(&mut rt, PASSPHRASE);
        press(&mut rt, Key::Enter);
        assert!(rt.find("palette").is_some(), "the passphrase opens the Palette, the surface that asked for it");
        type_keys(&mut rt, "harbor");
        assert_eq!(
            element(&rt, "palette-row-0").label.as_deref(),
            Some("harbor lights"),
            "the store's notes are findable through it"
        );
        press(&mut rt, Key::Escape); // the Palette closes; the store is open now
        cmd(&mut rt, 'p');
        type_keys(&mut rt, "backup");
        assert!(
            !rt.elements().into_iter().any(|e| e.label.as_deref() == Some("Backup")),
            "the Backup row never appears for a file note"
        );
        press(&mut rt, Key::Escape);

        // Nothing along the way wrote the file or the store's rows.
        assert_eq!(std::fs::read(&file).unwrap(), file_before, "the file on disk is still byte for byte what it was");
        let store = Store::open(&db, PASSPHRASE).unwrap();
        assert_eq!(store.note_count().unwrap(), 1, "the store's note rows were never written");
    }
    /// The Backup command over a sealed store (ticket 15): the snapshot is sealed like the
    /// live database — no readable byte of the note in it — and the passphrase alone opens
    /// it back as a store in its own right.
    #[test]
    fn the_backup_command_snapshots_a_sealed_store() {
        let dir = TempDir::new().unwrap();
        let mut rt = rt_over(&dir);
        type_keys(&mut rt, "# wax tablets");
        rt.frame(0.1); // inside the debounce: the flush is the command's own
        cmd(&mut rt, 'p');
        type_keys(&mut rt, "backup");
        press(&mut rt, Key::Enter);

        let entries: Vec<_> = std::fs::read_dir(dir.path().join("backups"))
            .unwrap()
            .filter_map(|e| e.ok())
            .collect();
        assert_eq!(entries.len(), 1, "the one snapshot is the one file in it");
        let bytes = std::fs::read(entries[0].path()).unwrap();
        assert!(
            !String::from_utf8_lossy(&bytes).contains("wax tablets"),
            "the snapshot holds no readable byte of the note"
        );
        assert!(!bytes.starts_with(b"SQLite format 3\x00"), "it is no readable database");
        let copy = Store::open(entries[0].path(), PASSPHRASE).unwrap();
        assert!(copy.integrity_ok().unwrap(), "the sealed snapshot opens as a store");
        assert_eq!(copy.note_count().unwrap(), 1, "holding the flushed note");
        assert!(
            matches!(Store::open(entries[0].path(), "another hand entirely"), Err(StoreError::WrongPassphrase)),
            "and the passphrase alone opens it"
        );
    }
}
