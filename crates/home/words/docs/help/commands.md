---
title: every command
description: all you can type after ssh.
---

`{{ ssh }}` opens all that is yours, and `q` leaves. `?` shows every key there. to change a file, press `e` on it: you
get the line that fetches it and the one that sends it back. it copies the first, and pressed again the second.

add a word to do one thing, like `{{ ssh }} status`. `help` lists them all, and `help mv` says all that one word takes.

## your site

| word | what it does |
|---|---|
| `status` | says how your site stands |
| `ls` | lists your folder; `ls notes` one in it |
| `find bracket oil` | [finds words](../site/folder.md#finding-words) in all your files, drafts too |
| `cat post.md` | shows a file |
| `mv a.md b.md` | gives a file or folder another name, or puts it in a folder |
| `rm post.md` | takes a file off the site, or a folder with all in it |
| `settings` | shows where [your settings](../site/settings.md) are, the look too |
{% if domains %}| `domain` | shows your site at [a domain of your own](../site/domain.md) |
{% endif %}
## look after it

| word | what it does |
|---|---|
| `undo` | [takes the last change back](../care/undo.md) |
| `history` | lists the changes you can take back |
| `keys` | shows [your computers](../care/computers.md), adds, names or removes one |
| `invites` | shows [the ones you can give](../care/invites.md) |
| `leave` | says [how to delete everything](../care/leaving.md#your-site) |

## your readers

| word | what it does |
|---|---|
| `stats` | says [how often your site is read](../readers/stats.md) |

## only lines of text

`{{ ssh }}` alone opens a screen to move around in. with a screen reader, or if you just want lines, add a word:
`{{ ssh }} status` says how your site stands, and ends. every command does so.

on a mac or linux, `TERM=dumb {{ ssh }}` prints lines without a word too. for no colours, put `SetEnv NO_COLOR=1` under
`Host {{ host }}` in `~/.ssh/config`.
