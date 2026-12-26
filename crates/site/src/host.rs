use std::num::{NonZeroU32, NonZeroUsize};

use jiff::Timestamp;
use model::{Address, Secret};

mod hosted;

/// What the caller of a build knows and ink must not guess: where the site lives, its name, its limits.
#[derive(Debug, Clone)]
pub struct Host {
    /// Where the site lives.
    pub address: Address,
    /// The address it keeps for good, when it lives at another: see [`Settings::given`](model::Settings::given).
    pub given: Option<Address>,
    /// The site's name when `_ink.toml` gives no title: a handle on the server, a folder name locally.
    pub name: String,
    /// The ink that publishes it, which its pages lead to; none for a site that goes elsewhere.
    pub ink: Option<Address>,
    /// What the addresses of drafts are made from; without it they have none.
    pub secret: Option<Secret>,
    /// The time: posts of a later day wait.
    pub now: Timestamp,
    /// How much a folder may hold.
    pub limits: Limits,
    /// Whether whoever serves the site answers those who search it.
    pub search: bool,
    /// Whether a page that has no picture gets a [`Card`](model::Card) for whoever shows a link to it.
    pub cards: bool,
    /// How pictures are shrunk for narrow screens.
    pub shrink: Shrink,
}

/// How pictures are shrunk: the widths to make and how hard to compress them. The host decides.
#[derive(Debug, Clone, PartialEq)]
pub struct Shrink {
    /// Widths in pixels of the copies made of a wider picture.
    pub widths: Vec<NonZeroU32>,
    /// AVIF quality, 1 to 100.
    pub quality: f32,
    /// AVIF encoder speed, 1 (slow, small) to 10 (fast, larger).
    pub speed: u8,
    /// The most pixels a picture may have; bigger ones are left out of the site, since every reader's
    /// browser would have to decode them.
    pub pixels: u64,
    /// The most bytes of memory one picture may take while it is read and shrunk; one that needs more is left out like
    /// one with too many pixels.
    pub memory: u64,
    /// The most bytes all pictures may take at once, across every thread.
    pub together: u64,
    /// Whether a build leaves copies nobody made yet for [later](Self::make), and serves those pictures as they were sent. Cards wait with them.
    pub later: bool,
}

/// How much a folder may hold. The host decides; nothing here picks a number for it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Limits {
    /// Files, links and folders, hidden or not: everything a host looks at.
    pub files: usize,
    /// Bytes in one file; a bigger file is skipped and reported.
    pub file_bytes: u64,
    /// Bytes in one file ink reads as text: markdown, settings, CSS. A page takes many times its text in memory.
    pub text: usize,
    /// Bytes in the whole folder; past this the build is refused.
    pub total_bytes: u64,
    /// How many folders deep a file may sit; a deeper one is skipped and reported.
    pub folders: usize,
    /// How deep quotes, lists and marked text may nest, and the parts of a formula; deeper levels are flattened and
    /// noted, and a deeper formula is shown as written.
    pub depth: usize,
    /// Bytes of front matter in one file, and of one `_ink.toml`. Titles and aliases are written many times.
    pub front: usize,
    /// Bytes of code coloured in one file; the rest is shown plain.
    pub code: usize,
    /// Bytes of math drawn in one file; the rest is shown as written.
    pub math: usize,
    /// Notes kept about one file; the rest are counted.
    pub notes: usize,
    /// Writings on one page of a list; a longer one goes on on another.
    pub list: NonZeroUsize,
    /// Bytes in the finished site; past this the build is refused.
    pub output: u64,
    /// Bytes of the pages' words a search reads, the newest first; of the others only what stands over their text.
    pub search: u64,
}

impl Limits {
    /// None at all, for a folder that is a part of the program itself.
    pub const NONE: Self = Self {
        files: usize::MAX,
        file_bytes: u64::MAX,
        text: usize::MAX,
        total_bytes: u64::MAX,
        folders: usize::MAX,
        depth: usize::MAX,
        front: usize::MAX,
        code: usize::MAX,
        math: usize::MAX,
        notes: usize::MAX,
        list: NonZeroUsize::MAX,
        output: u64::MAX,
        search: u64::MAX,
    };
}
