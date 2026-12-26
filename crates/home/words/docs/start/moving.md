---
title: moving in
description: bring a blog from hugo or jekyll, or notes from obsidian.
---

do not send the old folder as it is:

- **hugo and jekyll** keep posts where ink does not look for them, or with signs only they know.
- **obsidian:** `[[links]]` and `![[pictures]]` show as typed, and anyone can read what is between `%%` and `%%`.

[the `ink` program](program.md) makes a folder that is ready to send.

## a new folder

`ink import` makes a new folder out of an old one. the old one stays as it is.

```sh
ink import ./old ./blog
```

it knows hugo, jekyll and obsidian by their files, and says what it left behind. look at the result before you send it:

```sh
ink serve ./blog
ink check ./blog
```

the first shows the site in your browser, and again each time you save a file. the second says what is wrong in it, and
sends nothing.

`ink import` does not know every way to hide a text, and does not say so when it meets one. look for these yourself, or
everyone can read them once you send the folder:

- **hugo:** `draft` set for a whole folder with `cascade`, `render: never`, an `expiryDate` that is over, `password`, and
  shortcodes that lock or hide what is in them.
- **jekyll:** files under `exclude`, and what is between `{::comment}` and `{:/comment}`.
- **obsidian:** what comes after a `%%` that is never closed.

| from | what it does |
|---|---|
| hugo | takes `content` and `static`, makes one file of a post that has a folder, turns `figure`, `ref`, `highlight` and `youtube` into markdown |
| jekyll | takes posts, drafts and pages in markdown, turns `post_url`, `link`, `highlight` and `relative_url` into markdown |
| obsidian | makes links of `[[wikilinks]]`, shows embedded pictures, takes `%%comments%%` out |

titles, dates, tags and drafts come along, and so do your name and the title of the site. links lead to where the files went.

if your site keeps its domain, old links to it keep working: a post whose address changes gets the old one as an alias.

themes, layouts and scripts stay behind. pick a [look](../site/looks.md) instead.
