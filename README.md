<p>
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset=".github/cover/front-dark.png">
    <img src=".github/cover/front-light.png" alt="ink, a little website for your words: scp *.md uses.ink:/ beside the blog it makes, wren.uses.ink">
  </picture>
</p>

<p align="center">
  <a href="docs/README.md">docs</a> &emsp;&emsp;
  <a href="docs/host/README.md">host it</a> &emsp;&emsp;
  <a href="CONTRIBUTING.md">contribute</a> &emsp;&emsp;
  <a href="CHANGELOG.md">changes</a>
</p>

### try it on your computer

```sh
git clone https://github.com/uses-ink/ink && cd ink
cargo build

mkdir blog && echo '# hello' > blog/hello.md
target/debug/ink serve blog
```

<details>
<summary>what you need first</summary>

git and a C compiler, and after them [rust](https://rustup.rs), which `curl` fetches:

```sh
apt install git curl gcc libc6-dev # debian, ubuntu
dnf install git curl gcc           # fedora
apk add git curl gcc musl-dev      # alpine
pacman -S git curl gcc             # arch
xcode-select --install             # mac
```

</details>

<p>
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset=".github/cover/looks-dark.png">
    <img src=".github/cover/looks-light.png" alt="six looks: quiet, plain, mono, magazine, gallery and crayon. pick one, or bring your own css">
  </picture>
</p>

### host it for friends

[the guide](docs/host/README.md) starts on your laptop and ends on a server of your own.

<p>
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset=".github/cover/send-dark.png">
    <img src=".github/cover/send-light.png" alt="send it however you like: scp, rsync, git or a pipe. ink answers with what it did to each file">
  </picture>
</p>

> [!NOTE]
> ink is early: let in people you know, not strangers. [uses.ink](https://uses.ink) itself is not open yet.

### license

[AGPL](LICENSE). what you make with ink [is yours](NOTICE.md).
