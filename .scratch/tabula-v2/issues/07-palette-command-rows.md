# 07: Command rows in the Palette

**What to build:** A Palette verb appears only when the query fuzzy-matches it: set in mono, led by `›`, a right-hand hint, separated from the note rows by a hairline. Backup runs from there and writes its result into the footer as `backup · written · <file>`.

**Blocked by:** 04

**Status:** resolved

- [x] Typing `back` presents one command row above the notes, mono, `›`-led, with `run` at the right
- [x] Enter runs it and the footer names the snapshot file that was written
- [x] A query that matches no verb shows no command row and no rule
- [x] A test asserts the row's text, its order above the notes, and the footer after the run

## Comments

- The command row: exactly one, pinned above the hits while the query fuzzy-matches `backup` (the existing gate, ticket 05 keeps it out of a file note), mono — the accent `›` mark and the verb's name at the code size (13.5 on 21, a new `typography::command_style()`, one rung above the status line's 11.5), the name in `text_base`, the right-hand `run` hint in `text_faint` at 11.5. The row's own 1px `border_weak` hairline is the rule that separates the command block from the first note row, and it leaves with the row when the query stops matching.
- The row's visible text and accessibility label are the verb itself — `backup`, lowercase, as `BACKUP_COMMAND` spells it — replacing v1's label `Backup`; existing assertions updated where the design changed them.
- Enter — or a click — now runs the command in place: the Palette stays open (v1 closed it) and its foot writes the result `backup · written · <file>`, the word `written` in `text_accent` and the rest in `text_faint`, keyed `palette-foot-verb`/`-written`/`-file`. The result stays until the query changes (`refresh_palette` clears it), then the foot is the keys' own legend again. A backup failure still reports on stderr, never a panic, and writes nothing to the foot.
- The foot's right end keeps ticket 04's legend slot, now counting what the query listed instead of the choice's position: `1 verb · 5 notes` (singular `1 note`), `0 notes` on an empty query — the `{n} of {m}` position indicator was the design's deliberate casualty and its assertions were updated.
- Selection order unchanged: the command row owns index 0, the hits follow, Up/Down wrap through them as one list (`the_palette_moves_by_arrows_and_opens_by_click` untouched and green).
- Tests: `the_backup_row_pins_above_the_hits_while_the_query_matches_its_name` grown to assert the row's text, mark, mark/name colours, hint, order above the notes, absence (row and rule) on a non-matching query, the foot after the run (file name, `written`, its accent ink, the count), and the result clearing on a changed query; `a_click_on_the_backup_row_runs_it` and `the_backup_row_never_appears_for_a_file_note` updated to the new label and the stay-open report; `the_palette_wears_the_strip_head_and_foot` re-aimed at the new count. `nix develop -c cargo test --workspace` green — 186 passed, 0 failed (104 tabula + 82 tabula-core across its nine suites).
- Goldens: no golden box on this ticket; the end-of-loop golden sweep covers the Palette's new row and foot.
