//! The pipeline: a folder's files become a site's files and a report of what happened to each.

mod assemble;
mod build;
mod cache;
mod classify;
mod css;
mod emit;
mod error;
mod front;
mod headers;
mod host;
mod markdown;
mod scan;
mod search;
mod settings;
mod table;

pub use assemble::{Cards, Key};
pub use build::{Build, Built};
pub use cache::Cache;
pub use classify::{Class, Named};
pub use emit::{
    Body, Command, Contents, Feed, Home, Missing, Pages, Pictures, Redirects, Reserved, Robots, Scope, Search, Sitemap,
    Speculation, Standard, Styles, Tags,
};
pub use error::Error;
pub use front::{Cut, Fence, Front};
pub use headers::Headers;
pub use host::{Host, Limits, Shrink};
pub use markdown::{Code, Markdown};
pub use scan::{Blob, Scan, Tree};
pub use search::{Budget, Found, Hit, Level, Library, Passage, Query, Step, Stint};
