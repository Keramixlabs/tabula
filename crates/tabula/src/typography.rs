//! tabula's type system: the families, faces and sizes every surface reads, chosen rather
//! than defaulted (ticket 09, spec user story 33: "deliberate typography — a quality sans for
//! prose, a quality mono for code, generous spacing"). Like [`crate::theme`], this is data
//! the view reads, never code it re-derives: the prose sans is **Inter** and the code mono is
//! **IBM Plex Mono**, and the four faces ship inside the binary (`AppSpec::fonts`), so the
//! app renders identically on any machine — no host fontconfig, no fallback face — and the
//! goldens are deterministic. The faces are the same files Rune itself ships at the pinned
//! revision (its `crates/rune/assets`, OFL licenses beside them), so the prose look of the
//! framework's own text carries over byte for byte.
//!
//! The sizes: prose is 15 pt on a 24-pt line everywhere — the raw-source editor and the
//! rendered blocks share one rhythm, so the block holding the cursor never reads larger or
//! smaller than the blocks around it. Headings step a deliberate ladder (24, 19, 16.5, then
//! 14.5 for level 4 and deeper, which renders muted), code is 13.5 pt on 21 in the mono —
//! inline code at 0.9 × the body lands on the same 13.5 — and the status line keeps its one
//! quiet 12-pt size. The note column holds a 640-pt measure centred in the window, its
//! sides padded generously; a window narrower than the measure shrinks it edge to edge.

use rune::TextStyle;
#[cfg(test)]
use rune::text::TextSystem;
use rune_kit::{Kit, MarkdownStyle};

/// The prose family: Inter, the quality sans the app ships.
pub const SANS: &str = "Inter";

/// The code family: IBM Plex Mono, the quality mono the app ships. Every monospaced
/// surface reads it through the mono slot — rendered code blocks and inline code, and the
/// raw source of a fenced construct under the cursor.
pub const MONO: &str = "IBM Plex Mono";

/// The faces behind [`FAMILIES`], embedded from `assets/fonts/` — Inter Regular, Medium and
/// SemiBold for the prose weights (400, 500, 600), IBM Plex Mono Regular for code. Registering
/// the app's own fonts replaces Rune's bundled Inter with these, the same files byte for byte.
pub const FONT_FILES: &[&[u8]] = &[
    include_bytes!("../assets/fonts/Inter-Regular.ttf"),
    include_bytes!("../assets/fonts/Inter-Medium.ttf"),
    include_bytes!("../assets/fonts/Inter-SemiBold.ttf"),
    include_bytes!("../assets/fonts/IBMPlexMono-Regular.ttf"),
];

/// The sans and mono slots every style names (never a family spelled inline): the view's
/// `Family::Sans` text renders Inter, its `Family::Mono` text IBM Plex Mono.
pub const FAMILIES: (&str, &str) = (SANS, MONO);

/// The window a launch opens: wide enough for the 640-pt measure with generous gutters,
/// short enough for a quick-capture surface a tiling WM will resize anyway.
pub const WINDOW: (f32, f32) = (720.0, 540.0);

/// The smallest window the user can resize to: the measure shrinks edge to edge, and the
/// status line's two ends stay apart.
pub const MIN_WINDOW: (f32, f32) = (420.0, 360.0);

/// The note column's measure: the widest line a note's prose runs, centred in whatever room
/// the window gives. Wide windows centre it; narrow ones shrink it edge to edge.
pub const MEASURE: f32 = 640.0;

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
/// Notes filter. 15 on 24.
pub fn note_style() -> TextStyle {
    TextStyle::new(15.0, 400.0).lh(24.0)
}

/// The status line's one quiet size (GLOSSARY: the single strip of chrome).
pub fn status_style() -> TextStyle {
    TextStyle::new(12.0, 400.0)
}

/// The focused block's raw-source style (ADR-0002): prose constructs edit in the sans, a
/// fenced code construct's source — open or closed — edits in the mono, as it renders.
pub fn source_style(fenced: bool) -> TextStyle {
    if fenced { note_style().mono() } else { note_style() }
}

/// The note's markdown look, built from the active theme's kit (ticket 08 keeps every colour
/// there) with the type stepped deliberately on top of it: the body matches the editor's
/// 15-on-24 so a note reads one size however a block is held; the headings ladder 24, 19,
/// 16.5, then 14.5 for level 4 and deeper (the muted rung); code blocks sit at 13.5 on 21 in
/// the mono, which inline code's 0.9 × body scale lands on too.
pub fn markdown_style(kit: &Kit) -> MarkdownStyle {
    let body = note_style();
    let heading = |size: f32, lh: f32, weight: f32| TextStyle { size, weight, line_height: lh, ..body };
    let code = TextStyle { size: 13.5, line_height: 21.0, ..kit.ty.mono };
    MarkdownStyle::from_kit(kit)
        .body_font(body)
        .heading_font(1, heading(24.0, 32.0, 600.0))
        .heading_font(2, heading(19.0, 28.0, 600.0))
        .heading_font(3, heading(16.5, 24.0, 600.0))
        .heading_font(4, heading(14.5, 22.0, 500.0))
        .code_block_font(code)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Prose is the quality sans and code the quality mono, and the four faces those slots
    /// name ship inside the binary — no host font is ever asked for.
    #[test]
    fn prose_is_the_sans_code_the_mono_and_the_faces_ship() {
        assert_eq!(FAMILIES, ("Inter", "IBM Plex Mono"));
        assert_eq!(FONT_FILES.len(), 4, "three prose weights and the mono face");
    }

    /// The app's own text system names the shipped slots, so `Family::Sans` and
    /// `Family::Mono` styles resolve to the embedded faces, never a fallback.
    #[test]
    fn the_text_system_names_the_shipped_families() {
        let text = text_system();
        assert_eq!(text.families(), ("Inter", "IBM Plex Mono"));
    }

    /// Prose is 15 on 24 and the status line quieter at 12; the raw source shares the prose
    /// rhythm, a fenced construct's source the mono family at the same size.
    #[test]
    fn the_sizes_are_chosen_and_the_source_matches_the_prose() {
        let prose = note_style();
        assert_eq!((prose.size, prose.line_height), (15.0, 24.0));
        assert_eq!(prose.family, rune::Family::Sans);
        assert_eq!(status_style().size, 12.0);
        assert_eq!(source_style(false), prose, "a prose block's source edits in the sans");
        let fenced = source_style(true);
        assert_eq!(fenced.family, rune::Family::Mono, "a fence's source edits in the mono");
        assert_eq!((fenced.size, fenced.line_height), (15.0, 24.0), "at the prose size, only the family changes");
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
