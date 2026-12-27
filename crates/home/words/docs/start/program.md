---
title: on your own computer
description: see your site before you send it, or build it for another host.
---

the `ink` program works on your folder without a network.
[download it](<{{ source }}/releases>) for linux, mac or windows, or [build it from its source](<{{ source }}>).

the programs for mac and windows are not signed. a mac holds back one that a browser fetched, until you type
`xattr -d com.apple.quarantine ink` in its folder; windows may warn before it runs it.

## see it first

```sh
ink new blog
ink serve blog
ink check blog
```

the first makes a folder with a post and its settings in it. the second shows the site in your browser, and again each time you
save a file. the third says what would be on the site and what is wrong. `ink explain ink.link.missing` says what a code in
that report means.

`ink serve blog --lan` also shows it to a phone on your network, at an address with a key in it that is new at each start.
whoever is on that network and has the address can read all of it, drafts too, and it goes unencrypted. your browser keeps the
address in its history, and sends the key's cookie to every web server on the same address of your computer, whatever its port;
the key is worth nothing once `ink serve` has ended. in several networks, or a vpn, ink names them, and you pick one, like
`--lan=192.168.1.5`.

## build it for another host

```sh
ink build blog --address https://example.com
```

the site is in `public`. copy all that is in it to any web server. a folder's page is its `index.html`, `404.html` is for an
address that leads nowhere, and the `.br` and `.gz` files are smaller copies for a server that can send them.

a site goes at the top of a host. ink cannot build one for a folder of it, like `example.com/blog/`.

a build holds your folder to the limits of a hosted one. `--no-limits` takes them away.

## in an editor or in ci

```sh
ink check blog --short --strict
```

`--short` prints a line for each thing to put right, which editors and ci know how to read:

```text
blog/gears.md:2:1: warning[ink.front.unknown]: titel means nothing to ink; did you mean title?
```

`--strict` fails on a warning, and `ink build --strict` then writes nothing. `--json` prints the whole report, one object a
line.

| exit code | whose move it is |
|---|---|
| 0 | done |
| 1 | something in the folder |
| 2 | the command |
| 3 | this computer |
| 4 | a bug in ink |
