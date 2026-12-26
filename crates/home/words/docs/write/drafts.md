---
title: drafts
description: a page only some can open, and a post that comes out by itself.
---

## a draft

put this on top of a file, above everything else, and nothing on your site leads to it:

```yaml
---
draft: true
---
```

it has a page all the same, at an address nobody can guess. ink tells you when you send it, and `{{ ssh }}` says it
again. give it to whoever should read it first. it stays the same until you rename the file.

its pictures are at their usual address, so somebody who guesses the name of one can see it.

to publish, take the lines out and send the file again.

## a post for later

give it a date that has not come yet. ink keeps it off the site, tells you so, and puts it up by itself when that day
begins. say where you live with `timezone` in [your settings](../site/settings.md), or the day begins in utc.
