# a bucket

this uses cloudflare r2, where 10 GB cost nothing. any other s3 bucket works too, if objects in it can be locked.

## make it

give each server a bucket of its own: whoever has its token and password reads all that is in it. each backup says which domain it
is of, and a restore takes only those of its own.

the place of a bucket can never be changed. this one is in the eu:

```sh
npx wrangler r2 bucket create <bucket> --jurisdiction eu
```

then make a token that may read and write objects of this bucket and nothing else. on the machine, in a file only root can read:

```sh
(umask 077; cat > /etc/ink/backup.env)
```

type this, then ctrl-d:

```sh
RESTIC_REPOSITORY=s3:https://<account>.eu.r2.cloudflarestorage.com/<bucket>
RESTIC_PASSWORD=<something long>
AWS_ACCESS_KEY_ID=<of the token>
AWS_SECRET_ACCESS_KEY=<of the token>
AWS_DEFAULT_REGION=auto
PING_BACKUP=<an address that waits for the backup>
```

- **keep the password somewhere else too.** no backup can be read without it.
- `PING_BACKUP` comes from [watching](../watching.md). without it every backup counts as failed. if you want none, delete
  `/etc/systemd/system/ink-backup.service.d/ping.conf` and type `systemctl daemon-reload`.

## lock it

whoever breaks into your machine finds the token there, and could delete your backups with it. a lock keeps each file for 28 days.
at home, in `locks.json`:

```json
{"rules": [
  {"id": "data", "enabled": true, "prefix": "data/", "condition": {"type": "Age", "maxAgeSeconds": 2419200}},
  {"id": "keys", "enabled": true, "prefix": "keys/", "condition": {"type": "Age", "maxAgeSeconds": 2419200}},
  {"id": "snapshots", "enabled": true, "prefix": "snapshots/", "condition": {"type": "Age", "maxAgeSeconds": 2419200}},
  {"id": "config", "enabled": true, "prefix": "config", "condition": {"type": "Age", "maxAgeSeconds": 2419200}}
]}
```

```sh
npx wrangler r2 bucket lock set <bucket> --jurisdiction eu --file locks.json
```

`locks/` and `index/` stay open, because restic deletes files there all the time.

## start it

on the machine:

```sh
systemd-run --pipe --wait -p EnvironmentFile=/etc/ink/backup.env restic --no-cache init
systemctl enable --now ink-backup.timer ink-expire.timer ink-parted.timer
systemctl start ink-backup.service
systemd-run --pipe --wait -p EnvironmentFile=/etc/ink/backup.env restic --no-cache snapshots
```

the last one lists your first backup twice, as `ink` and as `whole`. `whole` is only there for a run that went well to its end.

now try the lock, at home. this has to be refused:

```sh
npx wrangler r2 object delete <bucket>/config --remote --jurisdiction eu
```

if it was not, correct the rules and run `restic init` again.

## on a disk instead

a folder on this machine is lost with the machine, so it only helps against your own mistakes. the backup has to own it, and its units
have to be allowed to write there:

```sh
install -d -o ink-backup -g ink-backup -m 700 /srv/restic
for unit in ink-backup ink-expire; do
  install -d /etc/systemd/system/$unit.service.d
  printf '[Service]\nReadWritePaths=/srv/restic\n' > /etc/systemd/system/$unit.service.d/repo.conf
done
systemctl daemon-reload
```

make the repository in it as that user, with `-p User=ink-backup` after `--wait` in the `init` line above.
