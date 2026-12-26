use look::scale::{gap, icon, leading, line, pace, text, until};

unspliced::css! {
    #[unscoped]
    pub mod docs;

    .docs { display: grid; grid-template-columns: 12rem minmax(0, 1fr); gap: (gap::DEEP); align-items: start; }
    /* The groups, and under the one that is open its pages. */
    .side { position: sticky; top: (gap::EVEN); font-size: (text::SMALL); }
    /* In a low window the end of it would never come into sight. */
    @media (max-height: 48rem) { .side { position: static; } }
    .side ul, .folded ul { margin: 0; padding: 0; list-style: none; }
    .side ul ul, .folded ul ul { padding-inline-start: (gap::EVEN); }
    .side a, .folded a { position: relative; display: inline-block; padding-block: (gap::HAIR); color: var(--soft); text-decoration: none; }
    .side summary, .folded summary { display: flex; align-items: center; gap: (gap::HAIR); width: fit-content; padding-block: (gap::HAIR); list-style: none; color: var(--soft); cursor: pointer; }
    .side :is(a, summary):hover, .side [aria-current], .side [open] > summary, .folded [aria-current], .folded li > [open] > summary { color: var(--ink); }
    .here { position: absolute; left: calc(-1 * (gap::HAIR)); bottom: 0; width: calc(100% + 2 * (gap::HAIR)); height: 8px; }
    .fold { flex: none; width: 0.75 em; height: 0.75 em; transition: rotate (pace::QUICK); }
    [open] > summary > .fold { rotate: 90deg; }
    .folded { display: none; }
    .folded > summary { min-height: (icon::TOUCH); }
    @media (pointer: coarse) {
        .side a, .folded a { display: inline-flex; align-items: center; min-height: (icon::TOUCH); }
        .side summary, .folded summary { min-height: (icon::TOUCH); }
    }

    .text { min-width: 0; }
    /* The look of the text draws its own line, for pages that have no crayon. */
    :is(.text, .index) article h1::after { content: none; }
    .streak { display: block; width: 5rem; height: 0.5 em; margin-top: (gap::HAIR); }
    /* A line of words is as long as one reads well, and what is typed has all the room there is. */
    .text article > :not(pre, .wide, blockquote:has(> pre)), .index article { max-width: 35rem; }
    .text pre { white-space: pre-wrap; overflow-wrap: anywhere; }
    /* What is typed, and beside it what becomes of it. */
    .text article > blockquote:has(> pre) { display: grid; grid-template-columns: minmax(0, 1fr) minmax(0, 1fr); gap: (gap::EVEN); margin: (gap::EVEN) 0 (gap::WIDE); padding: 0; border: 0; color: inherit; }
    .text blockquote > pre { margin: 0; }
    .text blockquote > blockquote { min-width: 0; margin: 0; padding: (gap::EVEN); border: 0; color: inherit; }

    .docs .text blockquote h2 { margin-top: 0; }

    .steps { display: flex; flex-wrap: wrap; justify-content: space-between; gap: (gap::EVEN) (gap::WIDE); margin-top: (gap::DEEP); }
    .steps a { display: grid; font-weight: var(--title-weight); text-decoration: none; }
    .steps small, .topic span { font-size: (text::SMALL); line-height: (leading::CLOSE); font-weight: 400; color: var(--soft); }
    .after { margin-left: auto; text-align: right; }

    .topics { display: grid; grid-template-columns: repeat(auto-fill, minmax(min(100%, 16rem), 1fr)); gap: (gap::WIDE) (gap::DEEP); margin-top: (gap::DEEP); }
    .topic { display: grid; align-content: start; gap: (gap::HAIR); text-decoration: none; }
    .topic b { font-weight: var(--title-weight); font-variation-settings: "INFM" 100, "BNCE" 40; }
    .steps a, .topic b { text-decoration: underline; text-decoration-color: transparent; text-decoration-thickness: (line::RULE); text-underline-offset: 0.2 em; transition: text-decoration-color (pace::QUICK); }
    .steps a:hover, .topic:hover b { text-decoration-color: var(--sky); }

    @media (max-width: (until::TABLET)) {
        .docs { grid-template-columns: minmax(0, 1fr); gap: (gap::EVEN); }
        .side { display: none; }
        .folded { display: block; }
        .text article > blockquote:has(> pre) { grid-template-columns: minmax(0, 1fr); }
    }
    /* Too narrow for columns: each row is a few lines of its own. */
    @media (max-width: (until::PHONE)) {
        .docs article :is(table, tbody, tr, td) { display: block; }
        /* Not seen, and read out still: what each line of a row is. */
        .docs article thead { position: absolute; clip-path: inset(50%); }
        .docs article tr { padding-block: (gap::THIN); border-bottom: (line::HAIR) solid var(--edge); }
        .docs article td { padding: 0; border: 0; text-align: start; }
        .docs article td + td { color: var(--soft); }
    }
}
