# install

## build the server

a small machine takes long to build it, so do this on another one, from the top of the repository:

```sh
podman build -f deploy/Containerfile -t ink .
podman run --rm --entrypoint cat ink /usr/local/bin/ink-server > ink-server
chmod +x ink-server
```

then copy the folder `deploy` to the machine, with `ink-server` in it:

```sh
cp ink-server deploy/
scp -r deploy <you>@<address>:ink
```

## prepare the machine

on the machine:

```sh
DOMAIN=example.com ADMIN_PORT=2200 ADMIN_FROM=<your address>/32 sh ~<you>/ink/prepare
```

`~<you>` is your folder on the machine, where the copy went. `ADMIN_PORT` is where your own ssh will listen, and `ADMIN_FROM` says from which addresses. the script ends with `ready`. what it
does:

- installs caddy, restic, certbot and nftables.
- makes two users, `ink` and `ink-backup`. what runs as `ink` cannot read the password of the backup.
- puts the units, the caddyfile and a firewall in place, and writes `/etc/ink/ink.toml`.
- turns on a timer that starts a backup within ten minutes after somebody is closed, deleted or leaves. without
  `/etc/ink/backup.env`, which [the backup](../../care/backup/README.md) has you write, it does nothing.
- lets one address have 200 connections to caddy at once, so nobody fills the memory of the kernel alone. that is enough for a school. if you
  need more, or a cdn stands before your server and all readers come from its addresses, put `READERS=2000` before `sh`.
- lets connections use a quarter of the memory, which is more than debian gives them on a small machine.
- keeps logs for two weeks, installs updates by itself, and restarts the machine at 04:30 when an update needs it.
- adds 1 GB of swap.
- has ink wait for the clock to be set when the machine starts, for a minute and a half at most, or three minutes with chrony.

it replaces `/etc/caddy/Caddyfile` and `/etc/nftables.conf`, and keeps the ones that were there as `.before`. over ssh it refuses an
`ADMIN_FROM` without the address you are connected from. it starts neither ink nor the firewall, because port 22 is still
yours. you can run it again, which is also how [an update](../../care/updates.md) goes: your settings stay as they are, but give
`READERS` again if you had one. to take back the memory it gives connections, delete `/etc/sysctl.d/60-ink.conf` and restart the machine.
