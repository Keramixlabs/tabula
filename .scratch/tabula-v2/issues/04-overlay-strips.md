# 04: The overlay strip

**What to build:** Every overlay — Palette, All Notes, keymap, theme, export — wears the leaf's strip language: a thin mono head with the label left and the dismiss hint right, ruled rows, a footer carrying keys on the left and a count or legend on the right. No floating rounded card, no accent-tinted surface anywhere.

**Blocked by:** 03

**Status:** resolved

- [x] All five overlays share the head/foot structure and read `--color-surface` with `--color-line` hairlines
- [x] The selected row sits on `--color-elevated`; no overlay fills with an accent
- [x] A test asserts each overlay's head label and hint text
- [ ] Goldens for all five overlays land in `goldens/04/` and were checked by eye

## Comments

- All five overlays — Palette, All Notes, keymap, theme picker, export picker — wear one strip language, built from two shared helpers (`overlay_head` / `overlay_foot`): mono head label left (`ctrl+p · palette`, `ctrl+o · all notes`, `? · keymap`, `ctrl+t · theme`, `ctrl+e · export`) and dismiss hint right (`esc`, `esc closes`), over a 1px `border_weak` rule
- Every overlay grounds on `bg_deep` (the design's surface) with a 1px `border_base` fence, radius 0, `kit.elevate` kept; body rows are ruled with a 1px `border_weak` bottom border and the selected row fills `layer_01` (the design's elevated) — no accent-tinted surface anywhere, accent appears only as ink (the theme picker's `CURRENT` mark)
- Feet carry keys left in `text_faint` (`↑↓ move · ↵ open`, `? toggles`, `↑↓ move · ↵ apply`) and a count or legend right (`{n} of {m}` for the Palette, `{n} of {m} · newest first` for All Notes, `9 chords` for the keymap, exactly `ground · ink · accent` for the theme picker); the export picker's foot names the chosen kind's default file left and `{n} words · {kb} KB · ↵ write` right, and its rows are prose names (`markdown`, `PDF`) with a muted description line under them
- Theme picker rows: name plus three 12x12 square chips from `ThemeId::roles()` (bg / text / accent), the active row marked `CURRENT` in `text_accent` at the right
- Key handling untouched; existing assertions updated only where the design changed them: selected-row fills moved from the hover token to `layer_01`, overlay grounds from `layer_02`/`bg_base` to `bg_deep`, and the export row's name from `Markdown` to `markdown`
- New tests: `the_palette_wears_the_strip_head_and_foot`, `the_all_notes_list_wears_the_strip_head_and_foot`, `the_keymap_overlay_wears_the_strip_head_and_foot`, `the_theme_picker_wears_the_strip_and_marks_the_current_row`, `the_export_picker_wears_the_strip_and_names_the_default_file` — `nix develop -c cargo test --workspace` green (99 tabula + 82 core, 0 failed)
- Repaired on the way: `tabula-core`'s PDF tests still `include_bytes!`'d the Inter/Plex faces ticket 02 removed, which broke the workspace suite at HEAD; they now point at the shipped Source Serif 4 / JetBrains Mono faces, exactly what their own doc comments say they should embed
- Goldens deferred to one sweep at the end of the loop (as tickets 01–03 did), so the fourth box stays unticked: `goldens/04/` lands with the end-of-loop golden pass and its by-eye check
