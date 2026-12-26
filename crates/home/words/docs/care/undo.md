---
title: undo
description: take back the last change, or a few of them.
---

```sh
{{ ssh }} undo
```

takes back your last change. type it again and the change is back, so to go two steps back, type `{{ ssh }} undo 2`.

`{{ ssh }} history` lists your last changes, each with a number. type that after `undo` to
take back the change and all that came after it.

ink keeps what you delete until {{ steps }} more changes have come. [leaving](leaving.md) deletes all of it. ink's backups hold
your folder, but not these changes: if the server is ever restored from one, there is nothing to undo.
