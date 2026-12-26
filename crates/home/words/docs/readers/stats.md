---
title: how often you are read
description: the pages people opened, and where they came from.
contents: true
---

```sh
{{ ssh }} stats
```

shows how often your pages were opened in the last 30 days, which ones most, and the sites whose links people followed. what
else there is to see is listed under it. `{{ ssh }}` alone has the same in a tab, where `t` goes to another time.

| after `stats` | to see |
|---|---|
| `/hi/` or `hi.md` | one page, over its life, and the other sites that link to it |
| `pages` | every page that was opened |
| `from` | the sites that led to you |
| `feed` | how many follow your [feed](follow.md) |
| `lost` | addresses people went to that lead nowhere |

a time goes behind any of them: `7d`, `90d`, `12m` or `all`. without one it's the last 30 days, or a page's whole life.
`stats 1d` is today, hour by hour. days are told apart for half a year and months for ever. they begin at midnight in utc.

## what is counted

ink counts how often a page is opened, not by how many people. it can't know that: it doesn't keep where a reader connects
from or what computer they use, and your pages carry no cookie and no script.

- your own visits count too. reading you in a feed reader does not.
- search engines and other programs that fetch pages are left out: they don't say that they open a window. one that steers a
  real browser does say so, and counts.
- some browsers get a page ready while someone rests on its link. that counts as opening it.
- a pdf, a book or a picture opened by itself counts like a page.
- where someone came from is what their browser says. anyone can make that up, and mails and many apps say nothing.
- there is room for 500 sites and 200 lost addresses. past that, the ones that led here least lately are only counted.

when you [leave](../care/leaving.md#your-site), the numbers go with the rest.

## the sites that led here

most are search engines and other blogs, but some people read from a place of their own, like `rss.jane.example`, and then its
name can tell you who it was. ink can't know which are like that. a site has no name in your stats until its second visit, and
goes when nobody came from it for half a year.

## addresses that lead nowhere

`stats lost` names an address your site once had and doesn't have now, and where people came to it from. put the address in the
[aliases](../site/folder.md#a-new-name) of the post it should lead to. it leaves the list once it works. if the link is on a
page of your own, mend it there.

any other address isn't kept, because it may be something meant for one person. those are counted together, by where people came
from: `any you never had  blogroll.example 3` means that someone there got your address wrong. so a typo in someone else's link
isn't shown, and neither are the addresses of a blog you had before this one. if you [moved here](../start/moving.md), give your
posts their old addresses first.

## who follows your feed

services that fetch your feed for many people can say how many, and some do, as `12 subscribers` in the name they give
themselves. that is a custom and no standard. ink adds up what they said last. a feed reader on someone's own computer
fetches for one person and says nothing, so it isn't counted. anyone can pass for such a service, so take the number as what
someone claims.

## as a table

```sh
{{ ssh }} stats pages 12m --csv > pages.csv
```

`--csv` goes with a page, a part and a time, and like the rest it's the last 30 days when you name no time. the columns are
`type`, `name`, `from`, `count` and `before`, and they stay that way. new types of rows may come, so pass over those you don't
know.

| `type` | `name` |
|---|---|
| `total` | your site or the page, for all reads in that time |
| `hour`, `day`, `month` | when it began, in utc |
| `page` | its address |
| `from` | the site that led to you; `own` is yours, `unsaid` is everyone who didn't say, `other` is sites without a name here |
| `feed` | the service, for how many it says follow you |
| `lost` | the address that leads nowhere; empty for all that your site never had |

`from` is filled on `lost` rows, with the same as the name of a `from` row. `before` is the count in as much time
before, on `total`, `page` and `from`. it's empty on all other rows, and if ink wasn't counting yet.
