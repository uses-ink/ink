# conventions

`cargo xtask check` holds you to what a machine can check, and says what is wrong and where. those rules are marked (checked). the rest is for whoever reads your
pull request.

- [code](code.md): types, files, names.
- [errors](errors.md): what stops a build and what is only noted.
- [output](output.md): stdout, stderr, exit codes.
- [settings](settings.md): keys, and what happens to a typo.
- [pages](pages.md): how ink's pages and looks are made.

## commits

- [conventional commits](https://www.conventionalcommits.org), one line, one concern. each one builds and passes alone.
- docs change in the same commit as the code.
- a new dependency has its own commit, which says what it does for ink and what it costs. the number of packages is checked, so it has to be raised there. try `cargo build --timings` first.
