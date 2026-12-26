unspliced::css! {
    #[unscoped]
    pub mod look;

    :root {
        --font-body: initial;
        --font-ui: initial;
        --font-code: monospace;
        --size: 1rem;
        --measure: 33rem;
        --bg: Canvas;
        --fg: CanvasText;
        --muted: color-mix(in srgb, CanvasText 62%, Canvas);
        --rule: color-mix(in srgb, CanvasText 15%, Canvas);
        --link: LinkText;
        --code-bg: color-mix(in srgb, CanvasText 6%, Canvas);
        --code-keyword: CanvasText;
        --code-string: CanvasText;
        --code-value: CanvasText;
        --code-name: CanvasText;
        --code-deleted: CanvasText; --code-inserted: CanvasText;
        --title-weight: 650;
    }
}
