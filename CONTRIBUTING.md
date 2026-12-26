# contributing

small fixes: just send them. anything bigger: open an issue first, so nobody writes something that gets turned down.

## build and check

you need [rust](https://rustup.rs), which fetches the version in `rust-toolchain.toml` by itself, a C compiler, [cargo-nextest](https://nexte.st),
and for the tests `ssh`, `scp`, `sftp`, `rsync`, `git`, `python3`, `strace`, `bash`, `prlimit` and GNU `sed` (the last three on alpine:
`apk add bash util-linux-misc sed`). the server and its tests need linux, where a program may make user namespaces of its own
(on ubuntu: `sudo sysctl kernel.apparmor_restrict_unprivileged_userns=0`).

```sh
git clone https://github.com/uses-ink/ink
cd ink
cargo check -p <crate>       # while you edit
cargo nextest run -p <crate> # after
cargo xtask check            # the rules, the lints and all tests, once, before you send it
```

## before you write code

[design](docs/design/README.md) shows where things are, and [conventions](docs/work/conventions/README.md) how they look here. then, for what you touch:

| you touch | read |
|---|---|
| tests | [testing](docs/work/testing/README.md) |
| what a stranger can reach | [security](docs/design/security.md) |
| an error or a note | [codes](docs/reference/codes.md) |
| pages and looks | [the two checks in a browser](docs/work/testing/browser.md) |

if something cost you an evening, please add it to the [traps](docs/work/traps/README.md).

## commits

[conventional commits](https://www.conventionalcommits.org), one line, one concern, each builds and passes alone. docs change in the same
commit as the code. a new dependency is a commit of its own, and says what it costs.

## license

what you send is AGPL-3.0-or-later, like the rest, with the permission for what ink writes into a site that the [readme](README.md#license) gives.
