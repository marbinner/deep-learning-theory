//! Search over the wiki.
//!
//! A reader who is looking for a page types a few words of what they remember, not always
//! in the right order and not always spelled as the page spells them. So a word that was
//! typed matches a word of a page if it is that word, another form of it (`kernels` for
//! `kernel`), its start, or either of those but for a typing error; a page is the better a
//! match the more of the words it has and the more they name it: in its title or an alias
//! first, then in its headings and its summary, then in its running text. A few letters
//! find the page whose words start with them (`ntk`).
//!
//! The same code runs in two places and gives the same answers in both: in the command-line
//! tool, over the notes of a checkout, and in the reader's browser, compiled to WebAssembly,
//! over the index that the site was built with. The crate has no dependencies.

pub mod index;
pub mod query;
pub mod text;
pub mod web;

pub use index::{Doc, Entry, Group, Index};
pub use query::{Found, Hit, Options, marks};
pub use web::respond;
