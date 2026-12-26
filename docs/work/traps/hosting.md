# traps in hosting

- caddy's `http.log.error` holds the whole request, with readers' addresses. the caddyfile deletes that field.
- restic keeps owners as numbers, so what it restores belongs to whoever has that number on the new machine. `ink-restore` ends in a `chown` for that.
- many spellings parse to one domain name (soft hyphens, full-width letters, capitals, a final dot), and caddy 2.6 asks the authority for the spelling it was
  sent. trust what a stranger sent only through `Front::sent`.
