# ink

<picture>
  <source media="(prefers-color-scheme: dark)" srcset=".github/cover/dark.png">
  <img src=".github/cover/light.png" alt="a little website for your words: the command scp *.md uses.ink:/ beside the blog it makes, wren.uses.ink">
</picture>

1. write in any editor. a post is a text file, in markdown.
2. send the files with scp, rsync, sftp, git push or a pipe. there is nothing to install.
3. ink makes a blog of them at an address of your own, and answers with what it did to each file. the pages have no script.

[uses.ink](https://uses.ink) will be the place to have a blog without a server of your own. it is not open yet, so for now:
[run it yourself](#a-server-of-your-own), for you or for friends.

## on your own computer

there is no release yet, so it starts with a build. it needs [rust](https://rustup.rs) and a C compiler
(debian and ubuntu: `apt install gcc libc6-dev`, fedora: `dnf install gcc`, alpine: `apk add gcc musl-dev`, a mac: `xcode-select --install`):

```sh
git clone https://github.com/uses-ink/ink && cd ink
cargo build -p ink-cli
mkdir blog && echo '# hello' > blog/hello.md
target/debug/ink serve blog    # your site on this computer, following your edits
target/debug/ink check blog    # what would be on it, and what is wrong
```

## a server of your own

early: not yet for a server that is open to strangers.

start it, then make an invite, sign up and send a page from a second terminal. ssh needs a key for this
(`ssh-keygen` makes one):

```sh
cargo build
target/debug/ink-server run --root ./town --domain http://localhost:8080 --github.ask=false
target/debug/ink-server invites add --root ./town
ssh -p 2222 join@localhost                          # asks for a name and the invite
echo '# hello' | ssh -p 2222 localhost hello.md
```

your site is at `http://<name>.localhost:8080`, the docs for writers at `http://localhost:8080/docs/`. for a real machine, with tls and
backups, or in a container: [the guide for hosts](docs/host/README.md). the server is for linux, 5.19 or later.

## more

[contributing](CONTRIBUTING.md), [security](SECURITY.md), [changes](CHANGELOG.md), [all docs](docs/README.md).

## license

copyright (C) 2026 the ink authors. ink is free software under the [GNU AGPL](LICENSE), version 3 or any later version: run it, change it, and if you
change it and let others use it, let them have the code too. *source* at the foot of the pages a server shows of its own leads to the `repository` that
`Cargo.toml` names, so name yours there. the fonts have licenses of their own, next to them in `crates/look/fonts/`.

what you make with ink is yours. additional permission under section 7 of the GNU AGPL version 3: the stylesheets, drawings and page markup
that ink writes into a site it builds may be copied, changed and published as part of that site on any terms. this does not cover ink itself.
