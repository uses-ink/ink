---
title: looks
description: six looks, light and dark.
---

make a file `{{ settings }}` in your folder with this line in it, and [send the folder](../send/scp.md):

```toml
look = "mono"
lang = "en"
```

`lang` is the language you write in. a screen reader picks its voice by it.

| look | is |
|---|---|
| `quiet` | the one you get. a book face, one column, warm paper |
| `plain` | your reader's own fonts and colours |
| `mono` | one width for every letter, for people who live in a terminal |
| `magazine` | big headlines, a masthead, a red pencil |
| `gallery` | pictures first: large in a post, and a wall of them where posts are listed, the newest across the page |
| `crayon` | ours, if you like it |

type the name in small letters, between straight quotes: `"`, not `“`. the file is `{{ settings }}`, with nothing after it: `ls blog`
shows its whole name.

all of them follow the light or dark mode of whoever reads.

want other colours? add [your own css](css.md).
