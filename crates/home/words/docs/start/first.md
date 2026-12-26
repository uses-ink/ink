---
title: your first post
description: from an empty folder to a page anyone can open, in three steps.
---

at the end of this page you have a post at your own address. you need to [get in](join.md) first.

## 1. write it

make a folder for your site. type this in a terminal:

```sh
mkdir blog
```

then open a new file in it, with a day and a name:

- **windows:** type `notepad blog\{{ post }}`, and say yes if it asks to make the file. if you ever save it as something else,
  pick "all files" as the type, or an ending of its own comes after yours.
- **mac:** type `touch blog/{{ post }}`, then `open -e blog/{{ post }}`. choose make plain text in the format menu if it is
  there. in the edit menu, under substitutions, untick smart quotes and smart dashes: they change signs as you type.
- **linux:** open `blog/{{ post }}` in the text editor you like.

write this in it, and save:

```markdown
{{ words }}

my first post. the canal froze this morning.
```

the day in the name makes it a post, with the year first, and the line with the `#` is its title. type `ls blog` to see the
name: nothing may come after `.md`.

lines right under each other are joined into one. leave an empty line between them, or end a line with `\` to break it there, as
in a poem.

## 2. send it

everything you send can be read by anyone, so send only what is meant for your site. sent too much? `{{ ssh }} undo` takes it back.

in the same terminal:

```sh
{{ first }}
```

type it to the end: without the `:/`, `scp` makes a copy on your own computer and says nothing.

a new terminal does not start where `blog` is. type `cd` and a space, drag the folder that holds `blog` onto the window, and press
enter.

## 3. open it

ink answers with what became of the file and the address of your site. open that address in your browser, and your post is on
it. the post has an address of its own too, its name without the day: `{{ place }}`.

## then

to change it, edit the file and send it again.

tell ink which language you write in, with the line `lang = "en"` in a file `blog/{{ settings }}`: people who have your page read out
to them hear it in the right voice.

next: [what else you can write](../write/markdown.md), [sending the whole
folder](../send/scp.md), or [another look](../site/looks.md).
