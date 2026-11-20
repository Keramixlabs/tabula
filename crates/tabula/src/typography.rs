//! tabula's type system: the families, faces and sizes every surface reads, chosen rather
//! than defaulted (ADR-0005). Like [`crate::theme`], this is data the view reads, never code
//! it re-derives: prose is **Source Serif 4** and every label, key cap and code span is
//! **JetBrains Mono**, and the five faces ship inside the binary (`AppSpec::fonts`), so the
//! app renders identically on any machine — no host fontconfig, no fallback face — and the
//! goldens are deterministic.
//!
//! The sizes come from the design's scale: prose 15.5 on 26.5, headings 30, 21, 17 and then
//! 15.5 for level four and deeper (rendered muted), code 13.5 on 21, and a status line of
//! mono 11.5 — the one quiet size, because chrome and prose are different materials. Note
//! headings are the same serif set *italic*: hierarchy comes from the page's rhythm, not from
//! boldness. The note column holds a 640-pt measure centred in the window, its sides padded
//! generously; a window narrower than the measure shrinks it edge to edge.

use rune::TextStyle;
#[cfg(test)]
use rune::text::TextSystem;
use rune_kit::{Kit, MarkdownStyle};

/// The prose family: Source Serif 4, the book face the app ships.
pub const PROSE: &str = "Source Serif 4";

/// The code family: JetBrains Mono, the mono the app ships for every label as well as for
/// code — rendered code blocks, inline code, the status line, the key caps, the overlay
/// heads, and the raw source of a fenced construct under the cursor.
pub const MONO: &str = "JetBrains Mono";

/// The faces behind [`FAMILIES`], embedded from `assets/fonts/` — Source Serif 4 Regular,
/// Italic and SemiBold (the third for `strong` in a note), JetBrains Mono Regular and Medium
/// (the second for the emphasis the status line and key caps carry). OFL licences sit beside
/// them.
pub const FONT_FILES: &[&[u8]] = &[
    include_bytes!("../assets/fonts/SourceSerif4-Regular.ttf"),
    include_bytes!("../assets/fonts/SourceSerif4-Italic.ttf"),
    include_bytes!("../assets/fonts/SourceSerif4-SemiBold.ttf"),
    include_bytes!("../assets/fonts/JetBrainsMono-Regular.ttf"),
    include_bytes!("../assets/fonts/JetBrainsMono-Medium.ttf"),
];

/// The prose and mono slots every style names (never a family spelled inline): the view's
/// `Family::Sans` text renders Source Serif 4, its `Family::Mono` text JetBrains Mono.
pub const FAMILIES: (&str, &str) = (PROSE, MONO);

/// The window a launch opens: wide enough for the 640-pt measure with generous gutters,
/// short enough for a quick-capture surface a tiling WM will resize anyway.
pub const WINDOW: (f32, f32) = (720.0, 540.0);

/// The smallest window the user can resize to: the measure shrinks edge to edge, and the
/// status line's two ends stay apart.
pub const MIN_WINDOW: (f32, f32) = (420.0, 360.0);

/// The note column's measure: the widest line a note's prose runs, centred in whatever room
/// the window gives. Wide windows centre it; narrow ones shrink it edge to edge.
pub const MEASURE: f32 = 640.0;

/// The window width the All Notes table folds at (ticket 09): narrower than this, the tags
/// column rides inline after the title and the edited date goes relative; the rank gutter
/// never folds.
pub const TABLE_FOLD: f32 = 640.0;

/// The measure's side padding: the blank gutter between the window and the note.
pub const NOTE_MARGIN: f32 = 48.0;

/// The space between the note's top and its first block.
pub const NOTE_TOP: f32 = 28.0;

/// The space between the note's blocks.
pub const BLOCK_GAP: f32 = 12.0;

/// The text system the tests drive the app through — the same faces and slots the windowed
/// `AppSpec` gives the framework's headless runs, so what the Runtime asserts is what the
/// window shows. The windowed run never calls this: the framework builds its text system from
/// `AppSpec::fonts`/`families` itself, so this constructor exists for the test seam alone.
#[cfg(test)]
pub fn text_system() -> TextSystem {
    TextSystem::new(FONT_FILES, FAMILIES)
}

/// Prose everywhere: the note's editor and rendered blocks, the Palette's query, the All
/// Notes filter. 15.5 on 26.5, the design's 1.72.
pub fn note_style() -> TextStyle {
    TextStyle::new(15.5, 400.0).lh(26.5)
}

/// Every label in the app: the status line, key caps, overlay heads, ranks and counts. Mono,
/// 11.5, tracked a touch so a line of caps reads as a strip rather than as prose.
pub fn status_style() -> TextStyle {
    TextStyle { tracking: 0.5, ..TextStyle::new(11.5, 400.0).mono() }
}

/// A Palette command row's own rung (ticket 07): the mono at the code size, 13.5 on 21 — one
/// step above the status line's 11.5, so a verb reads as a label without dressing as chrome.
pub fn command_style() -> TextStyle {
    TextStyle::new(13.5, 400.0).lh(21.0).mono()
}

/// The focused block's raw-source style (ADR-0002): prose constructs edit in the sans, a
/// fenced code construct's source — open or closed — edits in the mono, as it renders.
pub fn source_style(fenced: bool) -> TextStyle {
    if fenced { note_style().mono() } else { note_style() }
}

/// The unlock prompt's field (GLOSSARY, ticket 06): the masked passphrase in the mono at the
/// note's title scale — 26 on 56, tracked so the mask reads as a row of characters rather
/// than prose — the one row the leaf gives it where the note's title will sit once the store
/// is open, underlined by a hairline and framed by nothing else.
pub fn passphrase_style() -> TextStyle {
    TextStyle { tracking: 2.0, ..TextStyle::new(26.0, 400.0).lh(56.0).mono() }
}

/// The note's markdown look, built from the active theme's kit (ticket 08 keeps every colour
/// there) with the type stepped deliberately on top of it: the body matches the editor's
/// 15-on-24 so a note reads one size however a block is held; the headings ladder 24, 19,
/// 16.5, then 14.5 for level 4 and deeper (the muted rung); code blocks sit at 13.5 on 21 in
/// the mono, which inline code's 0.9 × body scale lands on too.
pub fn markdown_style(kit: &Kit) -> MarkdownStyle {
    let body = note_style();
    let heading =
        |size: f32, lh: f32, weight: f32| TextStyle { size, weight, line_height: lh, italic: true, ..body };
    let code = TextStyle { size: 13.5, line_height: 21.0, ..kit.ty.mono };
    MarkdownStyle::from_kit(kit)
        .body_font(body)
        .heading_font(1, heading(30.0, 36.0, 400.0))
        .heading_font(2, heading(21.0, 30.0, 400.0))
        .heading_font(3, heading(17.0, 27.5, 400.0))
        .heading_font(4, heading(15.5, 26.5, 400.0))
        .code_block_font(code)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Prose is the serif and every label the mono, and the five faces those slots name ship
    /// inside the binary — no host font is ever asked for.
    #[test]
    fn prose_is_the_serif_labels_are_the_mono_and_the_faces_ship() {
        assert_eq!(FAMILIES, ("Source Serif 4", "JetBrains Mono"));
        assert_eq!(FONT_FILES.len(), 5, "three serif faces and two mono weights");
    }

    /// The app's own text system names the shipped slots, so `Family::Sans` and
    /// `Family::Mono` styles resolve to the embedded faces, never a fallback.
    #[test]
    fn the_text_system_names_the_shipped_families() {
        let text = text_system();
        assert_eq!(text.families(), ("Source Serif 4", "JetBrains Mono"));
    }

    /// Prose is 15.5 on 26.5 and every label mono at 11.5; the raw source shares the prose
    /// rhythm, a fenced construct's source the mono family at the same size.
    #[test]
    fn the_sizes_are_chosen_and_the_source_matches_the_prose() {
        let prose = note_style();
        assert_eq!((prose.size, prose.line_height), (15.5, 26.5));
        assert_eq!(prose.family, rune::Family::Sans);
        assert_eq!(status_style().family, rune::Family::Mono, "the status line is a label, so it is mono");
        assert_eq!(status_style().size, 11.5);
        let command = command_style();
        assert_eq!(command.family, rune::Family::Mono, "a command row is a label, so it is mono");
        assert_eq!((command.size, command.line_height), (13.5, 21.0), "at the code size, a rung above the status line");
        assert_eq!(source_style(false), prose, "a prose block's source edits in the serif");
        let fenced = source_style(true);
        assert_eq!(fenced.family, rune::Family::Mono, "a fence's source edits in the mono");
        assert_eq!((fenced.size, fenced.line_height), (15.5, 26.5), "at the prose size, only the family changes");
    }

    /// The unlock prompt's field (ticket 06): mono at the note's title scale — one
    /// 56-point row, tracked so the mask reads as a row of characters — the only size
    /// between the prose and the headings ladders, and no new family.
    #[test]
    fn the_unlock_field_is_mono_at_the_title_scale() {
        let field = passphrase_style();
        assert_eq!(field.family, rune::Family::Mono);
        assert_eq!((field.size, field.line_height), (26.0, 56.0), "the row is its own line height");
        assert!(field.tracking > 0.0, "the mask is tracked out, not set as prose");
    }

    /// The window opens at its chosen default, resizes no smaller than its chosen minimum,
    /// and the measure fits the minimum edge to edge with its gutters inside it.
    #[test]
    fn the_window_and_the_measure_are_chosen_to_fit() {
        assert!(WINDOW.0 > MIN_WINDOW.0 && WINDOW.1 > MIN_WINDOW.1, "the default exceeds the minimum");
        assert_eq!(MIN_WINDOW.0, 420.0, "the minimum holds the status line's two ends apart");
        assert!(MIN_WINDOW.0 - 2.0 * NOTE_MARGIN > 200.0, "the measure's text keeps room at the minimum");
        assert!(WINDOW.0 > MEASURE, "the default window centres the measure with gutters");
    }
}
