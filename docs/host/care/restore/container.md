# from a container

on the new machine, with `.env` and the certificate in place, and before the first `podman-compose up`:

```sh
podman volume create ink && podman volume import ink ink.tar
podman-compose up -d
```

the key of the server is in the volume, so writers notice nothing. what is different afterwards is the same as in
[a restore](README.md#what-is-different-afterwards).
