---
title: my post is not there
description: why a file you sent is not on the site.
---

ink says what became of each file as you send it, and `{{ ssh }} status` says it again.

| why | what to do |
|---|---|
| it says `draft: true`, so it has a secret address and is in no list | [take the line out](../write/drafts.md) and send it again |
| its date has not come yet | it appears by itself [that day](../write/drafts.md#a-post-for-later), or give it an earlier date |
| its name does not end in `.md` | `ls blog` shows the whole name, which some programs hide; give it one that does |
| its name, or its folder's, starts with `_` or `.` | `{{ ssh }} mv _hello.md hello.md` |
| the lines on top do not parse, so the file is left out | ink shows you the line; put quotes round a value with a colon in it |
| it is larger than {{ file }}, or of a kind ink has no use for | make it smaller, or link to it where it lives |
| its name has no date and it has no `date:`, so it is a page and not in your feed | name it like `2026-11-30-hello.md` |
| it is at `/blog/hello/`: the folder was sent, and not what is in it | `{{ ssh }} rm blog`, then send `./blog/.` with scp, `./blog/` with rsync |
| it is a picture or a file, and no page shows it or links to it | [link to it](../site/folder.md#pictures-and-files), or name it under `unlinked` |
| it never arrived | `{{ ssh }} ls` shows what ink has; send it again |
