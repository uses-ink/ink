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

## the log

`journalctl -u ink` shows it, and `-p warning` only what may need you. it has the address of whoever connects over ssh, and `prepare`
has the machine delete it after two weeks. the log of caddy says nothing about readers.
