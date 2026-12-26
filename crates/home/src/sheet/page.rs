use look::scale::{gap, icon, leading, line, pace, text, until};

unspliced::css! {
    #[unscoped]
    pub mod page;

    :root {
        --ink: var(--fg);
        --sheet: var(--code-bg);
        --soft: var(--muted);
        --sun: #f6c43d;
        /* What is drawn on the sun, which is yellow in the dark too. */
        --lead: #2a2521;
        --grass: #7fcb79;
        --good: #2b7530;
        --odd: #8a5a00;
        --gone: #b3361f;
        --edge: color-mix(in srgb, #2a2521 14%, transparent);
        --shade: color-mix(in srgb, #2a2521 32%, transparent);
        --wide: 64rem;
        --ease: cubic-bezier(0.16, 1, 0.3, 1);
        /* The room inside every drawn box. */
        --room: (gap::EVEN) (gap::WIDE);
        --side: (gap::WIDE);
    }
    @media (prefers-color-scheme: dark) {
        :root { --sun: #f2d36b; --grass: #9ad694; --good: #9ad694; --odd: #f2d36b; --gone: #f08a74; --edge: color-mix(in srgb, #efeae0 20%, transparent); --shade: #000; }
    }

    *, ::before, ::after { box-sizing: border-box; }
    /* Beside the structure of a writer's site, on the pages that have text of one, this one wins. */
    html {
        font-size: var(--size);
        color-scheme: light dark;
        background: var(--bg);
        color: var(--ink);
        font-family: var(--font-body);
        line-height: (leading::LOOSE);
    }
    body { max-width: none; margin: 0; padding: 0; }
    a { color: inherit; text-decoration: underline; text-decoration-color: var(--sky); text-decoration-thickness: (line::RULE); text-underline-offset: 0.2 em; text-decoration-skip-ink: none; }
    a:hover { text-decoration-color: var(--tomato); }
    :focus-visible { outline: (line::RULE) solid var(--ink); outline-offset: (line::RULE); border-radius: (line::CORNER); }
    h1, h2, .logo { margin: 0; font-weight: var(--title-weight); font-variation-settings: "INFM" 100, "BNCE" 60; line-height: (leading::TIGHT); letter-spacing: -0.01 em; }
    h1, h2 { font-size: (text::HEAD); text-wrap: balance; overflow-wrap: anywhere; hyphens: auto; }
    p { text-wrap: pretty; }
    svg { display: block; overflow: visible; pointer-events: none; }
    code { font-family: var(--font-code); }
    .grain { position: absolute; }

    .top, main, .end { max-width: var(--wide); margin-inline: auto; padding-inline: var(--side); }
    .top { display: flex; align-items: center; justify-content: space-between; flex-wrap: wrap; gap: 0 (gap::EVEN); margin-bottom: 0; padding-block: (gap::WIDE); }
    .top nav a { color: inherit; }
    /* The drawing has room around it that the words below have not. */
    .logo { display: flex; align-items: center; gap: (gap::THIN); margin-left: calc(-1 * (gap::THIN)); font-size: (text::LARGE); text-decoration: none; }
    .mark { width: (icon::ALONE); height: (icon::ALONE); }
    .top .links { display: flex; flex-wrap: wrap; gap: (gap::THIN); margin-right: calc(-1 * (gap::THIN)); font-size: (text::BODY); }
    .links a { white-space: nowrap; display: inline-flex; align-items: center; min-height: (icon::TOUCH); padding-inline: (gap::THIN); text-decoration: none; }
    .links a:hover { text-decoration: underline; text-decoration-color: var(--sky); text-decoration-thickness: (line::RULE); }

    .skip, .past { position: absolute; z-index: 9; top: 0; display: grid; align-items: center; min-height: (icon::TOUCH); padding-inline: (gap::THIN); background: var(--bg); clip-path: inset(50%); }
    .skip:focus-visible, .past:focus-visible { clip-path: none; }
    .past { right: 0; }

    main { padding-block: (gap::EVEN) (gap::VAST); }
    main > section { scroll-margin-top: (gap::WIDE); }
    main > section + section { margin-top: (gap::VAST); }
    /* What is said on the left, what is shown on the right, and both on the same edges all down the page. The words start at
       the top of what they speak of. */
    .split { display: grid; grid-template-columns: minmax(0, 5fr) minmax(0, 6fr); gap: (gap::DEEP); align-items: start; }
    /* Only the script says so, once it is there to show them again. */
    main > section > * { transition: opacity (pace::SLOW) var(--ease), translate (pace::SLOW) var(--ease); }
    main > section > :nth-child(2) { transition-delay: (pace::QUICK); }
    @media screen { [data-motion] main > section:not([data-seen]) > * { opacity: 0; translate: 0 28px; } }
    [data-guy] { pointer-events: auto; }
    .say { display: grid; grid-template-columns: minmax(0, 1fr); gap: (gap::EVEN); align-content: start; min-width: 0; }
    .say p { margin: 0; }
    /* What is pressed, drawn or only a hint is no text: marking a page leaves it out, and so does copying. */
    button, label, legend, .logo, .links { user-select: none; }
    input { user-select: text; }
    /* What picks one of a few is its label, drawn as each place wants it. */
    [type="radio"] { position: absolute; opacity: 0; pointer-events: none; }
    .behind { position: absolute; inset: 0; width: 100%; height: 100%; }
    .unseen { position: absolute; width: 1px; height: 1px; overflow: hidden; clip-path: inset(50%); white-space: nowrap; user-select: none; }

    @media (max-width: (until::TABLET)) { .split { grid-template-columns: minmax(0, 1fr); gap: (gap::WIDE); } }
    @media (max-width: (until::PHONE)) {
        :root { --room: (gap::EVEN); --side: (gap::EVEN); }
        .top { padding-block: (gap::THIN); }
        main { padding-bottom: (gap::DEEP); }
        main > section + section { margin-top: (gap::DEEP); }
    }

    @media (prefers-reduced-motion: no-preference) {
        html { scroll-behavior: smooth; }
        @view-transition { navigation: auto; }
    }
    @media (prefers-reduced-motion: reduce) {
        *, ::before, ::after { animation: none !important; transition: none !important; }
    }
}
