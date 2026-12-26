---
title: settings
description: what you can say in {{ settings }}.
---

a site needs no settings. if you want some, put them in a file `{{ settings }}` in your folder:

```toml
title = "wren"
description = "bikes, bread and tiny synths"
look = "quiet"
lang = "en"
author = "wren"
feed = true
search = true
timezone = "Europe/Berlin"
```

| key | what it does |
|---|---|
| `title` | the name at the top; without it, the heading of your `{{ readme }}` or your name |
| `description` | one sentence about the site |
| `look` | [how it looks](looks.md), `quiet` if you don't say |
| `math` | what you type [formulas](../write/code.md#math) in: `latex`, or `typst` |
| `lang` | the language you write in; a screen reader picks its voice by it |
| `author` | your name in the feed, if it is not the title |
| `feed` | a feed at `/feed.xml` once there are posts; `false` for none |
| `aliases` | addresses your feed had before, like `["/index.xml"]`: ink gives the feed there too, so nobody who reads it has to do a thing |
| `search` | a page at `/search/` that finds what you wrote, wherever someone answers it; `false` for none |
| `credit` | "made with ink" at the bottom of every page ink hosts; `false` takes it away |
| `timezone` | where the day of a post begins, `UTC` if you don't say |
| `me` | where else you are: a mail address (readers see ["reply by mail"](../readers/follow.md#writing-back)), an account like `@wren@social.example` ([a search for your site's name finds it](../readers/follow.md#a-search)), or a page of yours, which mastodon and others then see is yours |
| `newsletter` | a page where people sign up to get your posts by mail, shown as "posts by mail" beside "rss"; [how](../readers/follow.md#by-mail) |
| `mentions` | the address of a service that takes in webmentions for you, like webmention.io |
| `server` | where you send this folder, like `example.com`: `ink check` and `ink serve` then end with the command that publishes it. a git remote named `ink` says it too |
| `unlinked` | [pictures and files](folder.md#pictures-and-files) that go up though no page links to them, like `["cv.pdf", "press/"]` |

a section can have its own `{{ settings }}`, with a `title`, a `look`, a `math` and a `lang`.

## languages

`lang` also decides the few words ink adds to a page, like "older" and the dates. it has them in english, french, german,
spanish, italian, portuguese (`pt-BR` for that of brazil) and dutch. for any other language they are english, and dates are
written `2026-12-18`.

a page in another language than the rest says so on top, `lang: de`, or a whole folder in its `{{ settings }}`.
