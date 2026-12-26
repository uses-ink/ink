# the crates

| crate | what is in it |
|---|---|
| `model` | the words everything else uses: paths, routes, the tree of a page, notes, the report |
| `site` | the steps above |
| `math`, `look`, `card`, `store` | formulas, stylesheets and fonts, link previews, the cache |
| `disk` | reading folders and writing sites |
| `import` | folders of hugo, jekyll, obsidian and others |
| `rsync`, `git` | the server's end of an rsync and of a push |
| `show`, `tui` | what a terminal shows |
| `home` | ink's own site and the docs for writers |
| `cli`, `server` | the two programs |
| `harness` | what tests build sites with |
| `xtask` | `cargo xtask`: the checks, and what writes generated files |

which crate may use which is in `crates/xtask/layers.toml`, and a check holds you to it. `model` uses none of the others, and only `xtask` uses `server`. heavy dependencies stay
in the small crates at the edge, so that `model` and `site` compile fast.

## traits

ink has few. a trait is worth it once two things implement it, and before that a plain type is easier to read. the ones to know are `Emit` (something that adds files
to a site), `Store` (the cache, in memory or on disk) and `Law` (something that has to hold for every site a test builds).
