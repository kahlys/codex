//! The GUI package: the browser state, its handlers, and every GPUI element.
//!
//! [`app`] holds [`app::EpubBrowser`] and changes it; [`ui`] draws it. This
//! crate is a library so the GUI executable in `apps/gui` only has to open a
//! window and show it.

pub mod app;
pub mod ui;
