use look::scale::{gap, icon, leading, line, pace, text, until};

unspliced::css! {
    #[unscoped]
    pub mod hero;

    .hero { position: relative; }
    .hero h1 { font-size: (text::TITLE); }
    .word { position: relative; display: inline-block; }
    @keyframes draw { from { clip-path: inset(-50% 100% -50% -5%); } to { clip-path: inset(-50% -5% -50% -5%); } }
    .underline { position: absolute; left: -2%; bottom: -0.18 em; width: 104%; height: 0.35 em; animation: draw (pace::SLOW) (pace::CALM) var(--ease) backwards; }

    .sending { display: flex; flex-wrap: wrap; align-items: center; gap: (gap::THIN); margin-top: (gap::THIN); }
    .send { position: relative; flex: none; width: (icon::ALONE); height: (icon::ALONE); padding: 0; border: 0; background: transparent; cursor: pointer; transition: translate (pace::QUICK), rotate (pace::CALM) var(--ease); }
    .send[hidden] { display: none; }
    /* Nothing would fly. */
    @media (prefers-reduced-motion: reduce) { .send { display: none; } }
    [data-sending] .window .screen iframe { pointer-events: none; }
    .send:hover { rotate: -4deg; translate: 0 -2px; }
    .send:active { rotate: 0deg; translate: 0 3px; }
    .key { width: 100%; height: 100%; }
    .flier { position: absolute; z-index: 3; left: 0; top: 0; width: 3rem; height: 3.75rem; opacity: 0; pointer-events: none; }

    /* The room above the window is what the little guy sits in. */
    .stage { position: relative; min-width: 0; padding-top: (gap::VAST); }
    .aim { position: absolute; left: 7rem; top: 1.75rem; width: 3.5rem; height: 2.75rem; }
    .live { position: absolute; z-index: 1; white-space: nowrap; left: 0; top: (gap::THIN); margin: 0; rotate: -5deg; font-size: (text::SMALL); line-height: (leading::TIGHT); font-weight: var(--title-weight); font-variation-settings: "INFM" 100, "BNCE" 60; }
    .live, .bar { user-select: none; }
    @media (scripting: none) { .live, .aim { visibility: hidden; } }
    .name { font: inherit; color: var(--ink); padding: 0; border: 0; border-bottom: (line::RULE) solid var(--sky); border-radius: 0; background: transparent; outline: none; min-width: 1ch; max-width: 12rem; field-sizing: content; }
    .name[hidden] { display: none; }
    .name:focus { border-bottom-color: var(--tomato); }
    /* An address too long for its bar is cut, and a ring round the name with it: it goes round the bar. */
    .name:focus-visible { outline: none; }
    .bar:has(.name:focus-visible) { outline: (line::RULE) solid var(--ink); outline-offset: calc(-1 * (line::BAR)); border-radius: (line::CORNER); }
    [data-sending] .window iframe[data-shown] { opacity: 0; transition: none; }

    .window { position: relative; margin: 0; padding: (line::BAR); }
    .bar { display: flex; align-items: center; gap: (gap::THIN); min-height: (icon::TOUCH); padding-inline: (gap::EVEN) 0; font-size: (text::SMALL); color: var(--soft); background: var(--sheet); }
    .address { min-width: 0; margin-left: (gap::THIN); overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
    .dot { width: 0.75rem; height: 0.75rem; }
    .screen { position: relative; overflow: hidden; aspect-ratio: 4 / 3; }
    .screen iframe {
        position: absolute;
        inset: 0;
        width: 200%;
        height: 200%;
        border: 0;
        transform: scale(0.5);
        transform-origin: 0 0;
        pointer-events: none;
    }
    @media (scripting: enabled) {
        .screen iframe { opacity: 0; transition: opacity (pace::QUICK); }
        .screen iframe[data-shown] { opacity: 1; }
    }
    /* It ends between two years of the posts. */
    .window .screen { aspect-ratio: auto; height: 18rem; }
    .window iframe { width: calc(100% / 0.7); height: calc(100% / 0.7); transform: scale(0.7); pointer-events: auto; }
    /* The page that was sent, under the terminal it was sent from. */
    .peek { position: relative; justify-self: end; width: min(100%, 17rem); margin-top: (gap::EVEN); padding: (line::BAR); }
    .peek .address { display: block; margin: 0; padding: (gap::HAIR) (gap::THIN); font-size: (text::SMALL); color: var(--soft); background: var(--sheet); }
    .peek .screen { aspect-ratio: 16 / 10; background: var(--bg); }
    .peek > :last-child { z-index: 1; }

    /* He is as tall as eleven parts, and sits down on the seventh. */
    .seated { position: absolute; top: calc((gap::VAST) - 7rem + (line::RULE)); right: (gap::WIDE); width: 8rem; height: 11rem; scale: -1 1; }
    /* Beside the window, the words start where it does and not where he does. */
    .hero .say { padding-top: (gap::VAST); }
    @media (max-width: (until::TABLET)) { .hero .say { padding-top: 0; } }
    @media (max-width: (until::PHONE)) {
        .hero h1 { font-size: (text::BANNER); }
        .seated { top: calc((gap::VAST) - 4.375rem + (line::RULE)); right: 0; width: 5rem; height: 6.875rem; }
        /* An address that is long ends before his feet. */
        .window .bar { padding-right: calc((gap::DEEP) + (gap::EVEN)); }
        /* The narrowest phones break one line more of the words above the list. */
        .window .screen { height: max(18rem, 37.5rem - 100vw); mask-image: linear-gradient(#000 calc(100% - (gap::THIN)), transparent); }
    }
    /* No room for a name to type in. */
    @media (max-width: (until::SLIM)) { .live, .aim, .window .bar, .bar .dot { display: none; } .hero h1 { font-size: (text::HEAD); } .window .screen { height: 18rem; } }
}
