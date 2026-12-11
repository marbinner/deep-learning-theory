//! The graph of notes: where its nodes go, which communities they form, and how it is drawn
//! and explored.
//!
//! When the site is built, [`layout`] lays the graph of all pages out by levels of the
//! communities that [`community`] finds, and [`data`] writes it as the two files that the
//! graph's page loads; [`draw`] makes the drawings without script: the neighbourhood of each
//! page and the small picture of the whole graph. In the reader's browser, compiled to
//! WebAssembly, [`explore`] is the graph as the reader explores it, and [`live`] keeps it from
//! one call of the page to the next. The crate has no dependencies.

pub mod community;
pub mod data;
pub mod draw;
pub mod explore;
pub mod force;
pub mod layout;
pub mod live;
pub mod synthetic;

pub use live::respond;
