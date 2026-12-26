# an older day

## pick one

```sh
systemd-run --pipe --wait -p EnvironmentFile=/etc/ink/backup.env restic --no-cache snapshots --host whole
```

each has an id and a day. put the id in `/etc/ink/backup.env`:

```sh
RESTORE=<id>
```

then go on as in [a restore](README.md). ink must have nothing on the machine yet. on the machine you have, stop it and put its
folder aside first:

```sh
systemctl stop ink.service ink-backup.timer ink-expire.timer ink-parted.timer
mv /var/lib/ink /var/lib/ink.before
```

your settings are then those of that day too, and `/etc/ink/ink.toml.before` has the ones from now.

when all is well, take the `RESTORE` line out again, and delete `/var/lib/ink.before`.

if you only miss one page of somebody, ask them for it: they have the folder at home. or read it out of the backup, without touching the
server:

```sh
systemd-run --pipe --wait -p EnvironmentFile=/etc/ink/backup.env \
  restic --no-cache dump <id> /var/lib/ink/writers/wren/folder/hello.md > hello.md
```

## from the copy at home

when the bucket is gone too, copy the folder from home to the new machine, for example to `/var/cache/ink-copy`. then let
`/etc/ink/backup.env` have only these two lines, with the password of the copy:

```sh
RESTIC_REPOSITORY=/var/cache/ink-copy
RESTIC_PASSWORD=<of the copy>
```

`systemctl start ink-restore.service` takes it like any other. leave the backup timers off until you have
[a new bucket](../backup/bucket.md), then delete the copy from the machine.
