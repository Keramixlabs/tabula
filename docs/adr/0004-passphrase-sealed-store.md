# 0004 — Passphrase-sealed store (no YubiKey)

The unlock-credential model, decided as ticket 15 began: **one passphrase, no YubiKey**.
Argon2id stretches it; XChaCha20-Poly1305 seals the whole database file. The one file
ADR-0001 promised stays one file — now opaque at rest — and the schema never changes,
which is the deferral cost the v1 design banked on.

Decisions:

- **Passphrase only.** A YubiKey was considered and rejected for now: a challenge-response
  slot makes the store restorable only beside the key, and CTAPHID support would be the
  app's first hardware dependency. The passphrase is the whole design; a key can join
  later as an *additional* unlock factor without touching the container format.
- **The whole file is sealed, not columns or rows.** Notes' raw source is user property and
  FTS5 must keep searching it, so per-value encryption would either break search or leak
  through the index. ADR-0001 already said encryption "applies to the whole file at once."
- **Container**: a small header — magic, salt, Argon2id parameters — then the database
  bytes under XChaCha20-Poly1305 with a fresh random nonce per write. Parameters live in
  the header so they can strengthen later without a new format. Authentication failure is
  the refusal: a wrong passphrase — and a corrupt file — are both answered by the same
  clean "will not open."
- **No plaintext ever sits on disk, not even transiently.** Unlock decrypts the database
  into an in-process SQLite connection (`sqlite3_deserialize`); every save re-serializes,
  re-seals and atomically replaces the file. There is no unencrypted mode and no temp
  database beside the sealed one.
- **First launch chooses the passphrase** (chosen once, no confirmation field — a personal
  app's one-time ceremony; a mistyped first passphrase locks the notes, accepted). A store
  file from before encryption (a plaintext SQLite database) is *adopted*: the passphrase
  chosen at the next launch seals it, in place, before anything else is written.
- **Backups are sealed the same way**: a snapshot is the serialized database sealed with
  the same key, so a backup is still one copyable file — unreadable without the passphrase,
  like the live store.
- **Accepted cost, concurrency**: the file is replaced whole on every save, so two windows
  over one store are last-writer-whole-file rather than v1's SQLite-busy refusal. v1 already
  left concurrent writers uncoordinated; a single-user note store takes the simpler model.
