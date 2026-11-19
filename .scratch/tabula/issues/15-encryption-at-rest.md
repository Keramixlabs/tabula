# 15: Encryption at rest

**What to build:** The store becomes opaque at rest, unlocked at launch by passphrase. The unlock-credential design — including whether and how a YubiKey participates — is decided at this ticket's start and recorded as an ADR before any code. Backup snapshots are encrypted like the live database.

**Blocked by:** 13, 14

**Status:** resolved

- [x] Credential model decided and recorded as an ADR before implementation
- [x] Launch prompts for passphrase; a wrong passphrase refuses cleanly
- [x] The database file at rest contains no plaintext note content
- [x] Backup snapshots encrypted equivalently
- [x] Tests on temp databases cover unlock, refuse, and backup

## Comments

- The credential model is ADR-0004 (`docs/adr/0004-passphrase-sealed-store.md`), committed
  as its own `docs(#15)` commit before any code: one passphrase, no YubiKey (rejected for
  this phase — a challenge-response key would be the app's first hardware dependency);
  Argon2id (19 MiB / 2 passes, OWASP params, recorded in the container header) stretches
  it; XChaCha20-Poly1305 seals the whole database file — one file still (ADR-0001), no
  schema change.
- The decrypted database lives only in an in-process SQLite connection
  (`sqlite3_deserialize`); every save re-serializes, re-seals under a fresh nonce, and
  atomically replaces the file. No plaintext ever sits on disk, not even transiently —
  there is no unencrypted mode. A store from before encryption (a plaintext SQLite file)
  is adopted: the passphrase chosen at the next launch seals it in place.
- Launch prompts through a new full-window surface (keyed `unlock`): a secure
  `passphrase-field`, Enter submits; first launch (or adoption) shows "choose a
  passphrase", later ones "unlock the store"; a wrong passphrase shows
  "wrong passphrase" and writes nothing; an empty chosen passphrase refuses ("a
  passphrase is needed"). No chord acts while locked; the file a path argument asked for
  waits for the unlock and opens as the buffer the moment the store does. Headless
  tooling runs keep a throwaway store under a throwaway passphrase, so goldens and
  scripts are unchanged.
- Backups are the same seal: the serialized database sealed with the session's key into
  the timestamped snapshot (`Store::backup`), verified to open back only under the
  passphrase.
- Tests: tabula-core `tests/seal.rs` (7 tests — opacity at rest, unlock, refuse, sealed
  backups, adoption of a legacy store, garbage-file refusal, save/update re-seal) plus the
  reworked `tests/store.rs` over sealed stores; the app drives the whole launch headlessly
  in 4 new Runtime tests (prompt + chords inert, wrong-passphrase refusal with the file
  byte-identical, first-launch choice with opacity asserted on disk, path argument waiting
  for the unlock, sealed backup through the Palette command). All pre-existing tests were
  moved onto the passphrase-bearing API. `nix develop -c cargo test --workspace` green.
- Goldens: `--snap` scenes `unlock` and `unlock-refused` land in
  `.scratch/tabula/goldens/15/`; the surfaces were verified by eye as far as this session
  could (the element tree via `--tree`: card, secure `password-input` field, refusal
  message only when refused) — a human glance at the two PNGs is the only step left.
- Accepted cost, recorded in the ADR: concurrent windows over one store are now
  last-writer-whole-file rather than SQLite's busy refusal (v1 already left concurrent
  writers uncoordinated).
