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

## pictures and files

a file goes on your site once a page links to it, and a picture once a page shows it or links to it. until then ink says
it is not linked, and nobody can open it. posts, pages, your readme, footer and 404 words count, `url()` in your css does
too, and so does `favicon.png`. when the last link to a file goes, ink says so once. a draft's pictures are there for the
draft, under its address.

to give out the address of a file that no page links to, name it in `{{ settings }}`:

```toml
unlinked = ["cv.pdf", "ads.txt", "press/"]
```

a folder takes all that is in it, and `"/"` everything you send, but not what is still yours alone. what only a draft shows
is under the draft's address. what a post of a later day names stays off, and so does what is named by a text under `_` or by
one that ink could not read. if ink cannot look into something that may be a draft, a folder gives nothing, and ink says
which one it is.

to give a file out all the same, name the file itself. a picture you send before the draft that names it, or with a draft
that was refused, is on the site until that draft comes.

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

## finding words

```sh
{{ ssh }} find bracket oil
```

names the files that have both words, with the line and what it says there. what you sent last is looked at first. drafts,
posts for later and files that start with `_` are looked through too: only you can ask this. the words may be in the name of
the file. your readers have [a search of their own](../readers/follow.md#finding-a-post), which shows them only your site.
