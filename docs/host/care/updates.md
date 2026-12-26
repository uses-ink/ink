# updates

read the [changelog](../../../CHANGELOG.md), then [build the new `ink-server`](../run/machine/install.md#build-the-server) and copy it to
the machine. first let it look at what is there, which changes nothing:

```sh
./ink-server check --config /etc/ink/ink.toml
```

then:

```sh
systemctl start ink-backup.service
install -b --suffix=.before -m 755 ink-server /usr/local/bin/
systemctl restart ink.service
journalctl -u ink -p warning --since -5min
```

uploads that take longer than ten seconds to finish are cut off, and are sent again by whoever sent them. ink then builds every site
again, and each stays up as it was until its turn.

## the way back

```sh
mv /usr/local/bin/ink-server.before /usr/local/bin/ink-server
systemctl restart ink.service
```

sometimes a new ink writes its files in a way the old one cannot read. `check` tells you before you install it, and then the way back is
the backup you just made, [as an older day](restore/older.md).

## in containers

in `deploy/`:

```sh
podman tag localhost/ink localhost/ink:before
podman-compose build && podman-compose down && podman-compose up -d
```

and back:

```sh
podman-compose down && INK_IMAGE=localhost/ink:before podman-compose up -d
```

## the machine

debian installs its updates by itself, and restarts at 04:30 when the kernel needs it. ink and everything else come up again without you. try
that once with `reboot`, while you are there.
