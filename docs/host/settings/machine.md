# what the machine gives

ink looks at the machine and shares out what is there. most hosts change nothing here.

## memory and builds

ink builds as many sites at once as two thirds of the memory allow, and no more than there are cores. one build gets `1GiB` at most,
or less on a small machine. if something else runs beside ink, say what it may take:

```toml
[machine]
memory = "1GiB"
```

a site that needs more memory or time than one build may have is not built, and its writer is told. the time is `time` under `[build]`,
two minutes.

after a start ink builds what is missing, several sites at once, and keeps one place free for whoever sends something. somebody whose
last build ran out of time gets a place beside those, until one of theirs is done in time.

a build that hangs is stopped after those two minutes. on a server that builds two sites at once, all that nobody waits for is
late by that, like a post dated ahead. on one that builds a single site at a time, everyone waits.

## disk

```toml
[disk]
spare = "1GiB"
```

when less than this is free, ink takes nothing from anyone until there is room again. sites stay up.

what a build writes can fill the disk, unless builds have [a volume of their own](../run/machine/volume.md). either way keep an eye on it,
[as here](../care/watching.md).

## builds in a cage

each build can read its writer's folder and write its writer's site. it reaches no network, no other file and no other program.
if a machine cannot do that, ink does not start. `confine = "most"` under `[build]` takes what the machine can do, and
`"none"` lets a build reach whatever the server can. use neither with people you do not know.

## searches

every site can be searched. all searches together take a fifth of one core at most, one after the other:

```toml
[search]
share = 20
wait = "5s"
```

whoever waits longer than `wait` is told to try again. a search that takes too long looks only at the newest pages, and says so.
those who wait hold at most half of `connections` under `[http]`, so that people can read.

search has not been tried under heavy load yet. if it is in the way on your server, a smaller `share` gives it less of the
machine, and more of the searches on large sites then end at the newest pages. `share = 0` turns it off for everyone, and no page
leads to it then. a writer turns off their own.

each reader waits for one search at a time, so ink has to tell readers apart. caddy says who came to it in `X-Forwarded-For`, and ink
believes that only from this machine and from `proxy` under `[http]`. it holds an address while its reader waits, and writes none down.

behind cloudflare, every reader comes to caddy from cloudflare. if nobody can reach caddy around it, have caddy pass on whom
cloudflare names, in `/etc/caddy/Caddyfile`:

```
reverse_proxy {$UPSTREAM:127.0.0.1:8080} {
	header_up X-Forwarded-For {header.CF-Connecting-IP}
}
```

if people can reach caddy around it, leave this out. they could claim to be anyone.

## the log

`journalctl -u ink` shows it, and `-p warning` only what may need you. it has the address of whoever connects over ssh, and `prepare`
has the machine delete it after two weeks. the log of caddy says nothing about readers.
