# the server

```
ssh (rsync, scp, sftp, git push, a pipe) -> the writer's folder -> a builder -> the site, in one file -> http
```

- **every way of sending ends in a folder.** nothing after that knows how a file came in.
- **builds run in processes of their own** (a `Hand` in the code), one writer each, with a limit on memory and time. linux keeps each one inside that writer's folder (landlock and
  seccomp). a hole in the markdown reader then costs one writer their site, and not everybody theirs.
- **a site is one file.** the builder adds what is new to it and then changes its first bytes, so a reader gets the old site or the new one.
- **there is no database.** each fact is a small json file in the server's folder. a backup is a copy, and you can read it with `cat`.

that folder has a number for its layout, in the file `layout`. if you change what a kept file holds or where it is, the number goes up and you write the
step that brings an old folder forward (`crates/server/src/layout/upgrade.rs`). it has to survive being killed at any point, and the tests do that to it. a server
refuses a folder with a newer number than it knows.
