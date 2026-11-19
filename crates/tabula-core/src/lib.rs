//! tabula-core: tabula's note model and store, pure Rust with no UI dependency.
//! The Rune binary builds on this; everything here is testable as a plain library.

pub mod note;
pub mod store;

pub use note::{derive_title, frontmatter_tags, split_source};
pub use store::{NoteId, SearchHit, Store};
