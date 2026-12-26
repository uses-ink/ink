# look after it

- [the backup](backup/README.md): each night, to somewhere else.
- [a restore](restore/README.md): on a new machine, from an older day, or after somebody was in yours.
- [updates](updates.md), and the way back.
- [watching](watching.md): be told before your writers tell you.

## what to look at

| command | what it tells you |
|---|---|
| `ink-server check` | what is wrong, and what to do. with `--offline` it asks nothing over the network. it ends with 1 when something is wrong, with `--strict` on a warning too, and with 2 to 4 when it could not look ([below](#for-a-program)) |
| `ink-server status` | writers, room, builds, the last backup. `--json` for programs |
| `ink-server health` | whether the server answers. from outside: `https://example.com/.well-known/health` |
| `cat /var/lib/ink/host.log` | what was done with `ink-server` commands: who was closed, let in, given room or written out, and when. it does not say by whom. see below |
| `journalctl -u ink -p warning` | what may need you |
| `journalctl -u ink -g 'visit{id=7 '` | all of one connection, and the builds of what it sent |

in containers it is `podman exec ink ink-server ...`, `podman exec ink cat /var/lib/ink/host.log` and `podman logs ink`. from another
container than its own, `status` and `check` say that no server runs.

## what was done

`host.log` keeps the names of writers, of deleted ones too: the name stays taken anyway. to take a writer's lines out while nobody runs
a command, open it in an editor, or as the user ink runs as, `sed -i '/ wren\( \|$\)/d' /var/lib/ink/host.log`. nothing rotates it:
the longest of the usual lines, a key added, is 94 bytes, so ten of those a day for a year are 343 kB.

## for a program

`check --json` says the same rows as one object, `found`, a list in which each has:

| field | |
|---|---|
| `subject` | what it is about: `disk`, `backup`, `certificate`, and so on |
| `name` | which finding of that subject: `never`, `stale`, `unrenewed`. it stays when the words change |
| `verdict` | `ok`, `unknown`, `hint`, `warn` or `wrong`. a `hint` is worth knowing and nothing you have to do: it never makes `check` fail, and `unknown` neither |
| `says` | the words of the row |
| `fix` | what to do, or `null` |
| `ends` | on a `certificate`, its last day. else `null` |

`check` ends with 0, or with 1 for what it found. when it cannot look at all it says why on stderr and ends with 2 (what you typed or
set), 3 (this machine), 4 (a fault in ink), or 1 as well when a writer's folder cannot be read.
the object is written once, at the end, so then `--json` prints nothing.
