# deploy

what it takes to run ink. how to use it is in [running ink yourself](../docs/host/README.md).

| | |
|---|---|
| `Containerfile`, `compose.yaml` | ink, and ink with caddy, [in containers](../docs/host/run/container.md) |
| `prepare` | makes a debian 13 machine ready, [as here](../docs/host/run/machine/README.md) |
| `volume` | gives builds [a volume of their own](../docs/host/run/machine/volume.md) |
| `ink.service`, `clock.conf`, `Caddyfile`, `caddy.conf`, `certificate`, `journal.conf` | the server, what it waits for, what stands before it, and its log |
| `ink-backup.*`, `ink-expire.*`, `ink-parted.*`, `ping.conf` | [the backup](../docs/host/care/backup/README.md) each night, and when somebody is gone |
| `ink-copy.*` | [the second copy](../docs/host/care/backup/copy.md), for a computer at home |
| `restore`, `ink-restore.service` | [the way back](../docs/host/care/restore/README.md) |
| `ink-check.*` | a word [when anything is wrong](../docs/host/care/watching.md) |
| `domains.*` | [domains of writers' own](../docs/host/domains/README.md) |
| `box/` | rehearsals of all this in podman: `box/worst <ink-server>` runs an update, then loses the disk, the bucket and the key, `box/clients` sends with the programs people use, `box/full` fills the volume of builds, and `box/crowd` reads on while one computer takes all the room it can. Without podman, `sudo box/cut <ink-server>` cuts the power after each thing a writer is told is done, on ext4 and btrfs, on disks that are files of its own |
