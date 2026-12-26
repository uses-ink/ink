# traps in linux

- landlock allows an inode, not a path. a builder that waits cannot read a folder that was put in place of its own.
- btrfs shows another device in `/proc/locks` than `stat` does for the same file. match a lock by its inode.
- a server thread overflows its stack in a folder about 2000 deep, and that ends the whole process. `Inbox::DEEPEST` is there for that.
- `perf --call-graph dwarf` lost the stack of nine samples in ten. build with `-Cforce-frame-pointers=yes` and record with `-g`.
- `systemd-run -p MemoryMax=8G` does not hold a rootless container, which has a cgroup of its own. pass `--memory` to podman.
- a container that tries the backup units needs `--cap-add DAC_READ_SEARCH`.
- mimalloc, tried in static builds, failed every push: it takes memory in large blocks, more than a push's limit of 32 MiB. try an allocator against the
  server's tests built with it.
- a system without `/tmp` (an image from scratch) cannot run `ink-server`: the builder is proved in a folder there.
