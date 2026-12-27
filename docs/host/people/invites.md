# invites

nobody gets in without one.

| command | what it does |
|---|---|
| `ink-server invites add` | makes one, and says what to send with it |
| `ink-server invites add 3` | makes three |
| `ink-server invites` | lists those nobody has used |
| `ink-server invites remove <invite>` | takes one back |

an invite works once. each new writer gets three to give away, so you can get people you have never met. `ink-server writers` shows
who let whom in, all the way back to you. to do all the inviting yourself, set `invites = 0` under `[writer]`, which holds for
whoever signs up from then on.

ten people at most come by one invite of yours, however they invite each other, unless you allow more. after that they ask you for another, see
[what people may use](../settings/limits.md).

without an invite you can let a key in yourself, for a friend who sent you theirs:

```sh
ink-server keys add wren wren.pub
```

your writers read about signing up at `/docs/start/join/` on your own domain. it has the fingerprint of your server's key, so they can see that they are
talking to you.
