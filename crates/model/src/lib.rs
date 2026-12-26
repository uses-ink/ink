//! The vocabulary of ink: every type that crosses a stage or a crate.

mod account;
mod address;
mod anchor;
mod artifact;
mod card;
mod codec;
mod coded;
mod compose;
mod confine;
mod contact;
mod curly;
mod doc;
mod elsewhere;
mod emit;
mod example;
mod excerpt;
mod findable;
mod front;
mod gate;
mod handle;
mod hash;
mod key;
mod look;
mod mail;
mod me;
mod media;
mod near;
mod path;
mod plain;
mod press;
mod problem;
mod quoted;
mod recall;
mod report;
mod route;
mod secret;
mod settings;
mod site;
mod size;
mod slug;
mod special;
mod spoken;
mod tint;
mod txtar;
mod visible;
mod why;
mod year;
mod zone;

pub use account::{Account, AccountError};
pub use address::{Absolute, Address, AddressError, Local, Reference};
pub use anchor::{Anchor, Href};
pub use artifact::{Artifact, Artifacts, Keep};
pub use card::Card;
pub use codec::Codec;
pub use coded::{Blame, Coded};
pub use compose::composed;
pub use confine::Confine;
pub use contact::{Contact, ContactError};
pub use curly::Curly;
pub use doc::math;
pub use doc::{
    Align, Block, Called, Callout, Cite, Definition, Doc, Footnote, Formula, Highlight, Inline, Item, Level, Link,
    Mark, Medium, Piece, Prose, Token, Turn,
};
pub use elsewhere::{Elsewhere, ElsewhereError, Signup};
pub use emit::{Emit, Failed};
pub use example::{Example, Holds, Sample};
pub use excerpt::Excerpt;
pub use findable::{Findable, Masthead, Titled, Worded, Wording};
pub use front::{Front, FrontError};
pub use gate::{Gate, GateError};
pub use handle::{Handle, HandleError};
pub use hash::{Hash, HashError, Stamp};
pub use key::{Key, Value};
pub use look::Look;
pub use mail::{Mail, MailError};
pub use me::{Me, MeError};
pub use media::Media;
pub use near::Near;
pub use path::{Path, PathError, Place};
pub use plain::Plain;
pub use press::{Answer, Batch, Letters, Order, Tells, Want, Wants};
pub use problem::{
    Barred, Code, Credential, Dropped, Effect, Ending, Flaw, Foreign, Gone, Guess, Holder, Maker, Misfit, Over,
    Problem, Reason, Severity, Still, Unfed, Unlinked, Unopened,
};
pub use quoted::Quoted;
pub use recall::Recall;
pub use report::{
    Change, Diagnostic, Fate, FileId, FileReport, Filed, Filing, Kind, More, Name, Off, Record, Remark, Report, Sole,
};
pub use route::{Lead, Route, RouteError};
pub use secret::Secret;
pub use settings::{Lang, LangError, Origin, Origins, Settings};
pub use site::{
    File, Form, Home, Leaf, List, Listed, Lost, Picture, Preview, Section, SectionId, Series, Site, Tag, TagId,
    Variant, Writing, WritingId,
};
pub use size::{Size, SizeError};
pub use slug::{Slug, SlugError};
pub use special::{Rank, Special};
pub use spoken::{Either, Every};
pub use tint::Tint;
pub use txtar::{Entry, Txtar};
pub use visible::{Visible, steers};
pub use why::Why;
pub use year::YearLast;
pub use zone::{Zone, ZoneError};
