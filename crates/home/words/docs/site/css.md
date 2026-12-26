---
title: your own css
description: change the colours, the width, or anything else.
---

put a `{{ styles }}` in the folder. it comes after [the look](looks.md), so it has the last word. most of a look is in a few
variables:

```css
:root {
  --bg: light-dark(#fffdf5, #1c1a14);
  --fg: light-dark(#222222, #ece6d6);
  --link: light-dark(#a83f76, #f0a3c8);
  --measure: 34rem;
}
```

the first colour of `light-dark()` is for the light mode, and the second for the dark one.

crayon draws the line under its links in its own blue. to have it in your link colour, add
`a { text-decoration-color: var(--link); }`.

in `content`, write a letter as it is, `é` and not `\00e9`: a page loads fonts for the letters it can find.

ink sites have no scripts.
