# watching

a machine that is down cannot tell you, so something else has to look. this uses two services with a free plan. any other that does the same
is fine.

## three things

- **the site and ssh**, from outside, every few minutes: [uptimerobot](https://uptimerobot.com) with
  `https://example.com/.well-known/health` and port 22 of `example.com`.
- **the backup.** [healthchecks.io](https://healthchecks.io) sends a mail when nobody calls an address in time. make a check that expects
  one a day, with a day of grace, and put its address as `PING_BACKUP` in `/etc/ink/backup.env`. each backup that went well calls it, and one
  that failed says so at once.
- **all else.** a second check there, for once an hour with an hour of grace:

  ```sh
  (umask 077; echo 'PING_CHECK=<its address>' > /etc/ink/watch.env)
  systemctl enable --now ink-check.timer
  systemctl start ink-check.service
  ```

  each hour it runs `ink-server health` and `ink-server check --strict`. when both are fine it calls the address, and when one is not, or
  has hung for five minutes, it says so at once. `journalctl -u ink-check` has what was found. a machine that is down calls nothing, and
  you hear of that too.

[in containers](../run/container.md) there is no timer for this: run `podman exec ink ink-server check --strict` from one of your own.

a `hint` in what `check` says raises no alarm: something you chose, like `build.confine`, or that needs nothing done. a backup that has
never worked is one, since `check` cannot know whether you want one. from the first that works, an old one is a warning.

## the certificate

`check` says whose certificate is shown and when it ends, whoever holds it: your machine, or a proxy before it. caddy renews with a third
of its life left, and certbot when the authority says, else then too. `check` warns once a third of that time has gone as well and the old
one is still shown: with 90 days, 20 days before the end. it trusts what browsers do and the authorities of this machine.

## see each of them fail

a mail that never came looks the same as a quiet day.

| do | a mail about |
|---|---|
| `systemctl stop ink.service` for ten minutes, then start it | the site and port 22 |
| `curl -fsS <PING_BACKUP>/fail`, then `systemctl start ink-backup.service` | the backup, and that it is well again |
| `systemctl edit --runtime ink-check.service`, add `[Service]` and `Environment=INK_DISK_SPARE=1000000GiB`, start it | the check |

after the last one, type `systemctl revert ink-check.service` and start it again.

## when too many read at once

ink answers 1000 readers at once (`connections` under `[http]`). past that, one from where most of them are is let go for whoever comes, and
readers from elsewhere notice nothing. a school behind one address does: it keeps about as many as everyone else.

`ink-server status` says when it was last so, and how many came from one address:

- a few of many: your site is popular. raise `connections`, if the machine has the memory.
- nearly all of them: one computer takes all it can get. ink keeps it to its part, and never writes down who reads. to see who it is while
  it goes on, and shut it out in your firewall:

  ```sh
  ss -Htn state established '( sport = :443 )' | awk '{print $4}' | sed 's/:[0-9]*$//' | sort | uniq -c | sort -n | tail -3
  ```

- all of them, always: ink does not know your proxy, and takes everybody for one reader. set `proxy` under `[http]`,
  [as here](../run/container.md).

## when the disk is full

ink takes nothing more from anyone while less than `spare` is free, and sites stay up. `check` warns before that: once what is free above
`spare` would not hold all that your writers may still send, or all that one of them may still fill. with the usual limits that is at
least 1.7 GiB before anything is refused, or 1 GiB when builds have a [volume](../run/machine/volume.md) of their own.

`ink-server writers` says who holds how much. give somebody [less room](../people/writers.md), or make the disk larger.
when only the [volume for builds](../run/machine/volume.md) is full, it is just new builds that wait.
