# 08: Delete, the one destructive verb

**What to build:** A store note can be deleted from the Palette. The command row becomes the question — `delete this note? no undo`, with `↵ yes · esc keeps it` at the right — any other keystroke cancels, and `↵` removes the note from the store and lands on a blank leaf. It does not exist for a file note.

**Blocked by:** 07

**Status:** resolved

- [x] `tabula-core` gains a delete on the store seam; a test proves the row is gone and its FTS entry with it
- [x] The confirm state lives in the same row — no second overlay, no dialog
- [x] Any key but `↵` cancels and leaves the store byte-identical
- [x] After deletion the app shows a blank leaf; in a file note no delete command exists
- [ ] Goldens for the confirm state land in `goldens/08/` and were checked by eye

## Comments

- The store seam: `Store::delete_note(id)` removes the note's row and its FTS5 mirror in one transaction (an `unchecked_transaction` over the store's one `&Connection`), re-sealing the whole file on the way out (ADR-0004), and reports whether anything was removed — a note the store does not hold is a clean no-op whose transaction rolls back uncommitted, the file never re-sealed over it. Core tests: `a_deleted_note_is_gone_from_search_and_the_list_while_the_others_survive` (search and the list no longer find it, the other note keeps its row and stays findable) and `deleting_a_note_the_store_does_not_hold_is_a_clean_no_op` (nothing removed, the store's file byte for byte what it was).
- The Palette's second command, `delete` (`DELETE_COMMAND`), listed after `backup` whenever both fuzzy-match, above the hits: shown only while the open note is a store note that has already been written (`Buffer::Store { note_id: Some(_) }`) — a fresh, never-saved note has nothing to delete, and a file note never sees the row, the buffer's bytes least of all. Selection, the hits' keys and the foot's count all follow the two command rows as one list (`2 verbs · N notes` when both show).
- The confirm is the row itself: Enter — or a click — turns `palette-row-{n}` into the question, label `delete this note? no undo`, its mark still `!`, the right-hand hint `↵ yes · esc keeps it` — no second overlay, no dialog. The mark is `kit.c.text_accent` as ink, the label `kit.c.text_base` at the mono command size, the hint `kit.c.text_faint`; no red was invented and the amber save colour was never touched (amber means "unsaved" and nothing else).
- While the question stands, the query field's key handler takes every key first: Enter deletes; Esc cancels and keeps the Palette's own modal dismissal on its way past (the Palette closes as usual); any other key cancels in place, consumed, so the query never moves and the store stays byte-identical. A click on the question cancels it — Enter is the only key that answers. `refresh_palette` clears a standing confirm with every query change, as it clears backup's result.
- The confirming Enter: the note's row and its FTS mirror leave the store, the Palette closes, and the app lands on a blank leaf — `load_source("")`, `Buffer::Store { note_id: None }`, nothing dirty — so the buffer never writes to the deleted note again; what is typed next is a note of its own once the debounce writes it. A failure reports on stderr, never a panic.
- Tests: `the_delete_row_appears_only_for_a_saved_store_note` (absent over a never-saved note, present over the opened store note with its mark, mark/name/hint colours, one row, gone with the query); `cancelling_the_delete_confirm_leaves_the_note_and_the_store_byte_identical` (the question's text and answer hint, a non-Enter key cancels with the Palette open, Esc closes as usual, the store's file byte for byte what it was, a fresh launch still finds the note); `confirming_the_delete_removes_the_note_and_lands_on_a_blank_leaf` (blank leaf, untitled, zero words; nothing findable through the store or a fresh launch; the other note alone; typing afterwards becomes its own note, the deleted one stays deleted); `the_delete_row_never_appears_for_a_file_note` (no row, the file untouched, the store kept every note). `nix develop -c cargo test --workspace` green — 192 passed, 0 failed (108 tabula + 84 tabula-core across its nine suites).
- Goldens: the `goldens/08/` box is left for the end-of-loop golden sweep, as the loop's convention has it; the confirm state is fully covered by the Runtime tests above.
