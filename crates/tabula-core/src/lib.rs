//! tabula-core: tabula's note model and store, pure Rust with no UI dependency.
//! The Rune binary builds on this; everything here is testable as a plain library.

pub mod blocks;
pub mod export;
pub mod file_mode;
pub mod note;
pub mod pdf;
mod seal;
pub mod store;

pub use blocks::{Block, Heading, ends_in_open_fence, heading, headings, merge_blocks, split_blocks};
pub use note::{derive_title, frontmatter_tags, relative_date, short_date, snippet, split_source};
pub use store::{Error as StoreError, ListedNote, NoteId, SearchHit, Store};
