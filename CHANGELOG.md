# changelog

what changed, newest first.

## unreleased

a size says its unit, like `50MiB`: a settings file that says `folder = 250` is refused.

a picture or file is on the site once a page shows or links to it. at the first build after the update, a file that no page links to
is gone from its old address, and one that only a draft shows is under that draft's. the next report says how many. to keep one where
it was, name it in `_ink.toml`: `unlinked = ["cv.pdf"]`.

`ink-server check` has `--json` and `--strict`, and says when the certificate ends. a timer in `deploy/`, `ink-check`, takes the place
of `ink-room`, and `PING_CHECK` that of `PING_ROOM`.

ten names at most come by one invite of the host, whoever of them invites the others: `names` under `[join]` changes that. where more
came already, everybody stays, and their invites let nobody in. when writers hold all connections over ssh, the one with most of them
gives up the newest to whoever comes.

the first release will have:

- `ink`: build, check, preview and explain a folder of markdown, and import a blog that another program made.
- `ink-server`: publishing over ssh (pipes, scp, sftp, rsync, git push), sign-up with invites, a terminal screen over ssh, undo.
- pages without script: looks to pick from, math, feeds, tags, cards.

not tried yet:

- nobody has used `ink` on a mac or windows machine of their own. those programs are not signed.
- the programs for arm linux and for windows on arm are built on x86 machines, and nobody has run them.
