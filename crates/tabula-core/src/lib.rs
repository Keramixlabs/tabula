//! tabula-core: tabula's note model and store, pure Rust with no UI dependency.
//! The Rune binary builds on this; everything here is testable as a plain library.

pub mod store;

pub use store::{NoteId, Store};
