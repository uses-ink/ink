---
title: git
description: push your branch, and what is in it is the site.
---

```sh
git remote add ink {{ remote }}
git push ink {{ branch }}
```

makes the site from what you committed. there is one branch, `{{ branch }}`. if yours is called `master`, type `git push ink master:{{ branch }}`. a push whose site cannot
be built is refused.

ink sends nothing back, so `git pull ink` does not work. if you write on two computers, keep the repository somewhere both can
fetch from, and push to ink from either. `git push --force ink {{ branch }}` puts what you have in place of what ink has.

files you sent another way stay where they are.

ink keeps every version you push, with the name and mail address in your commits, until you
[clear them](../care/kept.md#what-you-delete).
