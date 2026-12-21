//! EPUB library: everything that reads or writes EPUB files on disk.
//!
//! No GPUI here, and no network: it is plain, blocking Rust.
//!
//! * [`epub`] — read the metadata stored inside one EPUB, rewrite it, and find
//!   the `.epub` files under a folder.
//! * [`format`] — turn numbers and timestamps into short display strings.

pub mod epub;
pub mod format;
pub mod scan;

pub use epub::{BookDetails, EpubMetadata, is_cleaned, read_epub, write_metadata};
pub use scan::collect_epubs;
