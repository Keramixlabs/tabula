//! PDF export end to end, the core half (ticket 13): the note's markdown converts to
//! Typst source, Typst embedded as a library compiles it, and the PDF that comes out holds
//! the note's own text — extract-and-assert, the ticket's core box. The fonts are the same
//! faces the app embeds (`crates/tabula/assets/fonts`), so what this test typesets is what
//! the app exports.

use tabula_core::pdf;

const INTER: &[u8] = include_bytes!("../../tabula/assets/fonts/Inter-Regular.ttf");
const PLEX_MONO: &[u8] = include_bytes!("../../tabula/assets/fonts/IBMPlexMono-Regular.ttf");

/// The note's exported bytes: markdown to Typst to PDF, over the app's own faces, with the
/// text a reader can select — never an image of a page (ticket 13's core box, ADR-0003's
/// rejection of the PNG-wrapping path).
#[test]
fn the_exported_pdf_holds_the_notes_own_text() {
    let source = "\
# harbor lights

ships after dark keep their own weather.

- [ ] chart the pier
- [x] warm the lantern

| port | notes |
| ---- | ----- |
| pier | lanterns |

```rust
println!(\"harbor\");
```

[the tide](https://example.com/tide)
";
    let bytes = pdf::compile(source, &[INTER, PLEX_MONO]).expect("the note compiles to a PDF");
    assert!(bytes.starts_with(b"%PDF-"), "the bytes are a PDF");

    let text = pdf_extract::extract_text_from_mem(&bytes).expect("the PDF's text extracts");
    assert!(text.contains("harbor lights"), "the heading's text is in the PDF");
    assert!(text.contains("ships after dark keep their own weather."), "the paragraph's text is in the PDF");
    assert!(text.contains("chart the pier"), "the open task's text is in the PDF");
    assert!(text.contains("warm the lantern"), "the done task's text is in the PDF");
    assert!(text.contains("port"), "the table's header is in the PDF");
    assert!(text.contains("lanterns"), "the table's cells are in the PDF");
    // Typst highlights raw code token by token, so extractors re-space it; the characters
    // themselves are what proves the code is real, selectable text.
    let compact: String = text.chars().filter(|ch| !ch.is_whitespace()).collect();
    assert!(compact.contains("println!(\"harbor\");"), "the fenced code is in the PDF");
    assert!(text.contains("the tide"), "the link's text is in the PDF");
}

/// The export is self-contained (ticket 13's third box): the compiled bytes carry their own
/// font — the app's embedded face, subset — so the PDF opens with nothing else installed,
/// exactly the ADR-0003 constraint.
#[test]
fn the_export_carries_its_own_font() {
    let bytes = pdf::compile("# harbor lights\n", &[INTER, PLEX_MONO]).expect("the note compiles");
    let embedded = String::from_utf8_lossy(&bytes);
    assert!(embedded.contains("/FontFile2"), "the PDF embeds its font program");
}

/// The same note exports to the same bytes every time it is asked — the export carries no
/// clock, so a re-export is a byte-identical copy, not a second opinion.
#[test]
fn the_same_note_exports_to_the_same_bytes() {
    let source = "# wax tablets\n\nwipe, write, wipe.\n";
    let first = pdf::compile(source, &[INTER, PLEX_MONO]).expect("the first export");
    let second = pdf::compile(source, &[INTER, PLEX_MONO]).expect("the second export");
    assert_eq!(first, second, "no clock, no metadata churn: the bytes agree");
}
