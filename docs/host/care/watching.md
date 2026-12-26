# watching

a machine that is down cannot tell you, so something else has to look. this uses two services with a free plan. any other that does the same
is fine.

## three things

- **the site and ssh**, from outside, every few minutes: [uptimerobot](https://uptimerobot.com) with
  `https://example.com/.well-known/health` and port 22 of `example.com`.
- **the backup.** [healthchecks.io](https://healthchecks.io) sends a mail when nobody calls an address in time. make a check that expects
  one a day, with a day of grace, and put its address as `PING_BACKUP` in `/etc/ink/backup.env`. each backup that went well calls it, and one
  that failed says so at once.
- **the disk.** a second check there, for once an hour with an hour of grace:

  ```sh
  (umask 077; echo 'PING_ROOM=<its address>' > /etc/ink/watch.env)
  systemctl enable --now ink-room.timer
  systemctl start ink-room.service
  ```

  it says that something is wrong once the disk is 80% full.

## see each of them fail

a mail that never came looks the same as a quiet day.

| do | a mail about |
|---|---|
| `systemctl stop ink.service` for ten minutes, then start it | the site and port 22 |
| `curl -fsS <PING_BACKUP>/fail`, then `systemctl start ink-backup.service` | the backup, and that it is well again |
| `systemctl edit --runtime ink-room.service`, add `[Service]` and `Environment=FULL=0`, start it | the disk |

after the last one, type `systemctl revert ink-room.service` and start it again.

## when the disk is full

ink takes nothing more from anyone while less than `spare` is free, and sites stay up. `ink-server writers` says who holds how much. give
somebody [less room](../people/writers.md), or make the disk larger.
