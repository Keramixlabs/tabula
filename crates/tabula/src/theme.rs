//! tabula's themes: pure data, authored (ADR-0008). A theme is the canvas's token table for
//! one palette — twelve identity roles spelled as the hexes the design writes — and the kit is
//! built from them each time the view runs: identity from the table, interaction (hover,
//! pressed, focus, blends) derived from it. Nothing is derived from a three-colour seed, so
//! Leaf's neutral surfaces and its green accent survive the trip into the app.
//!
//! The gallery (ticket 11) is six dark themes as data — gruvbox, catppuccin-mocha, nord,
//! tokyo-night, dracula, rose-pine — each one a [`ThemeId`] whose [`ThemeId::theme`] holds its
//! roles; the picker chooses between them, the app config remembers the choice, and swapping
//! any of it is data for data here, never a view change.
//!
//! The six syntax roles the canvas records (`--color-syn-*`) are not authored here yet: the kit
//! generates code colours with `SyntaxTheme::from_kit` and exposes no way to set them, so they
//! wait for the kit change ticket 12 tracks.

use rune::color::hex;
use rune_kit::{Kit, PaletteFocus, PaletteSeed, Radius};

/// A theme's colour, authored as the `#rrggbb` hex the palette's own documentation writes —
/// parsed once per kit, never spelled as floats.
fn c(code: &str) -> rune::Color {
    hex(code).unwrap_or_else(|| panic!("a theme's colour {code} is a #rrggbb hex"))
}

/// One theme's authored roles: the canvas's token table for that palette (ADR-0008). Twelve
/// identity roles is all a theme is; every state the app shows is derived from these.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Roles {
    /// The note page's ground — the wax surface.
    pub bg: &'static str,
    /// The status line and overlay ground: one step below the page.
    pub surface: &'static str,
    /// Selected rows, code fences, raised surfaces.
    pub elevated: &'static str,
    /// Hairline rules, table borders, quote rails.
    pub line: &'static str,
    /// The quietest divider.
    pub line_soft: &'static str,
    /// Prose ink.
    pub text: &'static str,
    /// Secondary text, list markers, status labels.
    pub muted: &'static str,
    /// The quietest text: ranks, counts, hints.
    pub faint: &'static str,
    /// The one accent: marks, carets, keys. Never a filled surface.
    pub accent: &'static str,
    /// Ink that sits on the accent.
    pub on_accent: &'static str,
    /// The save dot when the store has the note.
    pub known: &'static str,
    /// Keystrokes still in flight, and nothing else.
    pub pending: &'static str,
}

impl Roles {
    /// The kit every surface is styled from: the authored roles for identity, the kit's own
    /// derivation for the states that hang off them.
    pub fn kit(&self, focus: PaletteFocus) -> Kit {
        let bg = c(self.bg);
        let text = c(self.text);
        let accent = c(self.accent);
        let surface = c(self.surface);
        let elevated = c(self.elevated);
        let line = c(self.line);
        let soft = c(self.line_soft);
        let muted = c(self.muted);
        let faint = c(self.faint);
        let on_accent = c(self.on_accent);
        let known = c(self.known);
        let pending = c(self.pending);

        // Identity from the table, states from the kit.
        let mut kit = Kit::from_palette_focus(PaletteSeed { bg, fg: text, accent }, focus);

        kit.c.page = bg;
        kit.c.bg_base = bg;
        kit.c.bg_deep = surface;
        kit.c.layer_01 = elevated;
        kit.c.layer_02 = elevated;
        kit.c.layer_03 = elevated;
        kit.c.layer_04 = elevated;
        kit.c.surface_base = bg;
        kit.c.surface_weak = surface;
        kit.c.surface_raised = elevated;
        kit.c.surface_raised_base = elevated;
        kit.c.surface_raised_hover = elevated;
        kit.c.surface_float = surface;
        kit.c.surface_disabled = surface;

        kit.c.text_base = text;
        kit.c.text_strong = text;
        kit.c.text_muted = muted;
        kit.c.text_weak = muted;
        kit.c.text_faint = faint;
        kit.c.text_accent = accent;
        kit.c.text_inverse = on_accent;
        kit.c.text_contrast = on_accent;

        kit.c.icon_base = text;
        kit.c.icon_muted = muted;
        kit.c.icon_faint = faint;
        kit.c.icon_accent = accent;
        kit.c.icon_inverse = on_accent;

        kit.c.border_base = line;
        kit.c.border_strong = line;
        kit.c.border_weak = soft;
        kit.c.border_muted = soft;
        kit.c.border_hover = line;
        kit.c.border_active = accent;
        kit.c.border_focus = accent;

        kit.c.bg_accent = accent;
        kit.c.submit_fg = on_accent;
        kit.c.std_text = text;
        kit.c.std_border = line;
        kit.c.std_icon = muted;
        kit.c.std_icon_invert = on_accent;

        // Square is the signature (ADR-0009): the kit's own components take their radius
        // from these tokens, so setting them here squares everything the kit draws that
        // already reads them.
        kit.radius = Radius { xs: 0.0, sm: 0.0, md: 0.0, lg: 0.0, xl: 0.0 };

        kit.c.success.fg = known;
        kit.c.success.icon = known;
        kit.c.warning.fg = pending;
        kit.c.warning.icon = pending;
        kit
    }
}

/// One theme as data: its authored roles, and where the framework's focus rings take their
/// colour.
#[derive(Clone, Copy, Debug)]
pub struct Theme {
    /// The canvas's token table for this palette (ADR-0008).
    pub roles: Roles,
    /// Where the framework's focus rings take their colour from: the palette's own accent.
    pub focus: PaletteFocus,
}

impl Theme {
    /// The kit every surface is styled from, built from the roles each time the view runs —
    /// never stored, so the theme stays data.
    pub fn kit(&self) -> Kit {
        self.roles.kit(self.focus)
    }
}

/// One of the six dark themes the gallery ships (ticket 11): the app's whole palette hangs
/// off this choice — [`ThemeId::theme`] holds the data, the picker picks it, the app config
/// remembers it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ThemeId {
    /// gruvbox dark: the palette that shipped first, and the default.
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
    /// The theme a launch with no remembered choice opens with: gruvbox.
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

    /// The theme's authored roles — the canvas's token table, verbatim (ADR-0008).
    pub fn roles(&self) -> Roles {
        match self {
            ThemeId::Gruvbox => Roles {
                bg: "#282828",
                surface: "#1d2021",
                elevated: "#3c3836",
                line: "#504945",
                line_soft: "#3c3836",
                text: "#ebdbb2",
                muted: "#a89984",
                faint: "#7c6f64",
                accent: "#b8bb26",
                on_accent: "#1d2021",
                known: "#b8bb26",
                pending: "#d79921",
            },
            ThemeId::CatppuccinMocha => Roles {
                bg: "#1e1e2e",
                surface: "#181825",
                elevated: "#313244",
                line: "#45475a",
                line_soft: "#313244",
                text: "#cdd6f4",
                muted: "#a6adc8",
                faint: "#7f849c",
                accent: "#cba6f7",
                on_accent: "#1e1e2e",
                known: "#a6e3a1",
                pending: "#f9e2af",
            },
            ThemeId::Nord => Roles {
                bg: "#2e3440",
                surface: "#292e39",
                elevated: "#3b4252",
                line: "#434c5e",
                line_soft: "#3b4252",
                text: "#eceff4",
                muted: "#d8dee9",
                faint: "#7b88a1",
                accent: "#88c0d0",
                on_accent: "#232831",
                known: "#a3be8c",
                pending: "#ebcb8b",
            },
            ThemeId::TokyoNight => Roles {
                bg: "#1a1b26",
                surface: "#16161e",
                elevated: "#24283b",
                line: "#2f3549",
                line_soft: "#24283b",
                text: "#c0caf5",
                muted: "#9aa5ce",
                faint: "#565f89",
                accent: "#7aa2f7",
                on_accent: "#16161e",
                known: "#9ece6a",
                pending: "#e0af68",
            },
            ThemeId::Dracula => Roles {
                bg: "#282a36",
                surface: "#21222c",
                elevated: "#343746",
                line: "#44475a",
                line_soft: "#343746",
                text: "#f8f8f2",
                muted: "#a8add0",
                faint: "#6272a4",
                accent: "#bd93f9",
                on_accent: "#21222c",
                known: "#50fa7b",
                pending: "#f1fa8c",
            },
            ThemeId::RosePine => Roles {
                bg: "#191724",
                surface: "#1f1d2e",
                elevated: "#26233a",
                line: "#403d52",
                line_soft: "#26233a",
                text: "#e0def4",
                muted: "#908caa",
                faint: "#6e6a86",
                accent: "#ebbcba",
                on_accent: "#191724",
                known: "#9ccfd8",
                pending: "#f6c177",
            },
        }
    }

    /// The theme as data: its roles and where focus rings take their colour.
    pub fn theme(&self) -> Theme {
        Theme { roles: self.roles(), focus: PaletteFocus::Accent }
    }

    /// The kit every surface is styled from — authored identity, derived states.
    pub fn kit(&self) -> Kit {
        self.theme().kit()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The gruvbox kit carries the canvas's gruvbox: the design's ground, its ink, and the one
    /// green accent — not the framework's default and not a seed's derivation.
    #[test]
    fn the_gruvbox_kit_carries_the_canvass_gruvbox() {
        let kit = ThemeId::Gruvbox.kit();
        assert_eq!(kit.c.bg_base, c("#282828"), "the page ground is gruvbox's #282828");
        assert_eq!(kit.c.bg_deep, c("#1d2021"), "the status line ground is the design's surface");
        assert_eq!(kit.c.layer_01, c("#3c3836"), "raised surfaces are the design's elevated");
        assert_eq!(kit.c.text_base, c("#ebdbb2"), "prose ink is gruvbox's #ebdbb2");
        assert_eq!(kit.c.text_accent, c("#b8bb26"), "the accent is the design's green, not the yellow");
        assert!(kit.dark, "gruvbox dark is a dark theme");
    }

    /// Identity comes from the table, not from the seed: the surfaces are neutral in the sense
    /// the design means — the page, the status ground and a raised row are three distinct
    /// values, so no two roles collapse into one.
    #[test]
    fn the_roles_are_three_dimensions_apart() {
        for id in ALL {
            let kit = id.kit();
            assert_ne!(kit.c.bg_base, kit.c.bg_deep, "{} separates the page from the status ground", id.name());
            assert_ne!(kit.c.bg_deep, kit.c.layer_01, "{} separates the status ground from a raised row", id.name());
            assert_ne!(kit.c.layer_01, kit.c.border_base, "{} separates a raised row from a rule", id.name());
            assert_ne!(kit.c.text_base, kit.c.text_muted, "{} separates prose from its quieter voice", id.name());
            assert_ne!(kit.c.text_muted, kit.c.text_faint, "{} separates a label from a hint", id.name());
        }
    }

    /// The gallery is six dark themes, each its own palette: every kit is dark, no two
    /// backgrounds or accents agree, and none of them is the framework's neutral default.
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

    /// Every role is a `#rrggbb` hex the parser accepts, for every theme — a typo in the table
    /// fails here rather than at a launch.
    #[test]
    fn every_authored_role_parses() {
        for id in ALL {
            let r = id.roles();
            for code in [
                r.bg, r.surface, r.elevated, r.line, r.line_soft, r.text, r.muted, r.faint, r.accent, r.on_accent,
                r.known, r.pending,
            ] {
                assert!(hex(code).is_some(), "{}'s {code} parses", id.name());
            }
        }
    }

    /// The pending dot is the only amber: it is not the accent, and never equal to it, in any
    /// theme — "unsaved" has to be unmistakable.
    #[test]
    fn the_pending_dot_is_never_the_accent() {
        for id in ALL {
            let kit = id.kit();
            assert_ne!(kit.c.warning.fg, kit.c.text_accent, "{} keeps amber and accent apart", id.name());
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

    /// A theme is data: asking twice asks the same thing.
    #[test]
    fn asking_for_a_theme_twice_gives_the_same_data() {
        for id in ALL {
            assert_eq!(id.kit().c.bg_base, id.kit().c.bg_base, "{}'s kit is built the same way twice", id.name());
        }
    }
}
