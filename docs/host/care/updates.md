# updates

read the [changelog](../../../CHANGELOG.md), then [build the new `ink-server`](../run/machine/install.md#build-the-server). on the
machine, take the old folder away (`rm -r ~<you>/ink`), and copy the new `deploy` folder there as the first time.

first let the new ink look at what is there, which changes nothing:

```sh
~<you>/ink/ink-server check
```

then back up, and run `prepare` with the same values as the first time, `READERS` too if you gave it. it writes the firewall anew, so if you have changed
the address in `/etc/nftables.conf`, give the new one. over ssh it refuses an `ADMIN_FROM` without the address you are connected from.
behind `sudo` it cannot see that address, and says so.

```sh
systemctl start ink-backup.service &&
  DOMAIN=example.com ADMIN_PORT=2200 ADMIN_FROM=<your address>/32 sh ~<you>/ink/prepare
```

it ends with `ready`, and keeps the ink that was there as `/usr/local/bin/ink-server.before`. that backup is the last one of the
old ink, so write down its id for the way back:

```sh
systemd-run --pipe --wait -p EnvironmentFile=/etc/ink/backup.env restic --no-cache snapshots --host whole --latest 1
```

### what it replaces

- `/usr/local/bin/ink-server` and `/usr/local/sbin/ink-restore`
- `ink*.service` and `ink*.timer` in `/etc/systemd/system/`
- `ink-backup.service.d/ping.conf` there, which it takes away when `backup.env` has no `PING_BACKUP`
- `caddy.service.d/ink.conf` there
- `systemd-time-wait-sync.service.d/ink.conf` there
- `/etc/caddy/Caddyfile`
- `/etc/letsencrypt/renewal-hooks/deploy/ink`
- `/etc/nftables.conf`
- `/etc/sysctl.d/60-ink.conf`
- `/etc/systemd/journald.conf.d/ink.conf`
- `/etc/apt/apt.conf.d/52ink`
- `/etc/ink/server.env`, the domain your backups are marked with

a file you had changed stays beside the new one as `.before`, and `prepare` names it. put your change into the new one. a second
change to the same file takes the place of that `.before`. what you added with `systemctl edit` is not touched, nor are your settings.

### then

with [domains of their own](../domains/on.md), copy the two files for caddy again, unless you changed yours. then:

```sh
systemctl restart ink.service caddy.service
```

that goes well even when ink does not start. so ask it, a few seconds later, and read what it warned of:

```sh
ink-server health
journalctl -u ink -p warning --since -5min
```

uploads that take longer than ten seconds to finish are cut off, and are sent again by whoever sent them. ink then builds every site
again, and each stays up as it was until its turn.

## the way back

```sh
mv /usr/local/bin/ink-server.before /usr/local/bin/ink-server
systemctl restart ink.service
ink-server health
```

if the old ink stops at a setting it does not know, `journalctl -u ink` names it. take it out of `/etc/ink/ink.toml` and start
again.

sometimes a new ink writes its files in a way the old one cannot read. `check` tells you before you install it. then put the old
`ink-server` back as above, but do not start it: bring back the backup from before the update, [as an older day](restore/older.md),
with the id you wrote down. the newest backup may be of the new ink already. what was sent since that backup is lost on the way, and
so are writers who signed up since, so tell them.

## in containers

make [a backup](backup/container.md) first. then in `deploy/`, keep the image you have, once. a second time would keep the new one in
its place.

```sh
podman tag localhost/ink localhost/ink:before
```

then:

```sh
podman-compose build && podman-compose down && podman-compose up -d
podman exec ink ink-server health
```

and back:

```sh
podman-compose down && IMAGE=localhost/ink:before podman-compose up -d
```

a setting in `.env` that the old ink does not know has to go first. if the old ink cannot read what the new one wrote,
`podman volume rm ink` after the `down`, and [put back](restore/container.md) the file you made before the update.

## the machine

debian installs its updates by itself, and restarts at 04:30 when the kernel needs it. ink and everything else come up again without you. try
that once with `reboot`, while you are there.
