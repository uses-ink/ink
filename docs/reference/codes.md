# Codes

Every diagnostic and error code, what it means. The messages live on `Problem` and each
`Error`, the help beside them; this table is the index, checked both ways: notes by a test of `model`, error
codes by `cargo xtask check`. `ink explain <code>` says the rest about a note, with a folder that gets it and one
that does not, from `crates/model/codes/`, which the harness builds. An error brings its help along.

## Notes on one file (the build goes on)

| Code | Severity | Means |
|---|---|---|
| `ink.file.big` | warning | a file larger than the host allows; skipped |
| `ink.file.link` | note | a symbolic link; not followed |
| `ink.file.name` | warning | a name that is not UTF-8, or holds a backslash or a control character; skipped |
| `ink.file.text` | warning | a text file whose bytes are not UTF-8; skipped |
| `ink.file.twice` | warning | a second file of one meaning: a readme, footer, style or settings file beside another, or a name that differs only in how accents are stored; skipped |
| `ink.file.root` | warning | a footer, 404 page or style sheet in a folder, where it does nothing: only the top of the folder has these |
| `ink.file.page` | warning | a `.txt` file that no page links to, named as a page before `.txt` or on a site with no page: it is no page |
| `ink.file.kind` | warning | a file ink has no use for; skipped |
| `ink.file.near` | warning | a file at the top whose name is one slip from that of a file ink reads, which is not there |
| `ink.file.unlinked` | note | a picture or file that no page shows or links to, so it is not on the site |
| `ink.file.drafts` | note | a picture or file that several drafts show, so it is on the site once under each |
| `ink.file.gone` | warning | a picture or file that was on the site until now; no page shows or links to it any more, or only a draft does |
| `ink.file.key` | warning | a file or a post that holds a private key (PEM, also in base64, SSH2, PuTTY, age, WireGuard), whatever its name: both its lines with nothing but base64 between, or else the mark and a start that a key of that kind has; skipped, and said again at the end of the report |
| `ink.text.token` | warning | what looks like an access token (GitHub, GitLab, npm, AWS, Slack, Stripe) in a text, told by its fixed mark and length, and more strongly where its checksum is right; it stays on the site, as a made-up one in an example may |
| `ink.file.deep` | warning | a file nested deeper than the host allows; skipped |
| `ink.name.empty` | warning | a name with no letters or digits, which makes no address; left out |
| `ink.name.date` | warning | a name that starts like a date but is not one, or has its year last; a page, not a post |
| `ink.name.long` | warning | a name too long for its address; left out |
| `ink.date.updated` | warning | `updated` says a day before the post came out, or one still to come; it is not shown |
| `ink.front.unused` | warning | a front matter key that does nothing in this kind of file |
| `ink.front.big` | warning | more front matter or settings than the host reads; the file is left out, since it may be a draft |
| `ink.front.open` | warning | front matter that is never closed, or opens as other programs have it (`---yaml`, JSON); the file is left out, since it may be a draft |
| `ink.front.syntax` | warning | front matter that does not parse; the file is left out, since it may be a draft |
| `ink.front.unknown` | warning | a front matter key ink does not know |
| `ink.front.value` | warning | a front matter value of the wrong kind; it counts as not given, but a wrong `draft` keeps the file off the site, as do `Draft: true` and `published: false` |
| `ink.settings.unknown` | warning | a settings key ink does not know |
| `ink.settings.unused` | warning | settings in a folder that is no section |
| `ink.settings.idle` | warning | a key that does nothing in this settings file: it is for the root one, or for front matter |
| `ink.settings.value` | warning | a setting of the wrong kind; it counts as not given |
| `ink.settings.unlinked` | warning | a name under `unlinked` that finds nothing to put on the site, or a folder that opens nothing while ink cannot look into something that may be a draft |
| `ink.settings.syntax` | warning | a section's settings file that does not parse; it counts as empty |
| `ink.md.html` | note | HTML in markdown that is no mark of words, as `<sub>` and `<b>` are; left out, with one note for each tag of a file |
| `ink.md.foreign` | warning | a mark of Obsidian, Hugo or Jekyll, `**` that markdown takes for no bold, a heading's `{#name}`, or a callout with a title; shown as written |
| `ink.md.spaced` | warning | a link or picture to a name with spaces and no `<` and `>` around it; shown as written |
| `ink.md.open` | warning | a block of code that is never closed; the rest of the file is code |
| `ink.md.deep` | warning | markdown nested deeper than the host allows; the deeper levels are flattened |
| `ink.footnote.unused` | warning | a footnote defined but never cited; left out |
| `ink.footnote.twice` | warning | two footnotes with one label; the first is kept |
| `ink.footnote.missing` | warning | a footnote cited but never defined; the citation stays as text |
| `ink.picture.page` | warning | a picture whose place is a page, a folder without a `/` at its end, or a heading; its words are kept |
| `ink.picture.none` | warning | a folder that a line shows and that has no picture to show; its words are kept |
| `ink.picture.line` | warning | a folder shown among other words, where no album goes; its words are kept |
| `ink.picture.http` | warning | a picture of another site over plain http, which no browser shows on a site over https; its words are kept |
| `ink.link.empty` | warning | a link or picture with no address; its words are kept |
| `ink.title.more` | warning | a link, picture or footnote in the heading that is the title, of which only the words are kept |
| `ink.link.refused` | warning | a link with a scheme ink does not allow (`javascript:`), or no link at all; kept as text |
| `ink.link.missing` | warning | a link to a file that is not in the folder; kept as text |
| `ink.link.skipped` | warning | a link to a file of the folder that is not on the site (a draft, private, skipped); kept as text |
| `ink.link.anchor` | warning | a link to an anchor no heading of its page has; same page: text, other page: the page itself |
| `ink.picture.alt` | warning | a picture with no description, so those who cannot see it miss it; a link that holds nothing else is read out as the title of the picture, or else as the title or address it leads to |
| `ink.code.lang` | note | code in a language ink has no colours for; shown plain, and noted once a file |
| `ink.code.big` | note | more code than the host colours in one file; what is past that is shown plain |
| `ink.card.letters` | note | titles with letters no card can be drawn with, told once with how many; links to those pages show no picture |
| `ink.card.name` | note | such letters in the site's name, so no page has a card |
| `ink.newsletter.unfed` | note | a `newsletter` with no feed to mail: before the first post, when no page offers it, or with `feed = false` |
| `ink.me.effect` | note | what an entry of `me` does: a mail address readers reply to, an account a search finds, or nothing, after the first of its kind |
| `ink.code.line` | warning | a line of code pointed at with `{2,4-6}` that the code does not have; the others are still marked |
| `ink.math.command` | warning | a command of LaTeX that ink does not have; the formula is shown as written |
| `ink.math.name` | warning | a name in the math of Typst that means nothing; the formula is shown as written |
| `ink.math.syntax` | warning | a formula that is not whole or not well formed; shown as written |
| `ink.math.big` | warning | a formula nested too deep, or past the math the host draws in one file; shown as written |
| `ink.heading.skip` | warning | a heading more than one level below the one before it; noted once a file for each level it should have |
| `ink.picture.broken` | warning | a picture ink could not read, so its size is unknown; left out |
| `ink.picture.metadata` | warning | an AVIF that carries camera data ink cannot remove; left out |
| `ink.picture.part` | warning | a drawing with an element that ink does not serve, or that shows a file from elsewhere; it is left out of it |
| `ink.picture.big` | warning | a picture with more pixels than the host serves; left out |
| `ink.picture.heavy` | warning | a picture that takes more memory to make smaller than the host gives; left out |
| `ink.picture.missing` | warning | a picture that is not in the folder; its alt text stays |
| `ink.picture.copy` | note | a smaller copy of a picture that has no address of its own |
| `ink.route.taken` | warning | two files that want the same address; the second is left out |
| `ink.route.dated` | note | two posts that want the same address; the later one has its date in its own |
| `ink.style.barred` | warning | CSS that asks for a style or a font from elsewhere, which no site loads |
| `ink.style.brace` | warning | a brace in CSS that is never closed, or closes nothing; browsers drop what is around it |
| `ink.alias.taken` | warning | an alias whose address something else has; left out |
| `ink.tag.taken` | warning | a tag whose address something else has; it has no page, and the first text with it is noted |
| `ink.search.taken` | note | a file where the site would be searched; the site has no search |
| `ink.tag.list` | warning | a file where all tags would be listed, so they are not |
| `ink.list.taken` | warning | a file where a long list would go on; the list stays on one page |

## Errors (the build stops, the previous site stays, but for `disk.old` and `cli.left`: the new one is live)

| Code | Means |
|---|---|
| `site.limit.files` | the folder holds more files than the host allows |
| `site.limit.bytes` | the folder holds more bytes than the host allows |
| `site.limit.output` | the finished site is larger than the host allows |
| `site.limit.settings` | the root `_ink.toml` is larger than the host reads |
| `site.settings.unread` | the root `_ink.toml` is there and was not read: not UTF-8, a link, or too large |
| `site.settings` | the root `_ink.toml` does not parse |
| `site.emit` | an emitter could not write a file (a bug in ink) |
| `disk.refused` | the folder is past the host's limits; the cause says which |
| `disk.read` | a file or folder could not be read |
| `disk.write` | a file or folder could not be written |
| `disk.taken` | a folder that was to be new has something in it |
| `disk.file` | the folder to build is a file |
| `disk.link` | the output folder is a link to nothing |
| `disk.holds` | the output folder holds the folder being built |
| `disk.nested` | the folder of files and the one of unfinished uploads are one inside the other |
| `disk.old` | the site is in place, and the one before it could not be deleted |
| `disk.foreign` | the output folder holds files ink did not write |
| `disk.missing` | nothing is at that path |
| `disk.garbled` | a file ink keeps for itself holds something else |
| `disk.exists` | something is already at that path |
| `disk.occupied` | a folder to delete still holds something |
| `disk.folder` | a folder is where a file should be |
| `disk.big` | an uploaded file is larger than the host takes |
| `disk.full` | a writer's folder may hold no more bytes |
| `disk.many` | a writer's folder may hold no more files |
| `disk.twice` | an upload of a file another session is sending, with no room for both |
| `disk.deep` | a file or folder of a writer would be in more folders than ink takes |
| `disk.short` | the disk has no more room for anyone |
| `disk.same` | an undo of several changes that together changed nothing |
| `disk.shut` | the folder of a writer who is leaving, which takes nothing more |
| `disk.barred` | a change to a writer's folder over a connection whose key was removed |
| `disk.changing` | something else holds a writer's folder, for longer than it is waited for |
| `disk.crowded` | the site has more files than a server lists |
| `disk.place` | the output path cannot hold a site |
| `store.read` | an object of the store could not be read; it is made again |
| `store.damaged` | an object of the store is not what was written; it is made again in its place |
| `store.write` | an object of the store could not be written; the build goes on |
| `cli.build` | the build failed; the cause says why |
| `cli.write` | the site could not be written |
| `cli.cache` | the cache could not be used, or the system names no folder for one |
| `cli.last` | what the last build held could not be read or kept |
| `cli.order` | what a server asks of a build could not be read |
| `cli.memory` | the system did not take the memory limit |
| `cli.folder` | a folder ink writes in could not be made |
| `cli.confine` | the system could not keep the build to its own folders |
| `cli.threads` | the threads of a build could not be started |
| `cli.shrink` | the pictures could not be shrunk, for a reason that is not in them |
| `cli.unpack` | what was pushed could not be read, for a reason that is not in it |
| `cli.lan` | `ink serve --lan` found no network to share the preview on |
| `cli.loopback` | the address given to `--lan` is this computer itself |
| `cli.public` | the address given to `--lan` may be reached by strangers |
| `cli.absent` | the address given to `--lan` is none of this computer's |
| `cli.several` | `ink serve --lan` found several networks, and picks none |
| `cli.serve` | the preview could not listen |
| `cli.watch` | the folder could not be watched, or a change may have been missed |
| `cli.stopped` | the preview stopped rebuilding (a bug in ink) |
| `cli.reply` | the reply could not be written to stdout whole |
| `cli.engine` | nothing in a folder to import says which program it is for |
| `cli.import` | a folder could not be made into one for ink; nothing was written |
| `cli.strict` | a file has a warning, and `--strict` takes none |
| `cli.new` | a new site could not be started; nothing was written |
| `cli.nowhere` | the folder to read is not there |
| `cli.inside` | the folder `ink import` is to make is inside the one it imports |
| `cli.left` | the site is written, with something left to clean up |
| `cli.code` | `ink explain` was given no known code |
| `server.keep` | a file or folder the server keeps could not be used |
| `server.unnoted` | a command did what it was asked, and `host.log` could not be written |
| `server.illegible` | a fact the server keeps is there and cannot be read |
| `server.terminal` | a tar was asked for with a terminal to write it to |
| `server.stray` | something else is where a folder of a writer is to be: a file, a link, or a folder whose name is no handle |
| `server.busy` | another server runs on the same folder |
| `server.key` | the text is no ssh public key |
| `server.several` | more than one key was given where one goes |
| `server.file` | the file of a key, or that of the settings, could not be read |
| `server.unread` | the file of settings could not be read |
| `server.config` | the file of settings is no TOML |
| `server.setting` | the file of settings has one there is not |
| `server.value` | a setting in the file cannot be what it is there |
| `server.variable` | a variable that begins with `INK_` is no setting |
| `server.given` | a variable sets a setting to what it cannot be |
| `server.stdin` | stdin could not be read |
| `server.reply` | the reply could not be written to stdout |
| `server.start` | the threads the server runs on could not be started |
| `server.taken` | the key already belongs to a handle |
| `server.stranger` | no account has the key |
| `server.named` | someone has the handle already |
| `server.nobody` | no writer has that handle |
| `server.open` | a writer is to be deleted who is not closed |
| `server.nowhere` | the folder given as the server's is not there |
| `server.foreign` | the folder is another user's than the one who runs the command |
| `server.group` | the folder is in root's group, which a command run as root would stay in |
| `server.closed` | the writer was closed |
| `server.uninvited` | the invite does not exist, or was used |
| `server.github` | GitHub did not say whose a name is |
| `server.answered` | a service gave an answer that says nothing, as GitHub does to one that asks too often |
| `server.reserved` | the handle is kept for ink itself |
| `server.listen` | an address could not be listened on |
| `server.loopback` | `domains.listen` is an address others reach |
| `server.domain` | no writer has or wishes for that domain |
| `server.resolver` | the system names no DNS resolver |
| `server.worker` | the program that builds sites could not be run |
| `server.slow` | a build, of a site or of ink's own pages, took too long and was stopped |
| `server.apart` | what can be made again is on another file system than what writers sent, or on one without hard links |
| `server.newer` | the folder is of a layout a newer ink-server writes |
| `server.older` | a command met a folder of an older layout, which a start brings forward |
| `server.upgrade` | an upgrade of the folder to a newer layout failed |
| `server.unwell` | no server answers on this machine |
| `server.measure` | the system did not say how much memory there is |
| `server.memory` | one build is promised more memory than one may have |
| `server.crash` | a build crashed or took too much memory |
| `server.full` | there is no more room where sites are written |
| `server.build` | a build failed for a reason that is not the writer's |
