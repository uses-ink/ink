---
title: lines on top
description: a title, a date, tags, a series. what a file can say about itself.
---

a file can start with a few lines about itself, between two rows of three dashes. you can leave any of them out, or all.

```yaml
---
title: "gears: just counting teeth"
date: 2026-12-18
description: for people who hate maths.
---
```

put quotes round a value with a colon in it.

| key | what it does |
|---|---|
| `title` | the title, when it is not the first heading |
| `date` | the date, when it is not in the file's name |
| `updated` | the day you last changed it, which the page and the feed then say |
| `description` | one sentence, for search engines and link previews; without one, the first paragraph |
| `draft` | `true` keeps it off the site, [for you to share first](drafts.md) |
| `look` | another [look](../site/looks.md) for this page alone |
| `math` | `typst` or `latex`, for the [formulas](code.md#math) of this page |
| `image` | the picture shown beside a link to it; without one, the first in the text, or a card with the title |
| `tags` | words like `[bikes, bread, c++]`; each gets a page that lists what has it |
| `contents` | `true` or `false`, for a [list of the headings](#a-long-one) on top |
| `series` | the name of a [series](#a-series) this is a part of |
| `aliases` | [old addresses](../site/folder.md#a-new-name) that should lead here, like `[/old/]` |
| `lang` | the [language](../site/settings.md#languages) of this page, when it is not the site's |

## a series

write the same `series: how bikes work` on top of every part. each of them then says which part it is, lists the
others, and leads to the part before and the one after. they go by date.

## a long one

a post that takes more than a few minutes and has at least three parts opens with a list of them. in a wide
window the list stands beside the text. `contents: true` puts it on any page, `contents: false` keeps it off.
