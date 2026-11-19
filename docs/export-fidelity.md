# Export fidelity: the PDF's accepted drift from the in-app render

ADR-0003 accepted one cost up front: the exported PDF is "typographically its own thing,
close to but not identical to the in-app render." This note is the itemized bill of that
cost — what differs, why, and what was chosen instead. It covers the **PDF** export
(ticket 13, `tabula_core::pdf`); the **markdown** export has no drift by design (it is the
stored source, byte for byte).

## Why the drift exists at all

The in-app render is a Wayland surface laid out by Rune over the active theme's kit and
the app's typography ladder. The PDF is compiled by embedded Typst from the note's
markdown. Sharing the renderer would mean wrapping rendered pages as images — rejected in
ADR-0003 because text would stop being selectable. So the two renders share their *fonts*
(the same embedded Inter and IBM Plex Mono faces) and their *content*, and nothing else.

## The accepted drift

- **Page and margins.** The in-app render is a scrolling column with a 640-point measure.
  The PDF is paginated — Typst's default A4 page with its default margins. A long note
  becomes pages, not a longer scroll.
- **Heading sizes and weight.** The app ladders headings 24 / 19 / 16.5 / 14.5 pt; the
  PDF uses Typst's own heading scale. Sizes differ, the hierarchy does not.
- **Colors.** The PDF is a print document: black-ish text on white, Typst's own link
  styling, Typst's own raw-block highlighting colors. The six dark themes do not follow
  the note into the PDF.
- **Task checkboxes.** Rendered as small drawn squares — hollow for open, filled for done
  — rather than the app's themed checkbox controls, so no glyph is asked of a font that
  may not have one.
- **List spacing.** Loose lists (items separated by blank lines) export tight: every item
  one line height apart, as Typst lays same-marker lists.
- **Block quotes and thematic breaks.** Typst's `quote` block and full-width `line`, not
  the app's themed callout edge and rule styling.
- **Raw HTML and images.** Raw HTML rides along as literal text (it has no Typst
  counterpart); an image's alt text rides along in place of its pixels (the export never
  reads a file — ADR-0003's self-contained promise holds world-wide).
- **Frontmatter.** Never printed. The note's derived title becomes the PDF's document
  metadata (`#set document(title: …)`); every other key is the user's property, as ever.

## Deliberately identical

- **The text itself.** Every character of the note's prose, code, table cells, task items
  and link labels — selectable, searchable, copyable. The core test proves it
  extract-and-assert (`tabula-core`'s `tests/pdf.rs`); the Runtime test proves it through
  the whole app flow.
- **Construct structure.** Headings stay headings, lists stay lists (nesting preserved,
  ordered starts preserved), tables stay tables with their column alignments, fenced code
  stays fenced (Typst re-highlights it by language), links stay live.
- **Fonts.** The same embedded faces every surface renders with — the PDF embeds a
  subset, so it opens identically on a machine with nothing else installed.

## The upside banked

As ADR-0003 records: if math ever returns, Typst already renders it — the export path is
the return path.
