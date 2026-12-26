use look::scale::{gap, icon, leading, line, pace, text, until};

unspliced::css! {
    #[unscoped]
    pub mod term;

    .command { position: relative; display: flex; align-items: center; max-width: 100%; min-height: (gap::DEEP); padding: (gap::THIN) (gap::EVEN); }
    .command code { position: relative; font-size: (text::CODE); white-space: pre-wrap; overflow-wrap: anywhere; }
    .copy { position: relative; display: grid; place-items: center; flex: none; width: (icon::TOUCH); height: (icon::TOUCH); border: 0; border-radius: (line::CORNER); background: transparent; color: var(--ink); cursor: pointer; }
    .copy[hidden] { display: none; }
    .copy:hover { background: color-mix(in srgb, var(--ink) 8%, transparent); }
    .sheets, .done { width: (icon::WORD); height: (icon::WORD); transition: opacity (pace::QUICK), scale (pace::QUICK) var(--ease); }
    .done { position: absolute; opacity: 0; scale: 0.6; }
    .copy[data-done] .sheets { opacity: 0; scale: 0.6; }
    .copy[data-done] .done { opacity: 1; scale: 1; }

    .term { position: relative; display: grid; gap: (gap::EVEN); grid-template-columns: minmax(0, 1fr); min-width: 0; margin: 0; padding: var(--room); border: 0; }
    .tabs { position: relative; display: flex; flex-wrap: wrap; gap: 0 (gap::WIDE); }
    .tabs label { position: relative; display: inline-flex; align-items: center; min-height: (icon::TOUCH); color: var(--soft); cursor: pointer; transition: color (pace::QUICK); }
    .tabs label:hover { color: var(--ink); }
    .rule { position: absolute; left: 0; bottom: 0; width: 100%; height: 6px; opacity: 0.45; }
    .tab { position: absolute; left: calc(-1 * (gap::HAIR)); bottom: 0; width: calc(100% + 2 * (gap::HAIR)); height: 8px; opacity: 0; scale: 0.4 1; transition: opacity (pace::QUICK), scale (pace::CALM) var(--ease); }
    .out { position: relative; grid-column: 1; margin: 0; font-family: var(--font-code); font-size: (text::CODE); white-space: pre-wrap; overflow-wrap: anywhere; }
    .typed { display: inline-block; vertical-align: top; text-indent: 0; white-space: pre-wrap; }
    /* All of them on one place, which is as tall as the longest: nothing below moves when another is picked. */
    .panel { position: relative; min-width: 0; margin: 0; grid-column: 1; grid-row: 2; visibility: hidden; }
    .panel .copy { position: absolute; right: calc(-1 * (gap::THIN)); top: calc(-1 * (gap::THIN)); }
    .panel .row:first-child { padding-right: (gap::DEEP); }
    /* Only where something is being typed. */
    .caret { position: absolute; width: 1ch; height: 1.35 em; margin-left: (line::HAIR); background: var(--ink); opacity: 0.75; visibility: hidden; }
    .caret[data-on] { visibility: visible; }
    .tap { position: relative; display: inline-block; width: 1.35 em; height: 1.35 em; vertical-align: -0.3 em; text-indent: 0; user-select: none; }
    .aimed { color: var(--sky); }
    .art { color: var(--soft); }
    .row { display: block; padding-left: 2ch; text-indent: -2ch; }
    .row:has(.art) { line-height: (leading::TIGHT); }
    /* The little guy, and what he says in lines of its own. */
    .beside { display: flex; }
    .beside > :first-child { flex: none; }
    .beside > :last-child { min-width: 0; }
    .cell { display: inline-block; width: 1ch; height: 1lh; vertical-align: top; overflow: visible; fill: none; stroke: currentColor; stroke-width: 2; stroke-linecap: round; user-select: none; }

    /* What is typed comes letter by letter, and then its answer. */
    @keyframes rise { from { opacity: 0; translate: 0 6px; } }
    @keyframes type { from { clip-path: inset(0 100% 0 0); } to { clip-path: inset(0 0 0 0); } }
    input:nth-of-type(1):checked ~ .panel:nth-of-type(1),
    input:nth-of-type(2):checked ~ .panel:nth-of-type(2),
    input:nth-of-type(3):checked ~ .panel:nth-of-type(3),
    input:nth-of-type(4):checked ~ .panel:nth-of-type(4) { visibility: visible; }
    [data-seen] input:nth-of-type(1):checked ~ .panel:nth-of-type(1) .row,
    [data-seen] input:nth-of-type(2):checked ~ .panel:nth-of-type(2) .row,
    [data-seen] input:nth-of-type(3):checked ~ .panel:nth-of-type(3) .row,
    [data-seen] input:nth-of-type(4):checked ~ .panel:nth-of-type(4) .row { animation: rise (pace::CALM) (pace::CALM) var(--ease) backwards; }
    [data-seen] input:checked ~ .panel .row:first-child { animation: type (pace::CALM) steps(24) backwards; }
    input:nth-of-type(1):checked ~ .tabs label:nth-of-type(1),
    input:nth-of-type(2):checked ~ .tabs label:nth-of-type(2),
    input:nth-of-type(3):checked ~ .tabs label:nth-of-type(3),
    input:nth-of-type(4):checked ~ .tabs label:nth-of-type(4),
    input:nth-of-type(5):checked ~ .tabs label:nth-of-type(5),
    input:nth-of-type(6):checked ~ .tabs label:nth-of-type(6) { color: var(--ink); }
    input:nth-of-type(1):checked ~ .tabs label:nth-of-type(1) .tab,
    input:nth-of-type(2):checked ~ .tabs label:nth-of-type(2) .tab,
    input:nth-of-type(3):checked ~ .tabs label:nth-of-type(3) .tab,
    input:nth-of-type(4):checked ~ .tabs label:nth-of-type(4) .tab,
    input:nth-of-type(5):checked ~ .tabs label:nth-of-type(5) .tab,
    input:nth-of-type(6):checked ~ .tabs label:nth-of-type(6) .tab { opacity: 1; scale: 1; }
    :has(> input:focus-visible) > .tabs { outline: (line::RULE) solid var(--ink); outline-offset: (line::RULE); border-radius: (line::CORNER); }

    /* Here what is below is out of sight, so the box is as tall as what it shows. */
    @media (max-width: (until::PHONE)) {
        .panel { display: none; }
        input:nth-of-type(1):checked ~ .panel:nth-of-type(1),
        input:nth-of-type(2):checked ~ .panel:nth-of-type(2),
        input:nth-of-type(3):checked ~ .panel:nth-of-type(3),
        input:nth-of-type(4):checked ~ .panel:nth-of-type(4) { display: block; }
    }

    .quiet, .prompt { color: var(--soft); }
    /* No text of the page, so that no browser marks or copies it. */
    .prompt::before { content: "$ "; }
    .good { color: var(--good); }
    .odd { color: var(--odd); }
    .gone { color: var(--gone); }
    .link { text-decoration: underline; text-decoration-color: var(--sky); text-decoration-thickness: (line::RULE); text-underline-offset: 0.2 em; text-decoration-skip-ink: none; }
    /* What copies it has a line of its own. */
    @media (max-width: (until::SLIM)) { .panel { padding-top: (icon::TOUCH); } .panel .row:first-child { padding-right: 0; } }
}
