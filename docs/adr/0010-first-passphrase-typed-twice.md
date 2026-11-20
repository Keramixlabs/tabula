# 0010 — The first passphrase is typed twice

ADR-0004 chose the passphrase once, with no confirmation field, and accepted a typo as a bricked store. That acceptance was cheap when the store was plaintext; it is expensive now that sealing is the point and the app holds no recovery path at all. The choosing path asks for the passphrase twice — the second field appears after `↵` — and the unlocking path still asks once. Amends ADR-0004.
