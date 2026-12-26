# start

## who may have which name

when somebody signs up as `wren`, ink asks github.com for the keys of `wren`. if there is a person of that name there, only
they get it. ink sends nothing but the name.

to ask nobody, and give a free name to whoever is first, set this in `/etc/ink/ink.toml` before the first person signs up:

```toml
[github]
ask = false
```

## go

```sh
systemctl enable --now ink.service
systemctl restart caddy.service
ink-server check --config /etc/ink/ink.toml
```

`check` looks at the settings, the disk, dns and the certificate, and says what to do about each thing that is wrong. until you have
[a backup](../../care/backup/README.md) it says so.

## the first invite

```sh
ink-server invites add
```

it says what to send with the invite. use this one yourself: `ssh join@example.com`, then send a page.

```sh
echo '# hi' | ssh example.com hi.md
```

your site is at `https://<your name>.example.com`.
