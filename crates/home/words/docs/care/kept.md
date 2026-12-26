---
title: what ink keeps
description: what it knows about you, and what it does not know about your readers.
---

## about you

no email, no password and no real name are asked for. ink has:

- your name, who let you in, and your invites.
- the public half of each of your keys, what that computer is called, and when it was last here, to within an hour.
- every file you sent, and what it takes to take back your last {{ steps }} changes.
- if you use git, every version you ever pushed, with the name and mail address in each commit.
- how often your pages were opened.
- in the server's log, the address you connect from, what you did and how it went.
{% if github %}
when you pick a name, ink asks github for the ssh keys of that name, to see whose it is. it sends nothing but the name.
{% endif %}
## what you delete

a file you delete is off your site at once. ink holds it until {{ steps }} more changes have come, so that you can
[undo](undo.md). backups made the way ink sets them up hold it for about two months more.

with git, old versions stay until you type this:

```sh
git push ink :{{ branch }}
```

it clears all that you pushed and leaves your site as it is. your next push sends everything again.

## about your readers

no addresses, no cookies, no scripts. ink only [counts](../readers/stats.md) how often a page was opened, and which sites led to
one.
