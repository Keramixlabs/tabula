//! tabula — a chromeless, Wayland-native note taker on Rune.
//!
//! `cargo run -p tabula` opens the window. Every launch opens **Focus mode** (GLOSSARY): no
//! sidebars, no menus, one fresh note surface and one status line — nothing else. The capture
//! loop: typing by keys or IME edits the note with undo and redo, autosave persists it into the
//! single SQLite store once typing stills (`Ctrl+S` forces a write; the session's end flushes
//! whatever is left), and the **Palette** (`Ctrl+P`) fuzzy-searches every note's title, body and
//! tags and opens the chosen one.
//!
//! The note surface is **inline render** (GLOSSARY, ADR-0002): the source splits into
//! top-level blocks with stable keys; every block renders formatted through rune-kit's
//! memoized `Markdown` except the one holding the cursor, which shows its raw markdown source
//! in an editor. Enter at a block's end starts a new block (an unclosed code fence or a table
//! still taking pipe rows keeps breaking lines instead); the arrows cross block boundaries at
//! the note's edges; clicking a rendered block puts the cursor in it, at the end of the source
//! line nearest the click.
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

use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use rune::tok;
use rune::{AppSpec, Color, Cx, Drag, El, KeyEvent, Key, Phase, ScrollSpec, TextEdit, TextStyle, Tx, col, el, row, text, text_input};
use rune_kit::markdown::{Markdown, MarkdownStyle};
use tabula_core::{Block, NoteId, SearchHit, Store, derive_title, ends_in_open_fence, merge_blocks, split_blocks};

/// Focus mode's one strip of permanent chrome: the status line (GLOSSARY). The note's title
/// and the save-state dot sit at its left end, the word count and the `?` hint at its right,
/// and nothing else ever (spec, "Status line").
const STATUS_LINE_HEIGHT: f32 = 28.0;

/// The fixed keymap (spec, "Keymap"): small, never remappable, and listed verbatim by the `?`
/// overlay. Every chord here is one the app handles today; later tickets append theirs here.
const KEYMAP: &[(&str, &str)] = &[
    ("Ctrl+P", "open the Palette"),
    ("Ctrl+S", "save the note now"),
    ("?", "toggle this keymap"),
    ("Esc", "close the Palette or this overlay"),
];

/// Seconds of typing stillness before autosave writes the note (spec, "Autosave": debounced
/// after typing stops). `Ctrl+S` writes now; the session's end writes whatever is left.
const AUTOSAVE_DEBOUNCE: f64 = 0.5;

/// How many hits the Palette lists at once.
const PALETTE_LIMIT: usize = 8;

/// The blank line every block keeps after it when Enter starts a new one: the separator inline
/// render's blocks are written with (canonically one, whatever blank run the note had).
const BLOCK_SEPARATOR: &str = "\n\n";

/// The note surface's prose. Deliberate typography is its own ticket; this is the working set.
fn note_style() -> TextStyle {
    TextStyle::new(15.0, 400.0).lh(24.0)
}

/// The status line's type: one quiet size for every piece of chrome it holds.
fn status_style() -> TextStyle {
    TextStyle::new(12.0, 400.0)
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
    /// The open note's row id, `None` until the first save gives the note one.
    note_id: Option<NoteId>,
    /// The buffer holds keystrokes the store does not have yet.
    dirty: bool,
    /// The app-clock seconds (Rune's virtual clock headlessly) the unsaved change landed.
    dirty_since: Option<f64>,
    /// The Palette (GLOSSARY) while open.
    palette: Option<Palette>,
    /// The `?` keymap overlay while open.
    overlay: bool,
}

/// The fuzzy finder while open: the query being typed and the hits it ranks, with the
/// keyboard-chosen hit underlined.
struct Palette {
    query: TextEdit,
    hits: Vec<SearchHit>,
    selected: usize,
}

impl State {
    /// One session's state over the store at `path`: a fresh blank note — one empty block with
    /// the cursor in it, ready to type (spec: "every launch opens a blank note").
    fn open(path: &Path) -> State {
        if let Some(dir) = path.parent() {
            std::fs::create_dir_all(dir).expect("the store's directory is created");
        }
        let store = Store::open(path).expect("the note store opens");
        State::over(store, "")
    }

    /// State over a store holding the note whose source is `source`: the source splits into
    /// blocks (ADR-0002) and the cursor lands at the start of the first.
    fn over(store: Store, source: &str) -> State {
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
            note_id: None,
            dirty: false,
            dirty_since: None,
            palette: None,
            overlay: false,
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
        let mut edit = TextEdit::new(self.blocks[i].content.clone());
        edit.focused = true;
        edit.set_caret(caret);
        self.edit = edit;
    }

    /// Loads a note's source into the surface: the source splits into blocks, the cursor lands
    /// at the start of the first.
    fn load_source(&mut self, source: &str) {
        let mut blocks = split_blocks(source);
        if blocks.is_empty() {
            blocks.push(Block { content: String::new(), tail: String::new() });
        }
        self.blocks = blocks;
        self.focused = 0;
        let mut edit = TextEdit::new(self.blocks[0].content.clone());
        edit.focused = true;
        edit.set_caret(0);
        self.edit = edit;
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
        // separator that used to follow and the cursor.
        self.sync_focused();
        let tail = std::mem::replace(&mut self.blocks[self.focused].tail, BLOCK_SEPARATOR.to_owned());
        self.blocks
            .insert(self.focused + 1, Block { content: String::new(), tail });
        self.focused += 1;
        let mut edit = TextEdit::new(String::new());
        edit.focused = true;
        self.edit = edit;
        self.dirty = true;
    }

    /// Writes the buffer to the store if it holds anything new: the note's first save gives it
    /// a row, every later one updates it in place. Raw source goes in verbatim; the store
    /// derives title and tags for indexing (ADR-0001).
    fn save(&mut self) {
        if !self.dirty {
            return;
        }
        self.sync_focused();
        let now = unix_now();
        let source = self.source();
        let result = match self.note_id {
            None => self.store.save_note(&source, now).map(|id| self.note_id = Some(id)),
            Some(id) => self.store.update_note(id, &source, now),
        };
        if let Err(e) = result {
            eprintln!("tabula: saving the note failed: {e}");
        }
        self.dirty = false;
        self.dirty_since = None;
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

    /// Opens the Palette over the note: fresh query, focus in it, nothing listed until the
    /// query asks for something.
    fn open_palette(&mut self) {
        let mut query = TextEdit::new("");
        query.focused = true;
        self.edit.focused = false;
        self.palette = Some(Palette { query, hits: Vec::new(), selected: 0 });
    }

    /// Closes the Palette and puts the caret back in the note.
    fn close_palette(&mut self) {
        self.palette = None;
        self.edit.focused = true;
    }

    /// Reruns the Palette's search over the store: title, body and tags, recency favored.
    fn refresh_palette(&mut self) {
        let Some(p) = self.palette.as_mut() else { return };
        let hits = self.store.search(&p.query.text, PALETTE_LIMIT, unix_now());
        p.hits = hits.expect("the palette search runs");
        p.selected = 0;
    }

    /// Opens the hit the keyboard chose (Enter) and closes the Palette. The note loads split
    /// into blocks: the first holds the cursor as raw source, the rest render formatted.
    fn open_selected(&mut self) {
        let id = {
            let Some(p) = &self.palette else { return };
            let Some(hit) = p.hits.get(p.selected) else { return };
            hit.id
        };
        let source = self.store.note_source(id).expect("the chosen note reads back");
        self.load_source(&source);
        self.note_id = Some(id);
        self.dirty = false;
        self.dirty_since = None;
        self.close_palette();
    }

    /// Opens the hit a click landed on.
    fn open_hit(&mut self, i: usize) {
        if let Some(p) = self.palette.as_mut() {
            p.selected = i;
        }
        self.open_selected();
    }

    /// Moves the keyboard's choice through the hits, wrapping at both ends.
    fn move_palette_selection(&mut self, step: isize) {
        let Some(p) = self.palette.as_mut() else { return };
        if p.hits.is_empty() {
            return;
        }
        let len = p.hits.len() as isize;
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

/// The wall clock in unix seconds: the store's timestamps and the recency clock searches rank
/// against.
fn unix_now() -> f64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("the clock is after the epoch")
        .as_secs_f64()
}

/// Every launch's state: the single note store under the XDG data home (ADR-0001).
fn init() -> State {
    State::open(&store_path())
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

/// Focus mode's whole view: the note's blocks (the focused one's raw-source editor among
/// rendered ones), the status-line strip, and — while they are open — the Palette or the
/// keymap overlay pinned over them.
fn view(s: &State, _: &mut Cx<State>) -> El {
    let t = tok::theme(true);
    let source = s.source();

    let blocks = col()
        .key("blocks")
        .w_full()
        .px(24.0)
        .py(20.0)
        .gap(8.0)
        .children(s.blocks.iter().enumerate().map(|(i, b)| {
            // Stable block keys: appending adds `block-N` after the rest, and earlier blocks
            // keep their keys and their memoized renders (the ticket's remount rule).
            let mut block = col().key(format!("block-{i}")).w_full();
            if i == s.focused {
                block = block.child(block_editor(s, &t));
            } else {
                block = block
                    // Clicking a rendered block puts the cursor in it (the ticket): the press
                    // lands at the source line nearest the click's height.
                    .on_drag(move |s: &mut State, d: &mut Drag, _: &mut Tx| {
                        if d.phase != Phase::Down {
                            return;
                        }
                        let content = &s.blocks[i].content;
                        let lines = content.lines().count().max(1);
                        let line = (((d.y / d.h.max(1.0)) * lines as f32).floor() as usize).min(lines - 1);
                        let mut caret = content.len();
                        let mut at = 0;
                        for (k, l) in content.lines().enumerate() {
                            if k == line {
                                caret = at + l.len();
                                break;
                            }
                            at += l.len() + 1;
                        }
                        s.focus_block(i, caret);
                    })
                    // Every rendered block is its own memoized `Markdown` view (ADR-0002):
                    // unchanged blocks re-render from the parse cache and never remount.
                    .child(Markdown::new(&b.content).render(&MarkdownStyle::neutral(true)));
            }
            block
        }));

    let note = col()
        .key("note")
        .w_full()
        .grow(1.0)
        .min_h(0.0)
        .fill(t.bg)
        .scroll(ScrollSpec { stick_bottom: false })
        .child(blocks);

    let status = status_line(s, &t, &source);

    let mut focus = col()
        .key("focus-mode")
        .w_full()
        .h_full()
        .fill(t.bg)
        .child(note)
        .child(status);
    if let Some(p) = &s.palette {
        focus = focus.child(palette_overlay(p, &t));
    }
    if s.overlay {
        focus = focus.child(keymap_overlay(&t));
    }
    focus
}

/// The block holding the cursor: its raw markdown source in an editor. Enter at its end starts
/// a new block (or breaks a line inside a fence or a table in progress); Up and Down cross
/// into the neighboring blocks at the note's edges; `?` opens the keymap overlay instead of
/// typing.
fn block_editor(s: &State, t: &tok::Theme) -> El {
    text_input(&s.edit, note_style())
        .key("note-edit")
        .label("Note")
        .w_full()
        .caret(t.text, t.indicator)
        .on_edit(|s: &mut State| &mut s.edit)
        // Enter at a block's end starts a new block (the ticket); mid-block it breaks the
        // block's own line. A field without `on_submit` would hand Return to the window's
        // default button instead.
        .on_submit(|s: &mut State, _| s.enter())
        // Every edit — typing, IME, undo, redo — leaves the buffer ahead of the store, and the
        // focused block's content is the editor's text.
        .on_input_change(|s: &mut State, _| {
            s.sync_focused();
            s.dirty = true;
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
/// count and the `?` hint at the right, nothing else. The dot is bright while the buffer holds
/// keystrokes the store does not have, dim once they are written (spec, "Status line").
fn status_line(s: &State, t: &tok::Theme, source: &str) -> El {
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
                .fill(if s.dirty { t.text } else { t.text_secondary }),
        )
        .child(
            text(shown)
                .key("status-title")
                .font(status_style())
                .color(t.text_secondary)
                .mr(12.0)
                .truncate(),
        );

    let right = row()
        .key("status-right")
        .gap(10.0)
        .center_y()
        .child(
            text(format!("{words} words"))
                .key("status-words")
                .font(status_style())
                .color(t.text_secondary),
        )
        .child(
            // The `?` hint presses like the key it names: it opens the keymap overlay.
            el()
                .key("keymap-hint")
                .role("button")
                .label("Open the keymap overlay")
                .radius(4.0)
                .border(1.0, t.card_border)
                .px(5.0)
                .center_y()
                .on_press(|s: &mut State| s.open_overlay())
                .child(text("?").font(status_style()).color(t.text_secondary)),
        );

    el()
        .key("status-line")
        .role("status")
        .w_full()
        .h(STATUS_LINE_HEIGHT)
        .fill(t.card)
        .px(12.0)
        .justify_between()
        .center_y()
        .child(left)
        .child(right)
}

/// The `?` overlay: the fixed keymap (spec, "Keymap"), listed verbatim from [`KEYMAP`] so the
/// overlay can never drift from what the app does. `?` toggles it, Esc closes it, and while it
/// is open no other chord acts.
fn keymap_overlay(t: &tok::Theme) -> El {
    let rows = KEYMAP.iter().enumerate().map(|(i, (chord, what))| {
        row()
            .key(format!("keymap-row-{i}"))
            .gap(12.0)
            .py(2.0)
            .child(
                text(*chord)
                    .key(format!("keymap-chord-{i}"))
                    .font(status_style())
                    .color(t.text)
                    .min_w(64.0),
            )
            .child(
                text(*what)
                    .key(format!("keymap-what-{i}"))
                    .font(status_style())
                    .color(t.text_secondary),
            )
    });

    col()
        .key("keymap-overlay")
        .role("dialog")
        .label("Keymap")
        .pin(Some(40.0), Some(36.0), Some(40.0), None)
        .fill(t.card)
        .radius(8.0)
        .border(1.0, t.card_border)
        .shadow(3.0, 16.0, t.shadow)
        .modal(true, |s: &mut State| s.close_overlay())
        .py(10.0)
        .px(14.0)
        .gap(4.0)
        .child(text("keymap").font(status_style()).color(t.text))
        .children(rows)
}

/// The Palette (GLOSSARY): a query field on top, its ranked hits under it, pinned over the
/// note. It is a modal — Esc dismisses it, the note behind it is inert — and Enter opens the
/// chosen hit.
fn palette_overlay(p: &Palette, t: &tok::Theme) -> El {
    let query = text_input(&p.query, note_style())
        .key("palette-query")
        .label("Search notes")
        .w_full()
        .single_line()
        .caret(t.text, t.indicator)
        .on_edit(|s: &mut State| {
            &mut s.palette.as_mut().expect("the query lives while the Palette is open").query
        })
        .on_input_change(|s: &mut State, _| s.refresh_palette())
        // Up and Down move the chosen hit, not the caret, in the single-line query.
        .on_input_key(|s: &mut State, ev: &KeyEvent, _tx: &mut Tx| match ev.key {
            Key::Up => {
                s.move_palette_selection(-1);
                true
            }
            Key::Down => {
                s.move_palette_selection(1);
                true
            }
            _ => false,
        })
        .on_submit(|s: &mut State, _| s.open_selected());

    let rows = p.hits.iter().enumerate().map(|(i, hit)| {
        let shown = if hit.title.is_empty() { "untitled" } else { hit.title.as_str() };
        el()
            .key(format!("palette-row-{i}"))
            .role("option")
            .label(shown)
            .w_full()
            .px(12.0)
            .py(6.0)
            .radius(6.0)
            .fill(if i == p.selected { t.hover } else { Color::TRANSPARENT })
            .on_press_tx(move |s: &mut State, _| s.open_hit(i))
            .child(
                text(shown)
                    .font(note_style())
                    .color(if i == p.selected { t.text } else { t.text_secondary }),
            )
    });

    let hint = if p.query.text.is_empty() { "type to search" } else { "no matches" };
    let results = if p.hits.is_empty() {
        col()
            .key("palette-results")
            .role("listbox")
            .pt(10.0)
            .px(12.0)
            .pb(6.0)
            .child(text(hint).font(note_style()).color(t.text_secondary))
    } else {
        col()
            .key("palette-results")
            .role("listbox")
            .pt(8.0)
            .px(6.0)
            .pb(4.0)
            .gap(2.0)
            .children(rows)
    };

    col()
        .key("palette")
        .role("dialog")
        .label("Palette")
        .pin(Some(40.0), Some(36.0), Some(40.0), None)
        .fill(t.card)
        .radius(8.0)
        .border(1.0, t.card_border)
        .shadow(3.0, 16.0, t.shadow)
        .modal(true, |s: &mut State| s.close_palette())
        .py(10.0)
        .child(col().px(12.0).child(query))
        .child(results)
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

/// Keys the focused field passed on: the Palette chord, the forced save, `?` while the
/// overlay holds focus away from every field (its own toggle), and Esc for a Palette that
/// somehow outlived its own modal dismissal. While the overlay is open it is the one thing on
/// screen: no other chord acts until `?` or Esc closes it.
fn on_key(s: &mut State, ev: &KeyEvent, _tx: &mut Tx) -> bool {
    if s.overlay {
        return match &ev.key {
            Key::Text(t) if t.as_str() == "?" => {
                s.close_overlay();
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
];

fn main() {
    let spec = AppSpec::<State> {
        scenes: SCENES,
        poll: Some(poll),
        on_key: Some(on_key),
        ..AppSpec::new("tabula", (640.0, 480.0), init, view)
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
    use rune::{Env, Ime, Mods, Runtime};
    use tempfile::TempDir;

    /// The full app over a real SQLite database in a fresh temp directory — the same shape the
    /// XDG data home gives the real app, never a mock (spec, "Testing Decisions").
    fn rt_over(dir: &TempDir) -> Runtime<State> {
        let state = State::open(&dir.path().join("notes.db"));
        let mut rt = Runtime::new(state, view, (640.0, 480.0), Env { system_dark: true, scale: 1.0 });
        rt.poll = Some(poll);
        rt.on_key = Some(on_key);
        rt.frame(0.0);
        rt
    }

    /// The element keyed `key`, as the last frame presented it.
    fn element(rt: &Runtime<State>, key: &str) -> rune::ElementInfo {
        rt.elements()
            .into_iter()
            .find(|e| e.key.as_deref() == Some(key))
            .unwrap_or_else(|| panic!("{key} is on screen"))
    }

    /// What the focused block's editor shows: the block's raw markdown source.
    fn note_text(rt: &Runtime<State>) -> String {
        element(rt, "note-edit").text.unwrap_or_default()
    }

    /// Whether some element on screen has role `role` and shows `text`.
    fn shows(rt: &Runtime<State>, role: &str, text: &str) -> bool {
        rt.elements().into_iter().any(|e| e.role == role && e.text.as_deref() == Some(text))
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

        let (_, status_y) = rt.find("status-line").expect("the status line is findable by key");
        let status = rt.presented("status-line").expect("the status line is presented").0;
        assert_eq!(status, [0.0, 480.0 - STATUS_LINE_HEIGHT, 640.0, STATUS_LINE_HEIGHT]);
        assert!(status_y > 480.0 - STATUS_LINE_HEIGHT, "the status line sits at the bottom");

        let note = rt.presented("note").expect("the note surface is presented").0;
        assert_eq!(note, [0.0, 0.0, 640.0, 480.0 - STATUS_LINE_HEIGHT], "the note surface fills everything above the status line");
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
        let saved = || Store::open(dir.path().join("notes.db")).unwrap();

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
        assert_eq!(Store::open(dir.path().join("notes.db")).unwrap().note_count().unwrap(), 0);

        drop(rt); // the session ends: the app state, store in hand, goes down
        let hits = Store::open(dir.path().join("notes.db"))
            .unwrap()
            .search("held", 10, unix_now())
            .expect("search runs");
        assert_eq!(hits.len(), 1, "the note was flushed on the way out");
        assert_eq!(
            Store::open(dir.path().join("notes.db")).unwrap().note_source(hits[0].id).unwrap(),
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
        let seed = Store::open(dir.path().join("notes.db")).unwrap();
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
        let hover = tok::theme(true).hover;
        assert_eq!(element(&rt, "palette-row-1").fill, hover, "Down moved the choice to the second hit");
        assert_ne!(element(&rt, "palette-row-0").fill, hover, "and off the first");

        let (x, y) = rt.find("palette-row-0").expect("the first hit is findable");
        rt.pointer_down(x, y);
        rt.pointer_up(x, y);
        rt.frame(1.0 / 60.0);
        assert!(rt.find("palette").is_none(), "the click opened the note and closed the Palette");
        assert_eq!(note_text(&rt), "# wax", "the clicked hit's note is the one open");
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
        let t = tok::theme(true);
        let mut rt = rt_over(&dir);
        assert_eq!(element(&rt, "save-dot").fill, t.text_secondary, "a fresh note is clean: the dot is dim");

        type_keys(&mut rt, "a thought");
        rt.frame(0.1); // still inside the debounce
        assert_eq!(element(&rt, "save-dot").fill, t.text, "unsaved keystrokes make the dot bright");

        rt.frame(AUTOSAVE_DEBOUNCE + 0.1);
        assert_eq!(element(&rt, "save-dot").fill, t.text_secondary, "the debounced write dims it again");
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
        assert!(wx + ww <= 640.0 - 12.0, "the word count keeps its place at the right edge");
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
        let hits = Store::open(dir.path().join("notes.db"))
            .unwrap()
            .search("para", 10, unix_now())
            .expect("search runs");
        assert_eq!(hits.len(), 1, "the note saved once");
        assert_eq!(
            Store::open(dir.path().join("notes.db")).unwrap().note_source(hits[0].id).unwrap(),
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

    /// Clicking a rendered block puts the cursor in it, at the end of the source line nearest
    /// the click (the ticket's click box; the click's height is what 04 maps).
    #[test]
    fn clicking_a_rendered_block_focuses_it_at_the_nearest_position() {
        let mut rt = rt_over(&TempDir::new().unwrap());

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

        let [x, y, w, h] = rt.presented("block-1").expect("the rendered fence is presented").0;
        rt.pointer_down(x + w / 2.0, y + h * 0.8);
        rt.pointer_up(x + w / 2.0, y + h * 0.8);
        rt.frame(1.0 / 60.0);

        let source = "```\nline one\nline two\nline three";
        assert_eq!(note_text(&rt), source, "the click put the cursor in the fence block");
        assert_eq!(
            element(&rt, "note-edit").edit_range,
            Some([source.len(), source.len()]),
            "at the end of the source line nearest the click"
        );

        // And the cursor is live there: typing lands in that line of the raw source.
        type_keys(&mut rt, "!");
        assert_eq!(note_text(&rt), "```\nline one\nline two\nline three!", "typing continues the clicked line");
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
}
