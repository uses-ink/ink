# containers

ink and caddy in two containers, with podman and podman-compose. put the certificate for `example.com` and `*.example.com` in
`deploy/tls/` as `fullchain.pem` and `privkey.pem`. then, in `deploy/`:

```sh
echo "DOMAIN=example.com" > .env
podman-compose up -d --build
podman exec ink ink-server check
podman exec ink ink-server invites add
```

every command of `ink-server` in this guide works like that, with `podman exec ink` before it.

## ports and settings

any setting goes in `.env` too, [under its `INK_` name](../settings/README.md). all of that file reaches the server, so keep passwords
out of it. a variable your shell has already, like `IMAGE` or `MEMORY`, wins over the one in the file.

ports 22, 80 and 443 need root. without it, set `SSH_PORT`, `HTTP_PORT` and `HTTPS_PORT` in `.env`.

- rootless podman may show ink the same address for every visitor. look at `podman logs ink`, and if so raise
  `INK_SSH_ADDRESS_CONNECTIONS` (20) and `INK_SSH_ADDRESS_ARRIVALS` (120/m).
- the volume has to be on a disk of the machine. ink renames, links and locks files, and many network disks cannot do that.
- builds can fill the disk of everything else. if you let in people you do not know, mount
  [a volume with a size of its own](machine/volume.md) at `/var/lib/ink/scratch/builds`, and give it to user 1000 of the container:
  `podman unshare chown 1000:1000 <where it is>`, then one more line under `volumes` of `ink` in `compose.yaml`,
  `- <where it is>:/var/lib/ink/scratch/builds`.
- on kubernetes set `enableServiceLinks: false`. a service called `ink` adds variables that begin with `INK_`, and ink stops at settings
  it does not know.
- a container takes the clock of its host: see that something sets that one.

## what a machine of its own has more

on [a machine of its own](machine/README.md) the firewall lets one address have 200 connections to caddy. containers have no such limit, and
what podman and docker pass on does not go through that firewall. ink goes on answering others, but on a small machine (2 GB) uploads and
large files stand still while somebody holds about 800 connections and reads nothing. if that happens, `ink-server status` says so, and
[watching](../care/watching.md) how to find who it is.

## a proxy you have already

start ink alone and let your proxy pass on all of `example.com` and `*.example.com`, with the `Host` it was asked for:

```sh
podman run -d --name ink --restart unless-stopped -p 22:2222 -p 127.0.0.1:8080:8080 -v ink:/var/lib/ink \
  -e INK_DOMAIN=https://example.com -e INK_SSH_PORT=22 -e INK_HTTP_PROXY=0.0.0.0/0 ink
```

`INK_HTTP_PROXY` is where your proxy connects from. ink believes only that one when it says who reads (`X-Forwarded-For`), and needs it to
share out its connections. any address does here, since 8080 is open to this machine alone. if others can reach that port, name the proxy's
own address.

your proxy has to write `X-Forwarded-For` itself and drop what a visitor sent, or anyone can say they are someone else. caddy does. nginx
needs `proxy_set_header X-Forwarded-For $remote_addr;`.

in a caddyfile that is:

```
example.com, *.example.com {
	tls /path/to/fullchain.pem /path/to/privkey.pem
	reverse_proxy 127.0.0.1:8080
}
```

[domains of their own](../domains/README.md) do not work in containers.
