---
title: leaving
description: take your files home, and delete everything here.
---

## your files

you have them already: ink only holds a copy of your folder. to get that copy back, type this on any computer you
[use ink from](computers.md):

```sh
{{ fetch }}
```

it makes a folder `copy` with every file as you sent it. the program that runs this is [free software](<{{ source }}>), under
the AGPL.

## your site

```sh
{{ ssh }} leave
```

shows what will be deleted, and the line to type if you are sure. then your site, files, invites and keys are gone from ink.
backups made the way ink sets them up hold them for about two months more. a host may do it another way, so ask if it matters
to you.

nobody else gets your name, so old links to you never lead to a stranger. the name stays for that, and it stays in the
host's log too if the host did something to your account.
