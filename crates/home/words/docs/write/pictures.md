---
title: pictures
description: photos, captions, drawings, and the little one in the tab.
---

put the picture in your folder, next to the post, and name it in the post:

```markdown
![a red bike](bike.jpg)
```

the words in brackets are for those who can't see it, and a picture that is a link has no name without them. write the file's
name as `ls blog` shows it, then [send the folder](../send/scp.md), so that both go. a photo you send alone is not on your site yet: it is once a page shows it.

ink takes jpeg, png, gif, webp, avif and svg. a phone that saves heic can save jpeg instead, see its camera settings.

send photos as they are. ink makes smaller copies for small screens, and takes out where and when a photo was taken before
anyone sees it.

## a caption

give the picture a title and leave an empty line above and below, and the title stands under it:

```markdown
![a red bike](bike.jpg "the morning it was new")
```

## a folder of photos

name a folder, with a `/` at its end, on a line of its own, and all its pictures stand there, one below the other:

```markdown
![lisbon](lisbon/ "four days, mostly uphill")
```

they go by name, `2.jpg` before `10.jpg`. the words in brackets are said of each, "lisbon, photo 12 of 58", and the title stands
once, under the last. one that needs words of its own you name by itself, before or after, and it does not come twice. a
picture in a folder inside that one, or whose name starts with `_`, stays out.

in `lisbon/{{ readme }}` the line is `![](./)`, and the folder's own page is the album. other programs show a broken picture for
this line, for it is ink's own.

## drawings in the dark

an svg drawing stands on white paper on a dark page. if you have a dark version of it, send both, as `plan.svg` and
`plan.dark.svg`: readers in dark mode get the second.

## the one in the tab

`favicon.png` or `favicon.svg` next to your `{{ readme }}` is the little picture in the browser's tab. a png is also the icon of your
site on a phone's home screen.

beside a link to a page, a messenger shows the page's `image`, or else its first picture. one that is wide or a webp is
handed over as a smaller jpg, for many show nothing for a large file.
