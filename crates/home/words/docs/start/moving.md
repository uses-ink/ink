---
title: moving in
description: bring a blog from hugo, jekyll or another program, or notes from obsidian.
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

it knows hugo, zola, jekyll, hexo, astro, eleventy and obsidian by their files, takes any other folder of markdown as it is, and says what it left behind, writings first. look at the result before you send it:

```sh
ink serve ./blog
ink check ./blog
```

the first shows the site in your browser, and again each time you save a file. the second says what is wrong in it, and
sends nothing.

`ink import` does not know every way to hide a text. it names files and folders that may show what was hidden, by
these signs. read those, or everyone can once you send the folder:

- **hugo:** `draft` set for a whole folder with `cascade`, `render: never`, `headless`, an `expiryDate`, `password`,
  and shortcodes with words in them that ink does not know.
- **jekyll:** files under `exclude`, and what is between `{::comment}` and `{:/comment}`.
- **any of them:** html with `hidden` or `display: none`.
- **obsidian:** what comes after a `%%` that is never closed.

| from | what it does |
|---|---|
| hugo | takes the folders its settings name, or `content` and `static`, makes one file of a post that has a folder, turns `figure`, `ref`, `highlight` and `youtube` into markdown |
| jekyll | takes posts, drafts and pages in markdown, turns `post_url`, `link`, `highlight` and `relative_url` into markdown |
| zola, hexo, astro, eleventy | takes what is written and its pictures, with old addresses and the tags for pictures, links and films |
| obsidian | makes links of `[[wikilinks]]`, shows embedded pictures, takes `%%comments%%` out, leaves the folder of templates behind |

titles, dates, tags and drafts come along, and so do your name and the title of the site. links lead to where the files went. where hexo or obsidian began a new line, a `\` at the end of the line keeps it. html in your texts becomes markdown where markdown has a way to say it; `ink check` shows you the rest.

import tells you what it did not take. look for these two:

- **no day:** a text without a `date:` is a page and not in your feed. import takes the day from the names the program itself has for it, and tells you the other names it saw one under.
- **drafts now:** a shortcode of your theme may show what is in it, or lock it away, and ink cannot tell which. a post with one is a draft with everything in it, and so is a post whose `date:` can be read in two ways, like `01/02/2024`. look at each, mend it, and take `draft: true` out.

if your site keeps its domain, old links to it keep working: a post whose address changes gets the old one as an alias, and your feed is also at the address it had, so those who follow it stay.

themes, layouts and scripts stay behind. pick a [look](../site/looks.md) instead.
