use look::scale::{gap, line, pace, text, until};

unspliced::css! {
    #[unscoped]
    pub mod looks;

    .pick { position: relative; display: grid; gap: (gap::EVEN); min-width: 0; margin: (gap::THIN) 0 0; padding: var(--room); border: 0; }
    .pick .line { position: relative; display: grid; font-size: (text::CODE); }
    .chosen { display: none; }
    @keyframes swap { from { opacity: 0; translate: 0 0.5 em; } }
    /* Two rows of three, each name under another. */
    .pick .tabs { display: grid; grid-template-columns: repeat(3, minmax(0, auto)); justify-content: start; gap: 0 (gap::DEEP); }
    @media (max-width: (until::SLIM)) { .pick .tabs { grid-template-columns: minmax(0, 1fr); justify-items: start; } }

    /* Held by the bottom, as a hand of cards is. */
    .deck { display: grid; justify-items: center; min-width: 0; padding-block: (gap::DEEP) (gap::EVEN); }
    .dealt { grid-area: 1 / 1; width: min(17rem, 54%); cursor: pointer; transform-origin: 50% 130%; }
    .dealt { transition: transform (pace::SLOW) var(--ease), filter (pace::CALM); filter: brightness(0.94); }
    .dealt .screen { aspect-ratio: 5 / 7; border-radius: (line::CORNER); box-shadow: 0 0 0 1px var(--edge), 0 1px 2px var(--shade), 0 14px 24px -14px var(--shade); }
    .dealt:nth-child(1) { transform: rotate(-15deg); }
    .dealt:nth-child(2) { transform: rotate(-9deg); }
    .dealt:nth-child(3) { transform: rotate(-3deg); }
    .dealt:nth-child(4) { transform: rotate(3deg); }
    .dealt:nth-child(5) { transform: rotate(9deg); }
    .dealt:nth-child(6) { transform: rotate(15deg); }
    .dealt:hover { filter: brightness(1); }

    .looks:has(input:nth-of-type(1):checked) .dealt:nth-child(1),
    .looks:has(input:nth-of-type(2):checked) .dealt:nth-child(2),
    .looks:has(input:nth-of-type(3):checked) .dealt:nth-child(3),
    .looks:has(input:nth-of-type(4):checked) .dealt:nth-child(4),
    .looks:has(input:nth-of-type(5):checked) .dealt:nth-child(5),
    .looks:has(input:nth-of-type(6):checked) .dealt:nth-child(6) { z-index: 1; filter: none; transform: translateY(-3%) scale(1.08); }
    input:nth-of-type(1):checked ~ .line .chosen:nth-of-type(1),
    input:nth-of-type(2):checked ~ .line .chosen:nth-of-type(2),
    input:nth-of-type(3):checked ~ .line .chosen:nth-of-type(3),
    input:nth-of-type(4):checked ~ .line .chosen:nth-of-type(4),
    input:nth-of-type(5):checked ~ .line .chosen:nth-of-type(5),
    input:nth-of-type(6):checked ~ .line .chosen:nth-of-type(6) { display: inline-block; animation: swap (pace::CALM) var(--ease); }

    /* The card in front stands out at the top, and here a box is above it. */
    @media (max-width: (until::TABLET)) { .deck { padding-top: (gap::VAST); } }
    @media (max-width: (until::PHONE)) {
        .pick .tabs { column-gap: (gap::EVEN); }
        .deck { padding-top: (gap::DEEP); }
    }
}
