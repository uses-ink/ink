<h1 align="center">ink</h1>

<picture>
  <source media="(prefers-color-scheme: dark)" srcset=".github/cover/front-dark.png">
  <img src=".github/cover/front-light.png" alt="a little website for your words: scp *.md uses.ink:/ beside the blog it makes, wren.uses.ink">
</picture>

<br>
<br>

write in any editor, send the files, and they are a blog. nothing to install, no script on your pages.

> [!NOTE]
> [uses.ink](https://uses.ink) is not open yet. until then, run ink yourself.

<br>

<picture>
  <source media="(prefers-color-scheme: dark)" srcset=".github/cover/send-dark.png">
  <img src=".github/cover/send-light.png" alt="send it however you like: scp, rsync, git or a pipe. ink answers with what it did to each file">
</picture>

<br>
<br>

## try it

you need [rust](https://rustup.rs) and a C compiler.

```sh
git clone https://github.com/uses-ink/ink && cd ink
cargo build
```

then, on your own computer:

```sh
mkdir blog && echo '# hello' > blog/hello.md

target/debug/ink serve blog    # see your site, following your edits
target/debug/ink check blog    # see what is wrong with it
```

<details>
<summary>how to get a C compiler</summary>
<br>

| | |
|---|---|
| debian, ubuntu | `apt install gcc libc6-dev` |
| fedora | `dnf install gcc` |
| alpine | `apk add gcc musl-dev` |

</details>

<br>

## host it

for you, or for friends. it needs linux 5.19 or later.

```sh
target/debug/ink-server run --root ./town --domain http://localhost:8080 --github.ask=false
```

in a second terminal, with an ssh key (`ssh-keygen` makes one):

```sh
target/debug/ink-server invites add --root ./town    # make an invite
ssh -p 2222 join@localhost                           # pick a name
echo '# hello' | ssh -p 2222 localhost hello.md      # send a page
```

your site is at `http://<name>.localhost:8080`.

for a real machine or a container, read [the guide for hosts](docs/host/README.md).

> [!WARNING]
> it is early. do not open a server to strangers yet.

<br>

<picture>
  <source media="(prefers-color-scheme: dark)" srcset=".github/cover/looks-dark.png">
  <img src=".github/cover/looks-light.png" alt="six looks: quiet, plain, mono, magazine, gallery and crayon. pick one, or bring your own css">
</picture>

<br>
<br>

## more

[docs](docs/README.md) &nbsp; [contributing](CONTRIBUTING.md) &nbsp; [security](SECURITY.md) &nbsp; [changes](CHANGELOG.md)

<br>

## license

[AGPL](LICENSE), version 3 or later. what you make with ink is yours.

<details>
<summary>the exact words</summary>
<br>

copyright (C) 2026 the ink authors. ink is free software under the GNU AGPL, version 3 or any later version.

additional permission under section 7 of the GNU AGPL version 3: the stylesheets, drawings and page markup that ink writes into a site it
builds may be copied, changed and published as part of that site on any terms. this does not cover ink itself.

if you change ink and let others use it, let them have the code too: *source* at the foot of a server's own pages leads to the `repository`
that `Cargo.toml` names, so name yours there. the fonts have licenses of their own, in `crates/look/fonts/`.

</details>
