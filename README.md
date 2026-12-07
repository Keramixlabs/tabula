# tabula

A chromeless, keyboard-first Wayland note taker built with Rust and [GPUI](https://www.gpui.rs/).

- **Inline-render Markdown**: every block renders formatted (CommonMark + GFM, tables, strikethrough, task checkboxes, footnotes, inline images) while the block holding your cursor shows raw source.
- **Single sealed store**: all notes, FTS5 search indexes, and pasted/dropped images live in one SQLite file encrypted at rest with Argon2id + XChaCha20-Poly1305 (single-instance advisory lock, passphrase re-keying, automatic orphaned asset GC, and bulk Markdown import/export).
- **File mode**: open any `.md` file directly (`tabula path/to/note.md`) without touching the store.
- **150+ languages**: fenced code blocks highlighted with `syntect` + `two-face`.
- **Self-contained PDF export**: compiles notes and embedded images to PDF in-process via Typst.
- **7 themes**: live Noctalia desktop palette + 6 static dark themes (Gruvbox, Catppuccin Mocha, Nord, Tokyo Night, Dracula, and Rose Pine).

## Running

With Nix:

```sh
# Run directly with Nix
nix run

# Or build the package + desktop entry
nix build

# Or run from Cargo inside the dev shell:
# Store mode (opens the encrypted notes database)
nix develop -c cargo run --locked -p tabula

# File mode (edits a standalone Markdown file)
nix develop -c cargo run --locked -p tabula -- path/to/note.md
```

Run tests:

```sh
nix develop -c cargo test --workspace --locked
```

## Key Shortcuts

- `Ctrl+N` — New note
- `Ctrl+P` — Palette (search, `› new note`, `› insert image`, `› backup`, `› import markdown`, `› export all`, `› change passphrase`, `› lock`, `! delete`)
- `Ctrl+O` — All Notes (scrollable)
- `Ctrl+F` — Find in note (`F3` / `Shift+F3` or `Enter` / `Shift+Enter`)
- `Ctrl+L` — Lock the sealed store
- `Ctrl+Shift+O` / `Ctrl+B` — Outline pane
- `Ctrl+Shift+I` — Insert image (or paste with `Ctrl+V` / drag-and-drop)
- `Ctrl+T` — Theme picker
- `Ctrl+E` — Export (Markdown / PDF)
- `Ctrl+/` or `F1` — Full keymap overlay

## Documentation

- [Architecture](docs/architecture.md)
- [Features & Shortcuts](docs/features.md)
- [Domain Glossary](GLOSSARY.md)
