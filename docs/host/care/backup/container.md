# from a container

all of ink is in the volume `ink`. this packs it into one file. ink stops for that moment, because what somebody is
sending just then could end up in the file by half:

```sh
podman stop ink && podman volume export ink -o ink.tar
podman start ink && podman exec ink touch /var/lib/ink/backed-up
```

the `touch` is how `check` knows that it was done.

- **the file is not encrypted.** it has the key of your server and everything people sent, drafts too. encrypt it before you put
  it anywhere else.
- run it each night, and once more right after you close or delete someone, or a restore brings them back.
- delete files older than a month. your writers read in the docs that what they delete is gone after about two months.
- caddy's account is not in it. caddy makes itself a new one, which only matters if a caa record names the old one.
- keep the certificate and `.env` as well. they are in `deploy/`.

[how to put it back](../restore/container.md).
