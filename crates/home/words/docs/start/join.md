---
title: getting in
description: a terminal, an ssh key, an invite and a name.
---

you need an invite, which is four words someone on ink gives you.{% if contact %} know nobody there?
[write to {{ contact.written }}](<{{ contact.link }}>).{% endif %}

## a terminal

this is a window you type commands in, and enter sends each one off. your computer has one:

- **mac:** press cmd and space, type `terminal`, press enter.
- **windows 10 or 11:** press the windows key, type `powershell`, press enter.
- **linux:** look for `terminal` among your programs.

## a key

ssh is the program your computer talks to ink with, and it came with your computer. ink knows you by a key, two small files,
instead of a password. to make one, type:

```sh
ssh-keygen -t ed25519
```

press enter at each question. a passphrase is one of them: if you set one, you type it at every send. if it asks to
overwrite, you have a key already: type `n` and use that one. a little box of symbols at the end means it worked.

the file that ends in `.pub` is the half ink sees. the other never leaves your computer, and nobody should ask for it.

## signing up

```sh
{{ join }}
```

the first time, ssh says it can't be sure who ink is, and asks if you want to go on. that is expected. ink has a key of its own,
and you type `yes` when it is this one:

```text
{{ print }}
```

if it is any other, stop: you may be talking to someone else. then ink asks for two things.

- **a name.** it becomes your address, like `{{ site }}`, and cannot be changed later.{% if github %} a name that someone has
  on github goes only to them.{% endif %}
- **your invite**, four words with dashes between them.

then you are in. ink lists a few things to try, and offers a look around: `q` leaves that. next, write
[your first post](first.md).
