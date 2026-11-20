# 05: A blank leaf on launch, and file mode without the passphrase

**What to build:** A store launch prompts and then lands on a blank leaf — never the note you were in last. `tabula some.md` opens the file at the caret with no prompt at all; the store stays sealed until a store surface asks for it, and cancelling returns to the file untouched. `Ctrl+N` saves the buffer and gives a blank leaf.

**Blocked by:** None (can start immediately)

**Status:** resolved

- [x] A fresh launch after typing lands on an empty note (asserted on the element tree)
- [x] `Ctrl+N` from a typed note saves it and presents a blank leaf
- [x] A file launch renders the file's first block with no prompt and no store opened
- [x] Invoking the Palette from a file note prompts; cancelling returns to the same file, byte-identical
- [x] Tests cover all four on temp stores and files

## Comments

What landed (behaviour only — the unlock prompt keeps today's look, ticket 06 owns it):

- `State::launch` with a pending file reads the file straight into the buffer as
  `Buffer::File` over the placeholder store, no lock at all; a read failure is the clean
  stderr error and the store's own launch is what is left. The `pending_file` state field
  is gone — nothing waits behind a prompt any more.
- `Lock` gained `then: Option<PendingSurface>` (Palette / All Notes): `open_palette` and
  `open_all_notes` check `store_open()` (the placeholder store has no path) and put the
  unlock prompt in place instead; `State::unlocked` opens the surface the passphrase was
  asked for; Esc at that prompt cancels back to the file note untouched. The launch's own
  prompt carries `None` and Esc still does nothing there.
- `Ctrl+N` (`State::new_note`): saves the buffer first, then a blank leaf with no note id.
  In a file note it does nothing — a blank leaf would have to silently open the sealed
  store, which this ticket forbids.
- The Palette's Backup row never appears while the buffer is a file note; ticket 14's
  `file_modes_backup_snapshots_the_store_and_leaves_the_file_alone` was replaced by
  `the_backup_row_never_appears_for_a_file_note`, since Backup from a file note is now
  deliberately absent (ticket 07 owns command rows).
- `State::open` / `State::open_file` signatures unchanged; headless tooling runs
  unaffected. The `?` keymap does not yet list `Ctrl+N` — ticket 11 owns the keymap table.

Tests (all on temp stores and files, through the in-test `Runtime`):

- `a_store_launch_lands_on_a_blank_leaf_never_the_note_typed_last`
- `ctrl_n_saves_the_typed_note_and_presents_a_blank_leaf`
- `a_file_launch_opens_the_file_with_no_prompt_and_the_store_stays_sealed`
- `a_store_surface_from_a_file_note_prompts_unlocks_or_cancels_back_to_the_file`
- `the_backup_row_never_appears_for_a_file_note`

`nix develop -c cargo test --workspace`: all green.
