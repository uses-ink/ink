# how ink works

a writer sends a folder of markdown, and ink makes a site of it. there are two programs: `ink` does that on your own computer, and `ink-server` takes
folders over ssh and serves the sites. both use the same code for the part in the middle.

- [site](site.md): the steps of a build, and what is kept for the next one.
- [server](server.md): how a folder comes in, is built and is served.
- [crates](crates.md): what is where, and which crate may use which.
- [security](security.md): what ink protects, from whom, and which code does it.

## what never changes

- **the folder is the truth.** the same folder, settings and version of ink give the same bytes, on a laptop and on the server. so the build reads no
  clock, no environment and no network: whoever calls it passes in the time and the files.
- **nothing is silent.** the report has a line for each file that was sent: published, a draft, skipped, and why. what ink cannot read, it leaves out and says
  so, since a broken file may have said `draft: true`.
- **pages have no script**, and they are small. a reader needs a browser and nothing else.
- **broken output cannot be written down.** there is no type for raw html, a link is a checked address, and a path cannot hold `..`. that is easier to trust than
  a filter that has to catch everything.
