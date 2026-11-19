//! tabula's app config: the small file under the XDG config home that remembers choices the
//! app makes about itself (spec, "Themes": "The chosen theme persists in a small app config
//! under the XDG config home — app configuration, not note data, so ADR-0001's 'no dangling
//! files' (which is about notes) holds"). Today it holds one entry, the theme; the file is a
//! plain `theme = <id>` line — no format library, no schema, nothing a later entry cannot
//! append beside. A config that will not parse leaves the choice where it was (gruvbox, the
//! shipped default), never a guess; a write that fails says so and changes nothing on
//! screen — the theme applies the moment it is picked, remembered-at-launch is the only
//! thing a failed write costs.

use std::path::Path;

use crate::theme::ThemeId;

/// Reads the config at `path` for the theme it names: `Some` when it names one, `None` when
/// the file is absent, unreadable or names nothing the gallery holds — the caller keeps its
/// current choice, which at launch is the shipped default.
pub fn load(path: &Path) -> Option<ThemeId> {
    let file = std::fs::read_to_string(path).ok()?;
    file.lines().find_map(|line| {
        let line = line.trim();
        let value = line.strip_prefix("theme")?.trim_start().strip_prefix('=')?.trim();
        ThemeId::from_name(value)
    })
}

/// Writes the theme choice to the config at `path`, its directory made on the way. The one
/// entry is the whole file: a lost or hand-corrupted line starts the next launch at the
/// default theme, which is exactly what a fresh install does.
pub fn save(path: &Path, id: ThemeId) -> std::io::Result<()> {
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir)?;
    }
    std::fs::write(path, format!("theme = {}\n", id.name()))
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::TempDir;

    /// The choice round-trips through the file: save names the theme, load names it back —
    /// every theme in the gallery.
    #[test]
    fn the_theme_choice_round_trips_through_the_config() {
        let dir = TempDir::new().unwrap();
        let path = dir.path().join("config");
        for id in crate::theme::ALL {
            save(&path, *id).expect("the config writes");
            assert_eq!(load(&path), Some(*id), "{} round-trips through the file", id.name());
        }
    }

    /// What the file actually holds is the plain `theme = <id>` line — readable by hand,
    /// writable by hand.
    #[test]
    fn the_file_holds_the_plain_theme_line() {
        let dir = TempDir::new().unwrap();
        let path = dir.path().join("nested").join("config"); // a missing directory is made
        save(&path, ThemeId::Nord).expect("the config writes");
        assert_eq!(std::fs::read_to_string(&path).unwrap(), "theme = nord\n");
    }

    /// A config that names nothing the gallery holds — absent, empty, misspelled, or
    /// unreadable — leaves the choice where it was, never a guess.
    #[test]
    fn a_config_that_names_nothing_changes_nothing() {
        let dir = TempDir::new().unwrap();
        let absent = dir.path().join("absent");
        assert_eq!(load(&absent), None, "an absent config names nothing");

        let junk = dir.path().join("junk");
        std::fs::write(&junk, "theme = solarized-light\n").unwrap();
        assert_eq!(load(&junk), None, "an unknown name names nothing");

        let empty = dir.path().join("empty");
        std::fs::write(&empty, "").unwrap();
        assert_eq!(load(&empty), None, "an empty config names nothing");

        let leading = dir.path().join("leading");
        std::fs::write(&leading, "# a hand-edited note\ntheme = dracula\n").unwrap();
        assert_eq!(load(&leading), Some(ThemeId::Dracula), "the entry is found among other lines");
    }
}
