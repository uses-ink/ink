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
- how often your pages were opened, and from which sites.
- in the server's log, the address you connect from, what you did and how it went.
- in the host's log, what the host did to your account: closing it, adding a key, giving it more room and the like, and when.
{% if github %}
when you pick a name, ink asks github for the ssh keys of that name, to see whose it is. it sends nothing but the name.
{% endif %}
## what you delete

your name stays when you delete everything: ink keeps it so that nobody else gets it, and the host's log has it where the
host did something to your account.

a file you delete is off your site at once. ink holds it until {{ steps }} more changes have come, so that you can
[undo](undo.md). backups made the way ink sets them up hold it for about two months more.

with git, old versions stay until you type this:

```sh
git push ink :{{ branch }}
```

it clears all that you pushed and leaves your site as it is. your next push sends everything again.

## about your readers

there's no cookie and no script, and where a reader connects from isn't kept. ink [counts](../readers/stats.md) how often each
page is opened, by day, and which site led there. the hours are kept for eight days, for the whole site only.

one thing could say something about someone: the name of the site they came from. if that is a site of their own, whoever writes
the page can guess who it was. browsers send it unless they are told not to. it goes when nobody came that way for half a year.

the server has to be running for any of this to go, so on a machine that is often off it all takes longer.

an address that leads nowhere is kept only if the site once had a page there. ink also keeps how many people a feed service
says it fetches for.
