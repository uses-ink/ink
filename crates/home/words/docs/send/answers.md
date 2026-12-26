---
title: what ink answers
description: how to read what comes back when you send.
---

after every upload ink says what it did with each file, and where the site is:

```diff
~ 2026-11-30-gerald.md       post     /gerald/
+ 2026-12-18-gear-ratios.md  post     /gear-ratios/
  canal.dark.svg             picture  /canal.dark.svg
  canal.svg                  picture  /canal.svg
+ ideas.md                   draft    /drafts/907606e01a61b2ec34a6939a4b807a48/
```

`+` is new, `~` changed, `-` is gone. a file without a sign is as it was, and what ink says of it is
new: here a post shows both pictures now. all others are only counted.

if something in a file looks off, like a link to a page that is not there, ink shows you the line. it says so once;
`{{ ssh }}` says all of it again.

not what you wanted? [take it back](../care/undo.md).
