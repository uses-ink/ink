# when one has to go

| command | what it does |
|---|---|
| `ink-server domains` | all of them, and how each stands |
| `ink-server domains remove blog.wren.net` | takes it back. they can ask for it again |
| `ink-server domains block wren.net` | nobody gets it, nor any name under it |
| `ink-server domains unblock wren.net` | undoes that |

the site stays at `wren.example.com`. to take that down too, [close the writer](../people/abuse.md).

a domain that stops leading to you is served for three more hours, in case it is only a mistake, then no more. its writer is told
when they connect.

## limits

| under `[domains]` | what | if you say nothing |
|---|---|---|
| `most` | how many in all | 100 |
| `weekly` | how many new ones one writer may have in a week | 5 |
| `patience` | how long one may be wrong | 3h |
| `grace` | how long one that is not served is kept for its writer | 720h |

let's encrypt gives one account 300 certificates in three hours, and five a week for the same name. so think before you raise `most` above
300: after a restore all of them are ordered again.
