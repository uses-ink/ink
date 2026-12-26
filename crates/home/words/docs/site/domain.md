{% if domains -%}
---
title: your own domain
description: show your site at a name you own, like blog.example.com.
---

your site can be at a domain you bought, like blog.example.com.

```sh
{{ ssh }} domain add blog.example.com
```

it prints what to add. log in where you bought the domain, find "DNS", and add each record with that type, name and value.

a few minutes later, `{{ ssh }} domain` says whether it worked, and what to change if not. `{{ site }}` keeps working.

## example.com alone

{% if bare %}
`{{ ssh }} domain add example.com` works too. it takes two records, one that points the name here and one that says it is
yours. add the third, for www, and `www.example.com` redirects to `example.com`.
{% else %}
not yet. use `www.example.com`. forwarding `example.com` there at your registrar may only work without https.
{% endif %}

## if it stops

if a record goes away, ink stops showing your site there, says so at your next upload, and keeps the name for you for
{{ kept }} days.

## giving it back

`{{ ssh }} domain remove`, then delete the records.
{% endif %}
