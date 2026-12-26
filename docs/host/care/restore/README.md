# a restore

- the machine is gone: read on.
- [an older day](older.md), when the last backup is the problem, or the copy at home is all you have.
- [somebody was in your machine](stolen.md), or may have its key.
- [from a container](container.md).

## on a new machine

[install](../../run/machine/install.md), [free port 22](../../run/machine/ssh.md) and [get a certificate](../../run/machine/certificate.md)
as the first time. **do not start ink yet**: a new server makes a new key of its own, and every writer's ssh would warn of an attack.

give `prepare` the same `DOMAIN` as before: the restore takes only backups of that domain. write `/etc/ink/backup.env` as it was.
the restore brings back your settings, with [domains of their own](../../domains/README.md)
on or off as they were, and keeps the settings `prepare` wrote as `/etc/ink/ink.toml.before`. then:

```sh
systemctl start ink-restore.service &&
  systemctl enable --now ink.service ink-backup.timer ink-expire.timer ink-parted.timer &&
  systemctl restart caddy.service
```

if the repository is a folder on this machine, do [its steps](../backup/bucket.md#on-a-disk-instead) before the timers.

the restore only works where `ink` has nothing yet, and you can run it again if it failed. `journalctl -u ink-restore` says which day
it is from. when the last backup did not go
well to its end, it stops and names the last one that did.

if builds had [a volume of their own](../../run/machine/volume.md), stop ink and make it again now.

look at a site before you change dns. `ink-server writers` lists everyone, and this shows one page of `wren`:

```sh
curl -fsS -H 'Host: wren.example.com' http://127.0.0.1:8080/
```

then point your two records at the new address.

## what is different afterwards

- everything since that backup is missing: pages, but also who signed up and which keys were added. those people need an
  invite or [their key](../../people/writers.md) again.
- a page its writer deleted after that backup is back. tell them.
- so is a writer who left, or whom you closed, if no backup came after that. `writers close` and `writers delete` end it.
- `undo` starts empty.
- certificates for [domains of their own](../../domains/README.md) are ordered again at the first visit, which takes some seconds.

## try it once

do all of this on a second machine for an hour, without dns. leave `ink-backup.timer` and `ink-expire.timer` out of the command,
and turn off the third with `systemctl disable --now ink-parted.timer`: they would write into the same bucket. leave out
`PING_BACKUP`.
