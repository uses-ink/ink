use super::Palette;
use unspliced::css::Color;

pub const PALETTE: Palette =
    Palette { ground: [0xf6, 0xf6, 0xf3], text: [0x1e, 0x20, 0x22], faint: [0x64, 0x68, 0x6d] };

const GROUND: Color = Palette::colour(PALETTE.ground);
const TEXT: Color = Palette::colour(PALETTE.text);
const FAINT: Color = Palette::colour(PALETTE.faint);

unspliced::css! {
    #[unscoped]
    pub mod look;

    :root {
        --font-body: ui-monospace, "SF Mono", "JetBrains Mono", "Menlo", "Consolas", monospace;
        --font-ui: var(--font-body);
        --font-code: var(--font-body);
        --size: 0.95rem;
        --measure: 44rem;
        --bg: (GROUND);
        --fg: (TEXT);
        --muted: (FAINT);
        --rule: #dfe0dc;
        --link: #1b6b4a;
        --code-bg: #ebece8;
        --code-keyword: #1b6b4a;
        --code-string: #6f5200;
        --code-value: #8a4b1f;
        --code-name: #2f5f8f;
        --code-deleted: #a63a2e; --code-inserted: #1b6b4a;
        --title-weight: 700;
    }

    @media screen and (prefers-color-scheme: dark) {
        :root {
            --bg: #171716; --fg: #d9dbd6; --muted: #8d918b; --rule: #2e302d; --link: #82d4ac; --code-bg: #20211f;
            --code-keyword: #82d4ac; --code-string: #dcc27a; --code-value: #e6a77e; --code-name: #93bde8; --code-deleted: #f0988b; --code-inserted: #82d4ac;
        }
    }

    :is(article, .intro) h1::before, h1.name::before { content: "#\u{a0}" / ""; color: var(--muted); }
    article h2::before { content: "##\u{a0}" / ""; color: var(--muted); }
    .year::before { content: "## " / ""; }
    blockquote { font-style: normal; }
}
