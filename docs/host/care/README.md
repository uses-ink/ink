# look after it

- [the backup](backup/README.md): each night, to somewhere else.
- [a restore](restore/README.md): on a new machine, from an older day, or after somebody was in yours.
- [updates](updates.md), and the way back.
- [watching](watching.md): be told before your writers tell you.

## what to look at

| command | what it tells you |
|---|---|
| `ink-server check --config /etc/ink/ink.toml` | what is wrong, and what to do. with `--offline` it asks nothing over the network |
| `ink-server status` | writers, room, builds, the last backup. `--json` for programs |
| `ink-server health` | whether the server answers. from outside: `https://example.com/.well-known/health` |
| `journalctl -u ink -p warning` | what may need you |
| `journalctl -u ink -g 'visit{id=7 '` | all of one connection, and the builds of what it sent |

in containers it is `podman exec ink ink-server ...` and `podman logs ink`. from another container than its own, `status` and `check`
say that no server runs.
