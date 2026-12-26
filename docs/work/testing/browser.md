# in a browser

two checks look at real pages in chromium. they are not part of `cargo xtask check`, so run them when you change a stylesheet or ink's own pages. in
`crates/xtask/browser`, after `pnpm install` and `pnpm exec playwright-core install chromium`:

```sh
pnpm fit                             # no page of any look is wider than a phone, nor at twice the text size
pnpm front http://127.0.0.1:8080     # the same for ink's own pages on a running server, and at most 400 kB before scrolling
```

`fit` uses `target/debug/ink`, so build that first.

`node cover.mjs ../../../target/debug/ink-server` takes the picture on top of the readme again, light and dark. do that when the front page opens differently.
