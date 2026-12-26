# from a folder to a site

each step takes what the one before made. they are all in `crates/site`.

| step | makes | decides |
|---|---|---|
| scan | the files, each with its hash | how many files and bytes are allowed, which names are fine |
| classify | what each file is, by its name | `2026-12-21-hello.md` is a post, `about.md` a page, `_ink.toml` settings |
| front matter and settings | typed values, and where each was typed | which keys may be there, and what they take |
| markdown | ink's own tree of paragraphs, links, pictures | raw html is dropped here, with a note |
| assemble | the whole site | addresses, where links lead, the order of lists, what happens when two files want one address |
| emit | the files of the site | pages, feed, sitemap, pictures |

a problem inside one file is a **note** (`Diagnostic`): it says where, and the build goes on. a problem that stops the build is an **error**. on a server
the old site stays up then, because a new one only replaces it once it is whole.

settings come in layers, and the last one that says something wins: ink's defaults, the host, `_ink.toml` at the top, `_ink.toml` in a folder, the front
matter of the file.

## what is kept between builds

smaller copies of pictures, the cards for link previews and the colours of code take long to make, so they are kept in a cache. the name of a kept file is a hash of its source, the settings
and the version of the encoder. it can never be out of date, and when the cache grows too large, ink takes out what was used least recently.

everything else is made again each time. a process that builds the same site over and over (`ink serve`, or a builder on the server) also remembers in
memory what each file said, so one changed post does not mean reading all of them again.
