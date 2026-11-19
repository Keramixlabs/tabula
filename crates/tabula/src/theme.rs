//! tabula's themes: pure data (spec, "Themes": rune-kit palettes as data; the framework
//! bakes in no brand). A theme is a name and the three colours — background, foreground,
//! accent — [`Kit::from_palette`] derives every semantic token from: surfaces, text,
//! borders, hover and press states, focus, elevation, and the markdown look including code
//! syntax colours (ticket 08). The view never names a colour; it reads the active theme and
//! asks for its kit. The gallery (ticket 11) is six dark themes as data — gruvbox,
//! catppuccin-mocha, nord, tokyo-night, dracula, rose-pine — each one a [`ThemeId`] whose
//! [`ThemeId::theme`] spells its own three colours; the picker chooses between them, the app
//! config remembers the choice, and swapping any of it is data for data here, never a view
//! change.

use rune::color::hex;
use rune_kit::{Kit, PaletteFocus, PaletteSeed};

/// One theme as data: the seed [`Theme::kit`] derives everything from, and where the
/// framework's focus rings take their colour.
#[derive(Clone, Copy, Debug)]
pub struct Theme {
    /// The three colours every surface derives from (spec, "Themes").
    pub seed: PaletteSeed,
    /// Where the framework's focus rings take their colour from: each palette's own accent.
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

/// One of the six dark themes the gallery ships (ticket 11): the app's whole palette hangs
/// off this choice — [`ThemeId::theme`] holds the data, the picker picks it, the app config
/// remembers it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ThemeId {
    /// gruvbox dark (ticket 08): the warm dark palette.
    Gruvbox,
    /// catppuccin mocha: the soft dark pastel palette.
    CatppuccinMocha,
    /// nord: the cold arctic palette.
    Nord,
    /// tokyo-night: the blue-lit city-night palette.
    TokyoNight,
    /// dracula: the purple dark palette.
    Dracula,
    /// rose-pine: the rosy pine-forest dark palette.
    RosePine,
}

impl Default for ThemeId {
    /// The theme a launch with no remembered choice opens with: gruvbox, the one that
    /// shipped first (ticket 08).
    fn default() -> Self {
        ThemeId::Gruvbox
    }
}

/// The gallery the picker lists (spec, "Themes": six dark themes ship in the binary) — in
/// the picker's display order.
pub const ALL: &[ThemeId] = &[
    ThemeId::Gruvbox,
    ThemeId::CatppuccinMocha,
    ThemeId::Nord,
    ThemeId::TokyoNight,
    ThemeId::Dracula,
    ThemeId::RosePine,
];

impl ThemeId {
    /// The theme's id, spelled the way the app config and the picker's accessibility labels
    /// write it.
    pub fn name(&self) -> &'static str {
        match self {
            ThemeId::Gruvbox => "gruvbox",
            ThemeId::CatppuccinMocha => "catppuccin-mocha",
            ThemeId::Nord => "nord",
            ThemeId::TokyoNight => "tokyo-night",
            ThemeId::Dracula => "dracula",
            ThemeId::RosePine => "rose-pine",
        }
    }

    /// The id the config spellings name, or none: an unknown name leaves the choice where it
    /// was, never a guess.
    pub fn from_name(name: &str) -> Option<ThemeId> {
        ALL.iter().copied().find(|id| id.name() == name)
    }

    /// Where the theme sits in the gallery — the picker's selected row the moment it opens.
    pub fn position(&self) -> usize {
        ALL.iter().position(|id| id == self).expect("every theme is in the gallery")
    }

    /// The theme's own three colours, as its palette's documentation spells them. Every
    /// surface — editor text and background, markdown elements including code syntax colours,
    /// the Palette, the All Notes list, the Outline pane, the status line and the overlays —
    /// derives from them.
    pub fn theme(&self) -> Theme {
        let seed = |bg: &str, fg: &str, accent: &str| PaletteSeed {
            bg: c(bg),
            fg: c(fg),
            accent: c(accent),
        };
        Theme {
            seed: match self {
                // gruvbox dark: background `#282828`, foreground `#ebdbb2`, accent the bright
                // yellow `#fabd2f` (ticket 08).
                ThemeId::Gruvbox => seed("#282828", "#ebdbb2", "#fabd2f"),
                // catppuccin mocha: `#1e1e2e` over `#cdd6f4`, accent the mauve `#cba6f7`.
                ThemeId::CatppuccinMocha => seed("#1e1e2e", "#cdd6f4", "#cba6f7"),
                // nord: polar night `#2e3440` over snow storm `#eceff4`, accent frost
                // `#88c0d0`.
                ThemeId::Nord => seed("#2e3440", "#eceff4", "#88c0d0"),
                // tokyo night: `#1a1b26` over `#c0caf5`, accent the blue `#7aa2f7`.
                ThemeId::TokyoNight => seed("#1a1b26", "#c0caf5", "#7aa2f7"),
                // dracula: `#282a36` over `#f8f8f2`, accent the purple `#bd93f9`.
                ThemeId::Dracula => seed("#282a36", "#f8f8f2", "#bd93f9"),
                // rose-pine: the base `#191724` over the text `#e0def4`, accent the rose
                // `#ebbcba`.
                ThemeId::RosePine => seed("#191724", "#e0def4", "#ebbcba"),
            },
            focus: PaletteFocus::Accent,
        }
    }

    /// The kit every surface is styled from — derived, never stored.
    pub fn kit(&self) -> Kit {
        self.theme().kit()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The gruvbox seed's background is what the kit paints — the theme's own colours, not
    /// the framework's defaults.
    #[test]
    fn the_gruvbox_kit_carries_the_gruvbox_colours() {
        let kit = ThemeId::Gruvbox.kit();
        assert_eq!(kit.c.bg_base, c("#282828"), "the app's background is gruvbox's #282828");
        assert_eq!(kit.c.text_base, c("#ebdbb2"), "the app's text is gruvbox's #ebdbb2");
        assert_eq!(kit.c.text_accent, c("#fabd2f"), "the accent gruvbox names is the kit's");
        assert!(kit.dark, "gruvbox dark is a dark theme");
    }

    /// The gallery is six dark themes, each its own palette: every kit is dark, no two
    /// backgrounds or accents agree, and none of them is the framework's neutral default
    /// (ticket 11's first box, the data half).
    #[test]
    fn the_gallery_is_six_distinct_dark_palettes() {
        assert_eq!(ALL.len(), 6, "the gallery ships exactly the six themes the spec names");
        let neutral = Kit::neutral(true);
        for id in ALL {
            let kit = id.kit();
            assert!(kit.dark, "{} is a dark theme", id.name());
            assert_ne!(kit.c.bg_base, neutral.c.bg_base, "{} is not the framework default", id.name());
            for other in ALL {
                if other == id {
                    continue;
                }
                assert_ne!(kit.c.bg_base, other.kit().c.bg_base, "{} and {} disagree", id.name(), other.name());
                assert_ne!(kit.c.text_accent, other.kit().c.text_accent, "{} and {} disagree", id.name(), other.name());
            }
        }
    }

    /// Every id round-trips through the name the config writes, and an unknown name names
    /// nothing — the config never guesses a theme.
    #[test]
    fn ids_round_trip_through_their_names() {
        for id in ALL {
            assert_eq!(ThemeId::from_name(id.name()), Some(*id), "{} round-trips", id.name());
        }
        assert_eq!(ThemeId::from_name("solarized-light"), None, "an unknown theme names nothing");
        assert_eq!(ThemeId::from_name(""), None, "an empty name names nothing");
    }

    /// The default theme is gruvbox — the one that shipped first — and every theme knows its
    /// place in the gallery.
    #[test]
    fn the_default_theme_is_gruvbox_and_every_theme_knows_its_place() {
        assert_eq!(ThemeId::default(), ThemeId::Gruvbox, "a launch with no choice opens gruvbox");
        for (i, id) in ALL.iter().enumerate() {
            assert_eq!(id.position(), i, "{} sits at its gallery place", id.name());
        }
    }

    /// A theme is data: asking twice asks the same thing, and no view code sits between the
    /// data and the kit it derives.
    #[test]
    fn asking_for_a_theme_twice_gives_the_same_data() {
        for id in ALL {
            assert_eq!(id.kit().c.bg_base, id.kit().c.bg_base, "{}'s kit is derived the same way twice", id.name());
        }
    }
}
