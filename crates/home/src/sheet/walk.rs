use look::scale::{gap, icon, leading, line, pace, text, until};

unspliced::css! {
    #[unscoped]
    pub mod walk;

    /* As tall as the window, for the little guy stands on the ground beside it. */
    .guide { align-items: stretch; min-width: 0; margin: 0; padding: 0; border: 0; }
    .guide .say { grid-template-rows: auto auto 1fr; }
    .stairs { position: relative; display: grid; align-content: start; justify-items: start; }
    .stairs label { position: relative; display: inline-flex; align-items: center; gap: (gap::THIN); min-height: (icon::TOUCH); color: var(--soft); cursor: pointer; transition: color (pace::QUICK); }
    .stairs label:hover { color: var(--ink); }
    /* The number is in the middle of its ring, and starts where the words above it do. */
    .count { position: relative; display: grid; place-items: center; width: 2rem; height: 2rem; margin-left: calc(-1 * (gap::THIN)); font-weight: var(--title-weight); }
    .ring { position: absolute; inset: 0; width: 100%; height: 100%; opacity: 0; scale: 0.6; rotate: -60deg; transition: opacity (pace::QUICK), scale (pace::CALM) var(--ease), rotate (pace::CALM) var(--ease); }
    .greeter { position: absolute; right: 0; bottom: 0; width: 8rem; height: 11rem; }
    .say > input:nth-of-type(1):checked ~ .stairs label:nth-of-type(1),
    .say > input:nth-of-type(2):checked ~ .stairs label:nth-of-type(2),
    .say > input:nth-of-type(3):checked ~ .stairs label:nth-of-type(3),
    .say > input:nth-of-type(4):checked ~ .stairs label:nth-of-type(4) { color: var(--ink); }
    .say > input:nth-of-type(1):checked ~ .stairs label:nth-of-type(1) .ring,
    .say > input:nth-of-type(2):checked ~ .stairs label:nth-of-type(2) .ring,
    .say > input:nth-of-type(3):checked ~ .stairs label:nth-of-type(3) .ring,
    .say > input:nth-of-type(4):checked ~ .stairs label:nth-of-type(4) .ring { opacity: 1; scale: 1; rotate: 0deg; }
    .say > input:focus-visible ~ .stairs { outline: (line::RULE) solid var(--ink); outline-offset: (line::RULE); border-radius: (line::CORNER); }

    /* One window for each step, as tall as what is in it: it is the last thing on the page, so nothing below it moves. */
    .walk { min-width: 0; }
    .pane { display: none; grid-template-columns: minmax(0, 1fr); gap: (gap::THIN); min-width: 0; margin: 0; }
    .say:has(> input:nth-of-type(1):checked) ~ .walk .pane:nth-of-type(1),
    .say:has(> input:nth-of-type(2):checked) ~ .walk .pane:nth-of-type(2),
    .say:has(> input:nth-of-type(3):checked) ~ .walk .pane:nth-of-type(3),
    .say:has(> input:nth-of-type(4):checked) ~ .walk .pane:nth-of-type(4) { display: grid; }
    /* What the script has not come to yet: it is there for who is read to, who waits for no hand. */
    [data-yet] { opacity: 0 !important; }
    .face { position: relative; min-width: 0; padding: (line::BAR); }
    .face > :last-child { pointer-events: none; }
    .title { min-width: 0; margin: 0 auto 0 (gap::THIN); }
    .staged { position: relative; display: grid; align-content: start; min-width: 0; padding: var(--room); background: color-mix(in srgb, var(--sheet) 35%, var(--bg)); }
    .staged:has(> .launch) { padding-block: (gap::DEEP); }
    .caption { display: flex; flex-wrap: wrap; align-items: center; justify-content: space-between; gap: 0 (gap::EVEN); min-height: (icon::TOUCH); font-size: (text::SMALL); line-height: (leading::CLOSE); color: var(--soft); }
    .ask { display: inline-flex; align-items: baseline; gap: (gap::THIN); }
    .ask:has([hidden]) { visibility: hidden; }
    .next { display: inline-flex; align-items: center; gap: (gap::THIN); min-height: (icon::TOUCH); margin-left: auto; color: var(--ink); font-size: (text::BODY); font-weight: var(--title-weight); white-space: nowrap; text-decoration: none; cursor: pointer; }
    .onward { width: (icon::WORD); height: (icon::WORD); rotate: -48deg; transition: translate (pace::QUICK) var(--ease); }
    .next:hover .onward { translate: 5px 0; }
    @keyframes nudge { 50% { translate: 6px 0; } }
    [data-over] .onward { animation: nudge (pace::SLOW) (pace::CALM) 2; }

    .launch { display: grid; min-width: 0; grid-template-columns: minmax(0, 1fr); justify-items: center; gap: (gap::EVEN); }
    .handheld { display: none; margin: 0; color: var(--soft); text-align: center; }
    @media (pointer: coarse) and (max-width: (until::TABLET)) {
        .handheld { display: block; }
        .launch .tabs { display: none; }
        .launch .system { display: none !important; }
        .pane:has(.launch) .caption > span { display: none; }
        .staged:has(> .launch) { padding-block: (gap::EVEN); }
    }
    .system { display: none; min-width: 0; grid-template-columns: minmax(0, 1fr); justify-items: center; gap: (gap::EVEN); width: min(100%, 21rem); }
    .system > p { margin: 0; font-size: (text::SMALL); color: var(--soft); }
    .launch input:nth-of-type(1):checked ~ .system:nth-of-type(1),
    .launch input:nth-of-type(2):checked ~ .system:nth-of-type(2),
    .launch input:nth-of-type(3):checked ~ .system:nth-of-type(3) { display: grid; }
    .finder { position: relative; min-width: 0; width: 100%; padding: (gap::THIN); }
    .field, .found { position: relative; display: flex; align-items: center; gap: (gap::THIN); min-height: (icon::TOUCH); margin: 0; padding-inline: (gap::THIN); }
    .found { border-radius: (line::CORNER); background: color-mix(in srgb, var(--sky) 24%, transparent); }
    .field > :last-child, .found { min-width: 0; overflow-wrap: anywhere; }
    .found { flex-wrap: wrap; }
    .found > :last-child { margin-left: auto; }
    .glass, .program { flex: none; width: (icon::WORD); height: (icon::WORD); }

    @media (max-width: (until::TABLET)) { .greeter { width: 5rem; height: 6.875rem; } }
    @media (max-width: (until::SLIM)) { .title { overflow-wrap: anywhere; hyphens: auto; } .greeter, .glass, .program { display: none; } .next { min-width: 0; white-space: normal; } }
    @media (prefers-reduced-motion: reduce) { [data-again] { display: none; } }
}
