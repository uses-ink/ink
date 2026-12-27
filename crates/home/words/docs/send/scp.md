---
title: the whole folder
description: one command, scp, on a mac, linux or windows.
---

send only the folder of your site, never one above it, like your documents: anyone can read each text in it, unless its name
starts with `_` or `.`. sent too much? `{{ ssh }} undo` takes it back.

pick `scp` if you have never done this. it is on every mac, on linux, and on windows 10 and 11. in a terminal, from the
folder that holds `blog`:

```sh
{{ whole }}
```

everything in `blog` is sent, and ink takes up what is new or changed. so write, save, and run the same line again.

- the `/.` at the end means what is in the folder. without it, all of it lands in a section called `blog`.
- a file you deleted at home stays on ink until you type `{{ ssh }} rm old.md`, or send with [rsync](rsync.md).
