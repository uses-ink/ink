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
out of it.

ports 22, 80 and 443 need root. without it, set `SSH_PORT`, `HTTP_PORT` and `HTTPS_PORT` in `.env`.

- rootless podman may show ink the same address for every visitor. look at `podman logs ink`, and if so raise
  `INK_SSH_ADDRESS_CONNECTIONS` (20) and `INK_SSH_ADDRESS_ARRIVALS` (120/m).
- the volume has to be on a disk of the machine. ink renames, links and locks files, and many network disks cannot do that.
- on kubernetes set `enableServiceLinks: false`. a service called `ink` adds variables that begin with `INK_`, and ink stops at settings
  it does not know.

## a proxy you have already

start ink alone and let your proxy pass on all of `example.com` and `*.example.com`, with the `Host` it was asked for:

```sh
podman run -d --name ink --restart unless-stopped -p 22:2222 -p 127.0.0.1:8080:8080 -v ink:/var/lib/ink \
  -e INK_DOMAIN=https://example.com -e INK_SSH_PORT=22 ink
```

in a caddyfile that is:

```
example.com, *.example.com {
	tls /path/to/fullchain.pem /path/to/privkey.pem
	reverse_proxy 127.0.0.1:8080
}
```

[domains of their own](../domains/README.md) do not work in containers.
