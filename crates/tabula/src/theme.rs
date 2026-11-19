//! tabula's themes: pure data (spec, "Themes": rune-kit palettes as data; the framework
//! bakes in no brand). A theme is a name and the three colours — background, foreground,
//! accent — [`Kit::from_palette`] derives every semantic token from: surfaces, text,
//! borders, hover and press states, focus, elevation, and the markdown look including code
//! syntax colours (ticket 08). The view never names a colour; it reads the active theme and
//! asks for its kit. Swapping what ships — or later, what the picker chooses (ticket 11) —
//! is data for data here, never a view change.

use rune::color::hex;
use rune_kit::{Kit, PaletteFocus, PaletteSeed};

/// One theme as data: the seed [`Theme::kit`] derives everything from, and where the
/// framework's focus rings take their colour.
#[derive(Clone, Copy, Debug)]
pub struct Theme {
    /// The three colours every surface derives from (spec, "Themes").
    pub seed: PaletteSeed,
    /// Where the framework's focus rings take their colour from; gruvbox's own accent.
    pub focus: PaletteFocus,
}

impl Theme {
    /// The kit every surface is styled from, derived from the theme's seed each time the view
    /// runs — never stored, so the theme stays data and the kit stays derived.
    pub fn kit(&self) -> Kit {
        Kit::from_palette_focus(self.seed, self.focus)
    }
}

/// A theme's colour, authored as the `#rrggbb` hex the palette's own documentation writes —
/// parsed once per [`Theme`] construction, never spelled as floats.
fn c(code: &str) -> rune::Color {
    hex(code).unwrap_or_else(|| panic!("a theme's colour {code} is a #rrggbb hex"))
}

/// gruvbox dark (ticket 08): the warm dark palette — background `#282828`, foreground
/// `#ebdbb2`, accent the bright yellow `#fabd2f` — driving every surface: editor text and
/// background, markdown elements including code syntax colours, the Palette, the All Notes
/// list, the status line, and the overlays.
pub fn gruvbox_dark() -> Theme {
    Theme {
        seed: PaletteSeed { bg: c("#282828"), fg: c("#ebdbb2"), accent: c("#fabd2f") },
        focus: PaletteFocus::Accent,
    }
}

/// The theme the app opens with: the one shipped theme today; the gallery (ticket 11) swaps
/// this choice — data for data, the view unchanged.
pub fn active() -> Theme {
    gruvbox_dark()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The gruvbox seed's background is what the kit paints — the theme's own colours, not
    /// the framework's defaults.
    #[test]
    fn the_gruvbox_kit_carries_the_gruvbox_colours() {
        let kit = gruvbox_dark().kit();
        assert_eq!(kit.c.bg_base, c("#282828"), "the app's background is gruvbox's #282828");
        assert_eq!(kit.c.text_base, c("#ebdbb2"), "the app's text is gruvbox's #ebdbb2");
        assert_eq!(kit.c.text_accent, c("#fabd2f"), "the accent gruvbox names is the kit's");
        assert!(kit.dark, "gruvbox dark is a dark theme");
    }

    /// The active theme is not the framework's neutral default: every shipped palette the
    /// app carries is a real brand, and the headless color assertions prove it applies.
    #[test]
    fn the_active_theme_is_not_the_framework_default() {
        let kit = active().kit();
        let neutral = Kit::neutral(true);
        assert_ne!(kit.c.bg_base, neutral.c.bg_base);
        assert_ne!(kit.c.text_base, neutral.c.text_base);
        assert_ne!(kit.c.hover, neutral.c.hover);
    }

    /// A theme is data: asking twice asks the same thing, and no view code sits between the
    /// data and the kit it derives.
    #[test]
    fn asking_for_the_active_theme_twice_gives_the_same_data() {
        assert_eq!(active().kit().c.bg_base, active().kit().c.bg_base);
        assert_eq!(active().kit().c.bg_base, gruvbox_dark().kit().c.bg_base, "gruvbox-dark is the active theme");
    }
}
