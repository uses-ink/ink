---
title: rsync
description: makes the folder on ink the same as yours, on a mac or linux.
---

```sh
{{ rsync }}
```

makes the folder on ink the same as yours: what you deleted at home goes from the site too. windows does not have it.

the first time, put `-nv` after `rsync`: it lists what would be sent and deleted, and changes nothing.

- mind the slash after `./blog/`: without it, the folder itself is sent.
- hidden files are sent too. they are never on the site, and `--exclude '.*'` keeps them at home.
