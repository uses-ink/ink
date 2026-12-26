{% if domains -%}
---
title: your own domain
description: show your site at a name you own, like blog.example.com.
---

your site can be at a domain you have bought, too.

```sh
{{ ssh }} domain add blog.example.com
```

says which record to add where you manage that domain:

```text
blog.example.com    CNAME    {{ site }}
```

with your own name in place of `wren`. then `{{ ssh }} domain` looks for it, and says what is wrong if something is. a new
record can take some minutes.

once found, your site is at your domain. the first visit takes a few seconds, for the certificate. `{{ site }}` shows the
same, and readers of your feed see nothing new.

## a bare domain

`example.com` cannot have a CNAME, and ink does not take one yet. use `www.example.com`, and have your registrar send the
bare name there.

## if it stops

when the record goes away or points elsewhere for a while, ink stops serving your domain and says so at your next upload.
your site stays at `{{ site }}`, and the name is kept for you for some weeks.

## giving it back

```sh
{{ ssh }} domain remove
```

then delete the record.
{% endif %}
