# 10: The file note — chip, no verbs, export in place

**What to build:** A file note is marked in the status line by a mono `file` chip (3px radius) before the title. Store verbs are absent: no Backup, no Delete, and no Palette/All Notes entries that would silently need the store without unlocking. `Ctrl+E` writes beside the file with no dialog and echoes `in place · <path>`.

**Blocked by:** 05, 04

**Status:** resolved

- [x] The chip renders in the status line only for file notes, and the title still leads the line
- [x] Export writes the file atomically with no dialog; the footer echoes the path
- [x] Backup and Delete are absent from the Palette in a file note
- [x] Tests cover the chip, the in-place write and the absent verbs

## Comments

The chip is one word in the status line's left end, between the save dot and the title: mono 11.5 (`status_style`), `kit.c.text_base`, on a 1px `kit.c.border_base` border at the design's one 3px radius besides key caps, ~5pt horizontal padding, no fill. Store notes never show it; the title, the save dot, the word count and the `?` keep their places.

`Ctrl+E` still opens the export picker; the markdown row from a file note writes straight back to the file — `sync_focused` first so the bytes written are the bytes on screen, then `file_mode::save_source`, the existing sibling-temp-then-rename atomic path — and no dialog ever opens. The store's note rows are never written on the way. The status line then echoes `in place · <path>` after the title, the word on `kit.c.text_accent` and the path on `kit.c.text_faint`, both mono; the next keystroke into the note takes it away (a note switch clears it too). The picker's PDF row from a file note keeps its save dialog: a compiled PDF has no in-place home in a `.md` file, and ticket 13's export-as-elsewhere behaviour stands (`file_mode_exports_the_note_as_pdf_elsewhere`). A store note's export is unchanged in both kinds.

Store verbs needed no code: tickets 07 and 08 already gate the Backup and Delete rows on a store buffer, and the existing tests `the_backup_row_never_appears_for_a_file_note` and `the_delete_row_never_appears_for_a_file_note` verify it here.

Tests (Runtime, through the app's own text system): `a_file_note_wears_the_file_chip_and_a_store_note_never_does` (the chip's word, ink, radius, absence of fill, place ahead of the title, and its absence over a store note); `a_file_notes_export_writes_in_place_with_no_dialog_and_the_status_line_echoes_it` (no dialog interaction, the file's bytes, the echo's word and path and their two inks, the store untouched, the echo clearing on the next keystroke); `a_typed_then_exported_file_notes_bytes_match_what_is_on_screen` (a dirty, multi-block buffer exported mid-debounce writes exactly what the editor holds, separators and all). The old `file_mode_exports_as_elsewhere_without_touching_the_file` — ticket 12's third box, which this ticket supersedes — became the in-place test.

Colours come only from theme roles; the chip's 3px is the only radius added, everything else square; mono for the chip and the echo; no new dependencies; no network. `nix develop -c cargo test --workspace`: 197 passed, 0 failed.
