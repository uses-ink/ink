---
title: your computers
description: use ink from another one, or remove one that is lost.
---

## another computer

on the new one, sign up as before and give the name you have. ink sees it is taken, and shows a line to type on a
computer you use ink from already. it ends in two words of its own. keep that window open until you have typed it:

```sh
{{ ssh }} keys add tidy-otter
```

then you can use ink from both.

## something that only sends

a job that publishes for you from somewhere else cannot answer the questions of signing up. make its key on your computer,
with no passphrase:

```sh
ssh-keygen -t ed25519 -f ink-job
```

then sign up with that key: type `{{ join }}`, with `-i ink-job -o IdentitiesOnly=yes` right after `ssh`. give your name, let
it in as above, and hand the file `ink-job` to the job as its secret. it can do all your computer can, so remove it when the
job is gone.

## all of them

`{{ ssh }} keys` shows your computers and when each was here last. they have names, which you can change:

```sh
{{ ssh }} keys name laptop
{{ ssh }} keys remove computer-2
```

the first is about the computer you type it on. the second removes one, for when it is lost or given away: from then on it
can do nothing here, also if it is connected still. what it sent before stays, and [`undo`](undo.md) takes it back.
