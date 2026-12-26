//! The field a site is searched with.

use crate::scale::{gap, icon, line};

unspliced::css! {
    #[unscoped]
    pub mod sheet;

    .search { display: flex; flex-wrap: wrap; gap: (gap::THIN); margin-bottom: (gap::WIDE); }
    .search input, .search button { min-height: (icon::TOUCH); padding-inline: (gap::EVEN); font: inherit; color: var(--fg); background: var(--bg); border: (line::HAIR) solid var(--muted); border-radius: (line::CORNER); }
    .search input { flex: 1 1 12rem; min-width: 0; }
    .search button { cursor: pointer; }
    /* The day, and what the page says after it, are no one sentence. */
    .entries time { margin-inline-end: (gap::THIN); }
}
