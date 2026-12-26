use look::scale::{gap, icon, pace, text, until};

unspliced::css! {
    #[unscoped]
    pub mod end;

    /* One line beside a list: it stands on the first line of it. */
    .promise { align-items: first baseline; }
    .promise h2 { display: flex; align-items: center; gap: (gap::EVEN); }
    .promise ul { display: grid; grid-template-columns: 1fr 1fr; gap: (gap::THIN) (gap::WIDE); margin: 0; padding: 0; list-style: none; }
    .promise li { display: flex; align-items: center; gap: (gap::THIN); margin: 0; }
    .tick { flex: none; width: (icon::WORD); height: (icon::WORD); }
    @keyframes beat { 50% { scale: 1.14; } }
    [data-seen] .heart { animation: beat (pace::SLOW) (pace::SLOW) 2; }
    .heart { flex: none; width: (icon::ALONE); height: (icon::ALONE); rotate: -8deg; }

    .end { display: flex; justify-content: space-between; margin-top: 0; border-top: 0; padding-block: 0 (gap::DEEP); font-size: (text::SMALL); color: var(--soft); }
    .end p { margin: 0; }
    .love { display: inline-block; width: (icon::WORD); height: (icon::WORD); vertical-align: -0.4 em; rotate: -6deg; }
    .end:hover .love { animation: beat (pace::SLOW) 2; }

    .lost { display: flex; align-items: center; gap: (gap::DEEP); }
    .thinking { flex: none; max-width: 100%; width: 8rem; height: 11rem; }
    @media (max-width: (until::PHONE)) {
        .promise ul { grid-template-columns: minmax(0, 1fr); }
        .lost { flex-direction: column; align-items: start; gap: (gap::WIDE); }
    }
    @media (max-width: (until::SLIM)) { .heart { display: none; } }
}
