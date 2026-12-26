# run it

## try it first

on any linux with podman, from the top of the repository:

```sh
podman build -f deploy/Containerfile -t ink .
podman run -d --name ink -p 127.0.0.1:2222:2222 -p 127.0.0.1:8080:8080 -v ink:/var/lib/ink \
  -e INK_DOMAIN=http://localhost:8080 -e INK_GITHUB_ASK=false ink
podman logs ink
```

the log ends with what to do next, and here that is `podman exec ink ink-server invites add`. you need no dns record: browsers
find `*.localhost` by themselves. to take it all away: `podman rm -f ink && podman volume rm ink`.

## for real

| way | good for |
|---|---|
| [a machine of its own](machine/README.md) | `ssh example.com` as it should be, backups and watching set up for you |
| [containers](container.md) | a machine that does other things too, or a host who likes containers |

ink reads what strangers send, in a process that can reach almost nothing. a hole in the kernel would still be a way out of it, so a
machine with nothing else on it is the safer of the two.

## if you change ink

the licence asks you to offer your source to whoever uses your server. put its address into `repository` in `Cargo.toml` before you build,
and *source* at the foot of the pages leads there.

## what both need

- **linux 5.19 or later**, with landlock and seccomp. ink tests both when it starts, and does not start without them.
- **1 GB of memory.** more memory means more sites built at once.
- **20 GB of disk or more.** one writer can fill about 2 GB if they use all they may, and most use a few megabytes.
- **a domain**, with two records that lead to the machine: `example.com` and `*.example.com`. if your dns goes through a proxy like
  cloudflare's, turn it off for both. it carries web pages and no ssh.
- **a certificate for both names.** a wildcard is proven with a dns record, so certbot needs a token for your zone.
