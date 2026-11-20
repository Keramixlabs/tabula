# 06: The unlock prompt, drawn as the leaf

**What to build:** The prompt stops being a card and becomes the leaf: a mono eyebrow, the passphrase field where the title will sit, a hairline under it, a hint row (`unlock the store` / `↵ unlock`). First run asks twice — the second field after `↵`, labelled `once more`. A refusal is one mono line in `--color-pending` under the hairline and the field keeps its place. No buttons.

**Blocked by:** 03

**Status:** resolved

- [x] The unlocking state matches the canvas frame `00 · unlocking`
- [x] First run presents `once more` after the first `↵`, and only then seals
- [x] A wrong passphrase writes nothing, shows the refusal line, and keeps the typed field cleared in place
- [ ] Goldens for all three states land in `goldens/06/` and were checked by eye

## Comments

The first three boxes are asserted on the element tree through the in-test `Runtime` — the
eyebrow (`tabula · sealed` / `tabula · first launch`), the field as one ~56-point row with a
1-point hairline directly under it, the hint row (`unlock the store` / `choose a passphrase`
at the left, `↵ unlock` / `↵ next` / `↵ seal the store` at the right, following the active
field), the quiet foot (`one field, then the leaf` / `no button`), and no element of role
`button` anywhere on the surface. The fourth box (the goldens, checked by eye against the
canvas) is left open for the end-of-loop golden sweep; the scenes it needs are pinned and
rendering: `unlock`, `unlock-refused`, `unlock-first`, `unlock-once-more`.

What landed:

- `passphrase_surface` is rebuilt: no card, no `role="dialog"`, no centring into a panel —
  the prompt sits on `bg_base` in the note's own measure (`typography::MEASURE`, `.shrink()`,
  `NOTE_MARGIN`, `NOTE_TOP`), so its left gutter is the note's. The eyebrow is mono 11.5 in
  `text_muted`; the refusal is the one line in `warning.fg` (the theme's authored `pending`
  role, per the spec's `--color-pending`); the foot is `text_faint`. The framework's secure
  `text_input` stays for both fields (new `unlock_field` helper), with Enter as the only
  acting key and no button anywhere.
- `typography::passphrase_style`: the masked passphrase in the mono at the title scale — 26
  on 56, tracking 2 — no new family, no new size-ladder rung (its own test pins the numbers).
- First run asks twice (ADR-0010): `Lock` gains `again: Option<TextEdit>` and
  `refused: Option<Refusal>` (`Wrong` / `Empty` / `Mismatch`, each its own wording). The
  first `↵` stands the passphrase — the field goes inactive (unfocused, out of the focus
  order, its mask dimmed) and `once more` appears above the second field, its empty state the
  italic muted `type it again`. A match on the second `↵` seals the store; a mismatch shows
  `the two passphrases do not match` and starts the choice over, the first field keeping its
  place, cleared. An empty first field still refuses (`a passphrase is needed`) — the store is
  never sealed to nothing, and no refusal ever writes the store file.
- `State::unlocked` now takes the `Lock` it dismisses (the prompt comes off the state while
  it answers, in `submit_passphrase`); ticket 05's behaviour is untouched — the launch's own
  prompt swallows Esc (asserted), and a prompt standing in front of a surface
  (`Lock::then`) still cancels back to the file note on Esc.

Tests (all through the in-test `Runtime`, on temp stores; every existing test kept green,
assertions updated only where the copy deliberately changed):

- `a_launch_over_a_sealed_store_prompts_unlocks_and_refuses_cleanly` — grew the leaf's frame
  assertions (eyebrow, 56-point row, hairline directly under, hint row, foot, no buttons,
  the note's gutter) and the new refusal copy, `that passphrase does not open this store`,
  in the warning ink, the store file byte for byte what it was.
- `a_first_launch_chooses_the_passphrase_twice_and_the_store_is_opaque_at_rest` (renamed) —
  the first-launch eyebrow and `↵ next` hint, the empty refusal, `once more` after the first
  `↵` with the first field inactive and the second focused, nothing sealed until the second
  `↵`, then the store opaque at rest as before.
- `a_first_runs_mismatch_refuses_and_starts_the_choice_over` — the launch prompt swallows
  Esc, a mismatch refuses with its own wording and returns to the first field (cleared,
  `↵ next` again), nothing written, and the retyped, confirmed passphrase opens the store
  while the mismatched one never did.
- `a_store_launch_lands_on_a_blank_leaf_never_the_note_typed_last` and
  `ctrl_n_saves_the_typed_note_and_presents_a_blank_leaf` — typed twice, being first runs.

`nix develop -c cargo test --workspace`: all green.
