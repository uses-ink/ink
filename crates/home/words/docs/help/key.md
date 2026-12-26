---
title: ssh does not let me in
description: ink or ssh does not know your key, or the server has changed.
---

## ink does not know your key

if ink says "ink does not know this computer's key":

- on a new computer, [add it from one you use ink from](../care/computers.md).
- not signed up yet? `{{ join }}` does that.

if it says "this computer's key is known here, but it could not be used", ssh offered your key and could not sign with
it: type its passphrase when you are asked, or touch your security key. forgot the passphrase? make a new key and
[add this computer anew from another one](../care/computers.md). signing up, it says "this computer has a key, but could
not use it", which is mended the same way.

other programs only say that the server hung up, that no way in is left, or that it took too long. try `{{ ssh }}` in a
terminal: that says which it is.

## ssh does not offer your key

a key under a name of its own may never be tried. name it once in a file `~/.ssh/config` on your computer. `your_key` is the
file without `.pub`:

```text
Host {{ host }}
  IdentityFile ~/.ssh/your_key
  IdentitiesOnly yes
```

`rsync`, `scp`, `sftp` and `git` read the same file.

## the ssh on this computer is too old

ink takes no RSA key that signs with SHA-1, since such a signature can be forged. OpenSSH 7.2, from 2016, and later sign the same
key in a better way. where that is not to be had, `ssh-keygen -t ed25519` makes a key that will do, if your ssh is 6.5 or later.

## you have none of your computers

there is no password to reset. {% if contact %}[write to {{ contact.written }}](<{{ contact.link }}>){% else %}ask whoever
runs this server{% endif %} and send your new `.pub` file along: they can let that key in.

## the server has changed

"REMOTE HOST IDENTIFICATION HAS CHANGED" means the server's key is not the one your computer remembers. the key of this
server is

```text
{{ print }}
```

if ssh shows you that same one, forget the old one and connect again:

```sh
{{ forget }}
```

if it shows any other, stop: you may be talking to someone else.
