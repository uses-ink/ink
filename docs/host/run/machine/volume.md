# a volume for builds

a build reads what a stranger sent. it is kept to a few folders, but one that was taken over could write there until the
disk is full, and then nobody can send anything. if you let in people you do not know, give those folders a volume of
their own. a full one stops builds and `git push`, and nothing else: sites stay up, and uploads, deletes and the backup go on.

among friends you can leave this out. `ink-server check` says which of the two you have.

on the machine, before ink starts for the first time or while it is stopped. sites that are there already are built again, and
are down until then:

```sh
sh ~<you>/ink/volume 20G
```

this takes 20 GB of the disk at once, in one file. if you have an empty disk or partition, name it instead of `20G`, like `/dev/sdb`. one
site may fill 500 MB and its pictures 250 more, and for a moment there are two of it. most fill a few megabytes.

after [a restore](../../care/restore/README.md) do it again: a restore wants an empty machine, so it comes first.

## when it is full

ink first deletes what builds left beside the sites, all of which it makes again. a build that finds no room even then is tried once
more a little later, and after that when its writer sends something. the log says `there is no more room for builds`.

`du -sh /var/lib/ink/scratch/builds/*` shows who holds most. you can stop ink, delete any
of it and start ink again: sites are built anew from what their writers sent.

if it is the same writer again and again, a build of theirs may have been taken over. it can keep the others from publishing until you
`ink-server writers close` that writer.

## by hand

`volume` makes an ext4 file system, puts it into `/etc/fstab` at `/var/lib/ink/scratch/builds`, and gives it to the user
`ink`. any file system will do, as long as it has a size of its own. a subvolume of btrfs or a dataset of zfs has none
until you give it a quota.
