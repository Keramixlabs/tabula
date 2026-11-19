# tabula

A keyboard-first, focus-mode note taker built with Rune: quick capture, one SQLite file, no dangling files.

## Language

**Note**:
A markdown document with optional YAML frontmatter, stored in the SQLite database — never a loose file on disk.
_Avoid_: page, document, file

**Focus mode**:
The chromeless, text-first state the app always opens in: no sidebars, no menus, one status line, one fresh note.
_Avoid_: zen mode, distraction-free mode

**Status line**:
The single strip of permanent chrome in focus mode.
_Avoid_: toolbar, footer

**Palette**:
The fuzzy finder that opens old notes; the primary way back into anything not on screen right now.
_Avoid_: search bar, command bar

**File mode**:
Passthrough editing of a `.md` file given on the command line: saves go to that file, SQLite is untouched.
_Avoid_: external note, linked note

**Ephemeral**:
How a note was *used* — captured quickly, probably never opened again — never a retention property. Notes are never deleted automatically.
_Avoid_: scratch TTL, auto-expiring, disposable

**Inline render**:
The editing model: every block renders formatted except the one holding the cursor, which shows its markdown source.
_Avoid_: WYSIWYG, live preview, split pane

**Outline**:
The heading tree of the open note, shown in a collapsible side pane.
_Avoid_: TOC, sidebar

**All Notes**:
The browsable list of every note — recent first, fuzzy-filterable — the Palette's big brother, opened with `Ctrl+O`.
_Avoid_: library, archive

**Sealed store**:
The note database at rest — encrypted whole under the passphrase, unlocked once per launch (ADR-0004). No readable byte of any note is ever on disk.
_Avoid_: encrypted database, vault, keychain
