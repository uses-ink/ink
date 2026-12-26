---
title: what goes in the folder
description: how files become posts, pages, sections and pictures.
---

nothing needs setting up. the name of a file says what it is.

| file | becomes |
|---|---|
| `2026-12-18-gear-ratios.md` | a post, dated, at `/gear-ratios/` |
| `about.md` | a page at `/about/`, linked at the top: no date, no post |
| `notes/` | a section at `/notes/`, with everything in it |
| `{{ readme }}` | the words at the top of your home page, or of a section; `README.md`, `index.md` and `_index.md` do the same |
| `{{ footer }}` | the words under every page |
| `{{ lost }}` | your words for an address that leads nowhere |
| `{{ settings }}` | [your settings](settings.md) |
| `{{ styles }}` | [your own css](css.md) |
| `canal.jpg` | a picture; `canal.dark.jpg` beside it is shown [in the dark](../write/pictures.md#drawings-in-the-dark) |
| `paper.pdf` | a file to link to; `.epub`, `.txt` and `.csv` too |

two posts of one name are both there: the later one has its date in its address.

## what stays off the site

any other file or folder whose name starts with `_` or `.`, and a [draft](../write/drafts.md).

a file ink sees a private key in stays off too, and ink says so. it does not see every one: not in a picture, a pdf or a zip. if
you ever sent a key, make a new one and stop using the old.

to show a key in a post, put words in place of its middle lines.

## other files

a pdf, a book, a text or a table goes on the site as you send it, with whatever it says of its author inside. link to it
like to a page. ink leaves out other kinds, and says so.

## a new name

when you give a file another name, its address changes too, and links to the old one break. put the old address on top of
the file, and it leads to the new:

```yaml
---
aliases: [/gears/]
---
```

## how much

one file may hold {{ file }}, and your folder {{ folder }} in up to {{ files }} files and folders. `{{ ssh }}` says how much you
have used.
