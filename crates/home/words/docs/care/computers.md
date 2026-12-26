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

## a phone, or a job

an sftp app on a phone, or a job that publishes for you from somewhere else, has a key of its own and cannot answer the
questions of signing up. on a computer that is in already, type:

```sh
{{ ssh }} keys add
```

it shows a one-time word, like `7k2mp-9xqdr`. whatever signs in once with that word as its user name is let in, and from
then on any user name will do. the word works once, for as long as ink says beside it, and only while you have room for another computer. whoever has it gets in as you, so
show it to nobody.

on a phone there are two steps. type `keys add` on the computer. then add `{{ host }}` in the app, with the word as the user
name and the app's own key, and open it once.

a job cannot be there for that, so sign in for it yourself. make its key, with no passphrase, type `keys add` as above, and
sign in once with the new key and your word:

```sh
ssh-keygen -t ed25519 -f ink-job
{{ once }}
```

`{{ ssh }} keys` lists it once that worked, and then the file `ink-job` goes to the job as its secret. leave out neither
option: without them ssh may show a key of your own first, which signs in as you as it always does, and the word stays
unused.

a key let in like this can do everything you can: change and delete all your files, let in and remove computers, and
`leave`, which deletes your site for good. when the job is gone or the phone is lost, remove it, as below. if `keys` shows a
computer you do not know, somebody else had the word: remove that one too.

## all of them

`{{ ssh }} keys` shows your computers and when each was here last. they have names, which you can change:

```sh
{{ ssh }} keys name laptop
{{ ssh }} keys remove computer-2
```

the first is about the computer you type it on. the second removes one, for when it is lost or given away: from then on it
can do nothing here, also if it is connected still. what it sent before stays, and [`undo`](undo.md) takes it back.
