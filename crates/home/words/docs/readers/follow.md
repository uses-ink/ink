---
title: following
description: a feed, mail, and how a reader finds a post.
---

## a feed

once you have posts, your site has a feed at `/feed.xml`. people who use a feed reader, a program that watches many sites,
see there when you write. it finds the feed from the address of your site. each post is there whole, with links and pictures
that work away from your page. a picture that is webp, or wider than the widest copy ink makes, is a jpg there, for mail
programs that show nothing else. one that moves, or lets the page show through, stays as you sent it, for a jpg can do
neither. ink makes no jpg of an avif, a gif or an svg, so they go as they are, and a program that cannot show one shows its
description.

if your feed had another address before, name it under `aliases` in `{{ settings }}`, and its readers stay.

a jpg your site has published stays as long as its post, its picture and the feed do, for mails that are out show it. it
counts toward the size of your site like any file. when there is no room, only pictures that have no jpg yet go without one.

## by mail

ink sends no mail. a service does it for you: look for one that reads a feed and mails each new post. give it
`{{ site }}/feed.xml`, and put the page where your readers sign up there in `{{ settings }}`:

```toml
newsletter = "https://example.com/join"
```

ink then shows "posts by mail" beside "rss" on every page, once you have a post. with a list of your own, its duties are
yours too: a name and an address under each mail.

before you tell anyone, see that the service has not queued your old posts.

look at a draft before you send it, for mail cannot be taken back. a post you rename may be mailed again. everyone gets
every post, in all your languages. for a series, a weekly digest is kinder than five mails in an hour.

## writing back

put a mail address in `{{ settings }}`:

```toml
me = ["wren@example.org"]
```

every post and page then ends with "reply by mail", and so does each post in your feed. it starts a mail to you with
"re:" and the title as its subject.

whoever replies learns the address, so use one made for this. ink writes it in codes, so it stands nowhere as text, which
keeps off some of the robots that collect addresses, and not all.

to show an answer under a post, ask first: a mail was written to you alone, and a post elsewhere was not written for your
page. then quote it, and say who wrote it and when:

```markdown
> i counted mine twice. it is 44, not 42.

[ada, on social.example](https://social.example/@ada/1234), 20 december 2026
```

if you shared the post elsewhere, link to that at its end, so that people can answer there:

```markdown
[talk about this on social.example](https://social.example/@wren/1234)
```

## a search

if you have an account on mastodon or the like, name it in `{{ settings }}`:

```toml
me = ["@wren@social.example"]
```

someone who searches there for your name at your site, like `@wren@wren.example`, finds that account and can follow it.
the account stays where it is. a folder built with `ink build` cannot answer such a search by itself, so it says what your
host has to send on.

## finding a post

your home page lists your posts, newest first. tags have pages of their own, listed at `/tags/`.

`{{ site }}/search/` finds a word in the titles, tags, days and texts of all that is on your site. the word may be typed
without its accents or vowel points, and in small letters. with them, the pages that have it so come first. it also finds
longer words that begin with it, so one letter finds many pages. drafts, posts of a later day and names that start with `_`
are not found. once a list of yours goes on on a second page, every page leads to the search at its foot. you can link to it yourself before that.

on a very large site, or a slow server, a search may look only at your newest pages. it says so then.

no search is counted, and what was searched for is not kept. a server answers, so what `ink build` makes has no search. to
have none, write `search = false` in `{{ settings }}`.
