---
title: following
description: a feed, mail, and how a reader finds a post.
---

## a feed

once you have posts, your site has a feed at `/feed.xml`. people who use a feed reader, a program that watches many sites,
see there when you write. it finds the feed from the address of your site. each post is there whole, with links and pictures
that work away from your page. a picture that is webp, or wider than the widest copy ink makes, is a jpg there, for mail
programs that show nothing else. one that moves, or lets the page show through, stays as you sent it, for a jpg can do
neither, and so do all of them when your site has no room left for the jpgs. ink can make no jpg of an avif, so one wider
than that copy is its description in the feed, and leads to your post.

ink sends no mail. readers who want your posts by mail can give `{{ site }}/feed.xml` to a service that turns a feed into
mail.

## writing back

put your mail address under every page, in `{{ footer }}`:

```markdown
[reply by mail](mailto:you@example.org)
```

## finding a post

your home page lists your posts, newest first. tags have pages of their own, listed at `/tags/`.
