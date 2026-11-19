//! Markdown export's pure half (ticket 12; ADR-0003's markdown side): the export is the
//! Note's stored source itself, reassembled verbatim — frontmatter block and body, byte for
//! byte — written wherever the save dialog names. Nothing is reformatted and nothing is
//! dropped on the way out: what tabula stored is what any other markdown tool reads
//! (spec, "Export"; user story 25).

use std::io;
use std::path::Path;

use crate::file_mode;
use crate::note::derive_title;

/// A Note's export's default file name: its derived title, slugified, with `.md` on the end
/// (spec: "defaulting the filename to the note's title"). A Note with no title of its own
/// exports as `untitled.md`, the same name the status line calls it.
pub fn file_name(source: &str) -> String {
    let slug = slugify(&derive_title(source));
    let base = if slug.is_empty() { "untitled" } else { slug.as_str() };
    format!("{base}.md")
}

/// A title as a file-name slug: lowercased, every run of characters a file name never
/// wanted collapsed to one `-`, the ends trimmed. Letters and digits of any script stay as
/// they are — a Note's title is the user's language, and slugifying keeps it readable, never
/// strips it to ASCII.
fn slugify(title: &str) -> String {
    let mut slug = String::with_capacity(title.len());
    let mut pending_dash = false;
    for ch in title.chars() {
        if ch.is_alphanumeric() {
            if pending_dash && !slug.is_empty() {
                slug.push('-');
            }
            pending_dash = false;
            for lower in ch.to_lowercase() {
                slug.push(lower);
            }
        } else {
            pending_dash = true;
        }
    }
    slug
}

/// Writes the export to `path`, atomically, byte for byte: the bytes land in a sibling
/// temporary first, then one rename replaces whatever `path` held — a reader never sees half
/// a Note, and a failed write leaves the old file whole (the same atomic write File mode
/// saves through, `file_mode::save_source`).
pub fn save(path: &Path, source: &str) -> io::Result<()> {
    file_mode::save_source(path, source)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The default file name derives from the title, slugified: markdown markers, spacing and
    /// punctuation collapse, case lowers, and the `.md` lands on the end (ticket 12's second
    /// box).
    #[test]
    fn the_default_file_name_slugifies_the_title() {
        assert_eq!(file_name("# wax tablets"), "wax-tablets.md");
        assert_eq!(file_name("# Wax, Tablets! (second draft)"), "wax-tablets-second-draft.md");
        assert_eq!(file_name("ships after dark — their own weather."), "ships-after-dark-their-own-weather.md");
    }

    /// The frontmatter's `title` is the title the export names by, as every surface reads it.
    #[test]
    fn the_frontmatter_title_names_the_export() {
        assert_eq!(
            file_name("---\ntitle: harbor lights\ntags: [capture]\n---\n\nbody\n"),
            "harbor-lights.md"
        );
    }

    /// A Note with no title of its own exports as `untitled.md` — the same name the status
    /// line calls it — and a title of nothing but punctuation slugs to the same, never an
    /// empty or bare-dot file name.
    #[test]
    fn an_untitled_note_exports_as_untitled_md() {
        assert_eq!(file_name(""), "untitled.md");
        assert_eq!(file_name("---???\n"), "untitled.md");
    }

    /// A title's letters keep their script: slugifying keeps the Note's own language
    /// readable in the file's name, never strips it to ASCII.
    #[test]
    fn a_titles_letters_keep_their_script() {
        assert_eq!(file_name("# Warum? 諦る"), "warum-諦る.md");
        assert_eq!(file_name("# François du Bois"), "françois-du-bois.md");
    }

    /// The export writes the stored source byte for byte — frontmatter, body, trailing
    /// newline and all — and a failed write leaves whatever the path held whole (ticket 12's
    /// first and fourth boxes, the pure half).
    #[test]
    fn the_export_writes_the_source_byte_for_byte() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("out.md");
        let source = "---\ntitle: wax tablets\nauthor: raz\n---\n\n# wax tablets\n\nwipe, write, wipe.\n";

        save(&path, source).expect("the export writes");
        assert_eq!(std::fs::read(&path).unwrap(), source.as_bytes(), "every byte of the source is the export's");
        assert!(!dir.path().join(".out.md.tabula-save").exists(), "the temporary is gone once renamed");

        // A write that fails leaves the old file whole: the path stays a directory.
        let not_a_file = dir.path();
        assert!(save(not_a_file, source).is_err());
    }
}
