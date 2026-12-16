//! The wiki as data. This crate loads the vault, checks it, and renders each note to an HTML
//! fragment. It writes no files and knows nothing about page layout; `dlt-site` does that.

pub mod analyze;
pub mod bib;
pub mod catalogue;
pub mod cite;
pub mod config;
pub mod math;
pub mod model;
pub mod notation;
pub mod parallel;
pub mod quote;
pub mod render;
pub mod schema;
pub mod setting;
pub mod tex;
pub mod vault;
