# security

ink takes folders from people it does not know and shows them to everybody. this page says what it protects, and which code does it. if you change one of those places,
change this page too, and add a test that fails without your change.

to report a hole, see [SECURITY.md](../../SECURITY.md).

## who may be hostile

| who | has | may want |
|---|---|---|
| a writer | a folder: names, markdown, settings, css, pictures | script on a page, files of others, a crash, work without end |
| a stranger | the ssh port | an account, someone's folder, the server's time |
| a web page | the browser of someone who runs `ink serve` | to read their preview |
| a neighbour | the same network as someone who runs `ink serve --lan` | to read their preview and drafts |

## what a page can hold

| what holds | where |
|---|---|
| no script. the tree of a page has no raw html, every value is escaped, svg is written again without its script. the `script-src 'none'` header is there in case all that fails | `Doc`, unspliced, `svg-hush`, `Headers`, and the law `Inert` in every case |
| links only lead to safe schemes, read as a browser reads them | the `url` crate, unspliced |
| pictures do not tell where, when or by whom they were taken. for each format there is a list of the parts that are kept, and a format ink cannot clean is left out | `crates/site`, fuzz target `media` |
| a formula cannot run for ever: nesting has a limit, and no command defines another | `crates/math`, fuzz target `math` |

## files

| what holds | where |
|---|---|
| of a repository's git config `ink check` and `ink serve` read the one file and nothing it includes, and only when it is a file, not a link, of at most 1 MiB | `crates/cli/src/publish/remote.rs` |
| nothing outside the folder is read. files are opened from the folder's own handle, and symbolic links are refused | `cap-std` in `crates/disk` |
| nothing outside the output is written or deleted | `Path` has no `..`, and ink only replaces what it wrote itself |
| a writer reaches their own folder and no other, whichever way they send | `Inbox` |
| an upload has an end: files and bytes are counted before they are written, and some of the disk is kept free for builds | `Room`, `Pace`, `Lane` |

## private keys

a file that holds a private key is not published, whatever it is called (`ink.file.key`, `crates/site/src/assemble/found/key.rs`). the file stays in the folder. this is a help and
not a promise: a key that was ever sent is best made anew.

a key is told by its two lines with nothing but base64 between them, whatever kind it is; where the last line is missing, or something stands on every line, by how a known kind
begins. the table in `key/tests` has every way that was tried. what ink does not find:

- a key inside something compressed: a pdf's streams, an epub, a zip, a compressed comment of a picture;
- a picture of a key;
- a key whose first line is missing, or whose letters are spelled out apart;
- a key without its last line of a kind ink does not know, and a short one wrapped narrower than 36 letters a line with something on every line;
- utf-16 without a byte order mark, unless the file starts with two letters of latin;
- base64 of a key that was put in base64 twice.

## getting in

| what holds | where |
|---|---|
| only a key that is known can write. anyone else may sign up, and is told how | `Keys` |
| nobody gets in without an invite or takes another's name. guesses have a rate for each address | `Door` |
| nobody comes in with a forged signature: RSA keys sign with SHA-2 here, and SHA-1 is refused | `Shown` |
| a second computer gets in only when both sides said so | `Pairs` |
| a phone or a job gets in by a one-time word from `keys add`, which is a secret: its first sign-in makes that key the writer's, with all they can do. it lasts as long as `join.time` (10 minutes), is kept in memory only, by its hash, and each try of one counts against the rate by address | `Door::redeem`, `Passes` |
| a key that was removed is out, also on a connection that is open: before each change ink asks whether it is still theirs, with the folder or the writer locked. so what it had half sent does not come in, no branch moves, and it cannot delete the site by leaving. a change that was let in some microseconds before the removal is done. what came in whole before it stays, and the site is built from it | `Inbox`, `Still`, `Writers` |
| the connection of a removed key ends at once, or within a second when the host removed it with a command | `Stay` |
| the server's own key is made on the first run, and only the server's user can read it | `Keys` |
| nobody takes every seat: connections are counted in all and by address, and an ipv6 /64 is one address. when all are taken, the most crowded address or network gives one up for whoever comes, unless it has shown a key | `Crowd` |
| a reader who takes nothing of what is sent loses the connection after `http.silence`, and past `http.connections` answers at once, the most crowded address or network gives one up. who reads is told by the connection, or by the proxy the host named | `Readers`, `Seated`, `Proxy` |
| names and texts of strangers cannot steer a terminal, except the names of settings and front matter in what `ink import` says it left behind (and one more under *known, and accepted*) | `Visible` |
| no other web page can read the preview of `ink serve`. it answers to `localhost` only, by the `Host` header, no answer may be embedded elsewhere (`Cross-Origin-Resource-Policy`), and its own addresses also look at `Sec-Fetch-Site`. other users of the same computer can read all of it | `crates/cli/src/command/serve.rs` |
| `ink serve --lan` listens beside `localhost` on one private or link-local address. a request ink can read that brings no key gets the same empty 404, whatever it asks; one that is no request it can read gets hyper's own bare 400, 414 or 431, which says nothing of the site. the key is new at each start. connections are at most 512, and at most half of the files ink may open; a request's head has at most 16 KiB and 30 s | `crates/cli/src/command/serve/lan.rs`, `seats.rs`, `networks.rs` |

## builds

a build reads what a stranger wrote, so it runs as if it had been taken over already. it has a process of its own, with a limit on memory and time.

- **landlock** leaves it one writer's folder to read, and their site and cache to change.
- **seccomp** takes away what a build has no need of: starting programs, opening sockets, signalling others, raising its own limits, taking memory that
  its limit does not count.
- **what it says** has limits too. no more pictures wait than there are files, a post is due at a quarter of an hour, and a site whose list changes more
  often than builds may change it is served as it was before.
- **one that hangs** takes one turn until its time is up. the posts of others that are due then do not wait for it.
- **what it leaves behind** can be anything it may write: folders nested without end, or shut to their owner. `raze` deletes them all the same, so a host can
  always take a site down.

pictures are shrunk and git pushes are read the same way. the server tries this out when it starts, and does not run if it fails. a host whose kernel is too old (before 5.19) can ask for less with `build.confine`, and
the log warns of it. rsync is read in the server itself, so what a client says there is counted as it comes in (`crates/rsync/tests/hostile.rs`).

## domains of a writer's own

off unless the host turns it on. a bare name (`example.com` alone) has a switch of its own, `domains.bare`, off too.

- a name under another is served only while its cname leads to the writer's handle. a handle is never given to a second person, so an old record cannot lead to a
  stranger.
- a bare name has no cname. it is served only while a txt record at `_ink.` names the writer's site and every address it has is one of that site's. if two records
  name two writers, the one who is served stays, and otherwise neither is.
- the `www` name beside a bare one, or the bare one beside it, redirects to the name the writer added, while its own records hold.
- ink's own names, and names that read like them, are refused. a name like `xn--...` is shown in both spellings.
- caddy asks ink before it orders a certificate. ink says yes only for a name it serves or redirects, spelled exactly as it keeps it. there is a limit for each week.
- a name that leads elsewhere, or is gone, is served no more after `domains.patience` (3 hours). one whose record names another writer stops at the next look.
  after a restart a domain is answered for only once it was looked at again.
  until then its page says to come back and caddy gets a no. handles and ssh wait for none of this.
- when dns gives no answer, or takes more than ten seconds, nothing changes.
- ink never connects to an address it was given.
- your caa record on `*.` your domain covers every name with a cname. it does not reach a bare name, so its writer is shown a caa record of their own when
  `domains.account` is set. if they skip it, whoever gets an old address of yours could get a certificate for their name.
- the host can take a name away (`ink-server domains remove`), or block it with all under it (`ink-server domains block`). the writer is told.
- switching `domains.bare` or domains as a whole off stops those names at the next start, whatever was proven of them. switched on, each is proven anew.

## known, and accepted

- anyone who has a public key can ask an ssh server whether that key has an account there, and ink answers as every ssh server does: `ssh` needs the
  answer to pick a key. it does not say whose it is.
- a page may show a picture from any https address, which tells that site who reads. a writer may link anywhere.
- a writer's css can make their own site look like anything. it cannot run, and all it can fetch from elsewhere is a picture over https.
- a build that was taken over can fill what it writes to until its time is up. with [a volume for builds](../host/run/machine/volume.md) that is the volume, and nobody's site is built until there is room; without one it is the disk, and nobody can send.
- it can also write anything to the terminal of its own writer, since the server passes on the report as the build drew it.
- it can see whether a path exists, how large a file is and which processes run, since linux hides none of that. so it can find out who writes here, but
  not read what they wrote.
- after its answer it may go on working for `build.ready.time`.
- it can have itself built again by naming a post that is due soon, at most once each quarter of an hour. all builds of a site together stay within
  `writer.builds`.
- it can have pictures made smaller for `build.pictures.time` after each of those. that gives way to everything else the machine does.
- it also runs on the server's own kernel. a hole in a system call it may use is a way out, so please run nothing on that machine but what `deploy/` puts there. that includes caddy with the certificate's key, and the backup with its password.
- somebody with thousands of addresses all over the internet can take most seats, one from each. only `http.silence`, `ssh.greeting` and your firewall help then.
- caddy and the kernel keep a quarter of a megabyte for each reader who takes nothing. the firewall of `deploy/prepare` lets one address have 200 connections; without it (containers), one address can slow down uploads and large files on a small machine.
- other users of the same computer can read all of what `ink serve` shows.
- `ink serve --lan` is plain http: who watches the network sees the key and the pages. the key stays in the history of the browser that opened it, and a browser sends its cookie to every web server on the same address, whatever the port. a stranger on the network can keep a phone out for as long as they like by holding all connections: ink gives no address a share of its own. the computer's own preview is not held up.
- `ink check` and `ink serve` go where `.git` leads, as git does for a worktree: a link, or a `gitdir:` or `commondir` in a repository someone else made, can lead to the git config of another folder. they take the address of the remote `ink` from there and nothing else.
- whoever can write to the cache can put wrong pictures in it. on the server that is the builder of that one writer.

if you think one of these should not be accepted, open an issue.

## dependencies

ink's own crates forbid `unsafe`. `cargo xtask audit` looks up known holes, licences and sources of the others.
