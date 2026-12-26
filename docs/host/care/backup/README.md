# the backup

each night restic packs up what ink cannot make again, encrypts it, and sends it away. people trusted you with their
writing, so do this before the second person signs up.

1. [a bucket](bucket.md) that the server can fill and cannot empty.
2. [a second copy](copy.md) at home, which the server cannot reach at all.
3. [a restore](../restore/README.md) on another machine, once. until then you do not know that it works.

for ink in containers, there is [a file you copy yourself](container.md).

## what is in it

- every folder as it was sent, git repositories, names, keys, invites and counts.
- the key of the server itself. without it, every writer's ssh warns of an attack.
- your settings in `/etc/ink/ink.toml`, and caddy's files in `/etc/caddy/ink/`.
- caddy's account, for [domains of their own](../../domains/README.md).

not in it: finished sites and small pictures, which ink builds again, and what `undo` goes back to. nor the rest of `/etc/ink`: the
password of the backup, the token for dns and the certificate. keep the password somewhere else, and make the others anew.

## for how long

backups older than 30 days go once a month, so what somebody deleted is in there for about two months. that is what your
writers read in the docs. if you do it another way, tell them.

when somebody leaves, or you close or delete them, ink asks for a new backup, without them. it comes within ten minutes. to have it
at once, type `systemctl start ink-backup.service`, which says when it is done.

people write while a backup reads. what somebody sent, undid or left in that minute may be in it half, some files from before and some
from after. the next one has it whole.
