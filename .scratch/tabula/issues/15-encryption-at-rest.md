# 15: Encryption at rest

**What to build:** The store becomes opaque at rest, unlocked at launch by passphrase. The unlock-credential design — including whether and how a YubiKey participates — is decided at this ticket's start and recorded as an ADR before any code. Backup snapshots are encrypted like the live database.

**Blocked by:** 13, 14

**Status:** claimed

- [ ] Credential model decided and recorded as an ADR before implementation
- [ ] Launch prompts for passphrase; a wrong passphrase refuses cleanly
- [ ] The database file at rest contains no plaintext note content
- [ ] Backup snapshots encrypted equivalently
- [ ] Tests on temp databases cover unlock, refuse, and backup
