unspliced::css! {
    #[unscoped]
    pub mod sheet;

    .comment { color: var(--muted); font-style: italic; }
    .keyword { color: var(--code-keyword); }
    .string { color: var(--code-string); }
    .constant { color: var(--code-value); }
    .function, .type { color: var(--code-name); }
    .inserted { color: var(--code-inserted); }
    .deleted { color: var(--code-deleted); }
}
