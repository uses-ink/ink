# cases

most of what ink does is tested with small folders. a case is one file in `crates/harness/cases/<topic>/`: a sentence that says what it shows, the files, and
what has to be true of the site.

```
A byte order mark, as Windows editors write, does not hide the front matter.
-- a.md --
---
draft: true
---
secret
-- @check --
file a.md: draft
route /a/: none
```

| line | does |
|---|---|
| `-- @host --` | sets what the host decides, as `key = value` |
| `-- @picture a.png 40x20 --` | makes a real picture |
| `-- @link a b --`, `-- @remove a --` | a symbolic link, a file that goes |
| `-- @then --` | builds the folder again, with the files after it changed |
| `-- @check --` | starts the claims |

run one with `cargo nextest run -p ink-harness -E 'test(anchors)'`. a claim that fails names its line in the case.

## claims

a claim is a subject, a colon and what holds. selectors are in backticks, texts in quotes, and numbers may follow `<`, `<=`, `>` or `>=`. what a claim is about
has to exist, so a typo fails. to say that something is absent, use `none`, `lacks` or `holds !"text"`.

| subject | claims, for example |
|---|---|
| `file a.md` | `post /hello/`, `draft`, `skipped`, `clean`, `notes 1`, `codes link.missing`, `link.missing line 3 cols 4-21 "gone.md"` |
| `page /a/` | `` has `h1` "Gears" ``, `` lacks `h2` ``, `` count `li` 3 ``, `` texts `h2` "A", "B" ``, `` attr `a` href "/b/" ``, `title "A"`, `holds "text"`, `bytes < 8000` |
| `route /a.png` | `png`, `none`, `same /b.png`, `header cache-control holds "max-age"` |
| `routes /notes/` | `"/notes/", "/notes/a/"`, `count 2` |
| `home`, `section /notes/` | `posts "B", "A"`, `years "2026"` |
| `feed`, `item "A"`, `sitemap` | `"B", "A"`, `published "2026-01-01T00:00:00Z"`, `count 3` |
| `picture a.png` | `size 40x20`, `variants 16, 32` |
| `report`, `build` | `clean`, `warnings 1`, `fails site.settings` |

all of them are in `crates/harness/src/script/claim/`, and the cases that are there are the best examples.

## laws

every site a test builds is also held to a few laws, whatever the case is about: links and anchors lead somewhere, no page has script, every page has a title, no id is there
twice, and the report has a line for each file. then the folder is built twice more, from nothing and from the cache, and all three have to be the same bytes. if you add a
law, add the test that breaks it (`crates/harness/src/law/tests.rs`).
