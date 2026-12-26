//! The classes of microformats, by which other sites read who wrote a page, when, and what it says.

use unspliced::Class;

/// A page someone wrote.
pub const ENTRY: Class = Class::new("h-entry");
/// Whom a site is of.
pub const CARD: Class = Class::new("h-card");
/// Its title.
pub const NAME: Class = Class::new("p-name");
/// The day it came out.
pub const PUBLISHED: Class = Class::new("dt-published");
/// The day it last changed.
pub const UPDATED: Class = Class::new("dt-updated");
/// Its text.
pub const CONTENT: Class = Class::new("e-content");
/// A tag.
pub const CATEGORY: Class = Class::new("p-category");
/// Where it lives.
pub const URL: Class = Class::new("u-url");
/// Where its writer's card is.
pub const AUTHOR: Class = Class::new("u-author");
