# domains of their own

wren has `wren.example.com`, and would like `blog.wren.net`. this is off until you turn it on. then a writer types
`ssh example.com domain add blog.wren.net` and makes a cname to their site, and caddy gets a certificate when somebody first
visits. `/docs/site/domain/` on your server tells them which record to add, and that a bare domain like `wren.net` works only if you
[take them](on.md#take-bare-domains-too).

- [turn it on](on.md), or off again.
- [when one has to go](remove.md), and the limits.

the site stays at `wren.example.com` too. ink serves a name only while its record leads to that writer, so nobody can take a name that
is not theirs, and one that leads somewhere else is let go.

it works on [a machine of its own](../run/machine/README.md), and not in containers: caddy has to ask ink on the same machine.
