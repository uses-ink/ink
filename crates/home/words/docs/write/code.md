---
title: code and math
description: colours for code, and formulas in latex or typst.
---

## code

put code between two rows of three backticks. name the language after the first row and it gets colours. a `title` goes above
the block, and `{2,4-6}` marks those lines:

````
```rust title="src/main.rs" {2}
fn main() {
    println!("bloop");
}
```
````

in `sh`, lines that start with `$ ` are commands and the others what they print:

````
```sh
$ ls
canal.svg  2026-12-18-gear-ratios.md
```
````

## math

put latex between dollar signs: `$x^2$` in a sentence, `$$` around it for a line of its own.

```latex
$$ \sum_{i=1}^{n} i = \frac{n(n+1)}{2} $$
```

a block of code named `math` is a formula too.

typst works too. put `math: typst` on top of the page, or `math = "typst"` in [your settings](../site/settings.md) for all of them:

```typst
$$ sum_(i=1)^n i = (n(n+1))/2 $$
```

`$5 and $10` stay prices. commands that define others, like `\newcommand`, do not work, and neither
does typst's code after a `#`. when ink can't draw a formula it shows what you typed, and tells you why.
