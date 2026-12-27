# what people may use

these hold for everyone. to give one person more or less room, see [writers](../people/writers.md).

| under `[writer]` | what | if you say nothing |
|---|---|---|
| `folder` | the most their folder may hold | 250MiB |
| `files` | the most files and folders | 10000 |
| `file` | the most one file may hold | 50MiB |
| `site` | the most their finished site may hold | 500MiB |
| `cache` | the most kept of their pictures between builds | 250MiB |
| `repo` | the most kept of what they push with git | 500MiB |
| `undo` | how many changes they can take back | 10 |
| `search` | how much of their text a search reads, the newest first; of older pages it finds the title, day and tags | 32MiB |
| `keys` | how many keys they may have | 20 |
| `invites` | how many invites a new writer gets | 3 |
| `builds` | how often their site is built, the rest waits | 30/m |

somebody who fills all of that takes about 2 GB, since ink keeps older states for `undo` too. you can raise a limit at any time. when you lower
`folder`, what is there stays, and that person can send nothing more until they are below it.

`invites = 0` under `[writer]` leaves inviting to you.

## people who invite each other

```toml
[join]
names = 10
```

that many names come by one invite of yours: whoever used it, those they invited, those these invited, and so on. it is there
because a single person could otherwise invite themselves again and again, and get the room of one more writer each time. who left or
was closed counts too, since nobody else gets their name.

whoever comes after that is told to ask you, at the `contact` of your server, and an invite you make starts anew. their own invite is
not used up.

if your server is older than this limit and more than ten came by one invite, everybody stays and can publish as before. only the
invites of those people let nobody in any more, until you raise `names` or make their friends an invite yourself.

## people nobody knows yet

`[ssh.address]` and `[join.address]` say how often one address may connect and try a name or an invite. what comes with ink is
enough for a classroom behind one address. for a larger group that signs up at the same time, raise them for that day.
