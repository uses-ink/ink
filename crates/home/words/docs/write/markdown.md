---
title: markdown
description: what you type, and what becomes of it.
---

a post is plain text with a few signs in it, which is called markdown. what you type, and what becomes of it:

{% filter shown %}
## a cold sunday

the canal froze. **nobody** skated, and one duck was *very* surprised.

- bread, second try
- a new chain for the red bike

there are [more pictures](pictures.md).

![a heron on a post in the canal](canal.svg)
{% endfilter %}

an empty line starts a new paragraph. lines right under each other are joined, and a `\` at the end of one keeps the break, as in
a poem. in a cell of a table, `<br>` does that. a line with one `#` is the title of the post, and one with `##` a heading in it.

it is the markdown github reads, so tables, task lists, quotes and footnotes work too.

## links

to link to another page of yours, name its file, as above. ink works out the address, and tells you when that file is not
there. an address like `https://example.com` is a link as it is.

every heading has a link to itself, the `#` that shows when you point at it. copy that to send someone right there.

## terms

a word on a line and what it means after a colon make a list of definitions:

```markdown
crumb
: the inside of a loaf.
```

## what is left out

a few tags only mark words, and those ink reads: `H<sub>2</sub>O`, `15<sup>th</sup>`, and `<b>`, `<i>` and `<s>`. other html is left out, scripts too. ink tells you where.
