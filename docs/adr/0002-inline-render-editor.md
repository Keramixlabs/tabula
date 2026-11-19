# 0002 — Inline-render editor

We build the Typora-style model: the note renders as formatted markdown everywhere except the block holding the cursor, which shows its raw source. A single raw text area plus a preview pane — the easy, battle-tested path — was rejected because "write in preview mode, formatted as you go" is the product's core experience, not a nicety. A split-pane pass is allowed as an internal dev milestone only, never a shipped mode. Consequence: cursor-to-position mapping, block navigation, and per-block focus mounting are the app's hardest problems, accepted knowingly.
