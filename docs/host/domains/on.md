# turn it on

1. give caddy the two files, from the `deploy` folder:

   ```sh
   install -d /etc/caddy/ink
   install -m 644 domains.global domains.site /etc/caddy/ink/
   ```

2. in `/etc/ink/ink.toml`, say where caddy asks before it gets a certificate. the same address is in `domains.global`.

   ```toml
   [domains]
   listen = "127.0.0.1:8081"
   ```

3. `systemctl restart ink.service caddy.service`

## keep the names safe if you lose the address

your address may belong to somebody else one day, while cnames still lead to it. a record in your dns can say that only your account may
get certificates for them. after the first certificate, find the account:

```sh
jq -r .location /var/lib/caddy/.local/share/caddy/acme/*/users/*/*.json
```

put it as `account` under `[domains]`, and restart ink. its log names the record to publish on `*.example.com`, which looks like this:

```
CAA 0 issue "letsencrypt.org; accounturi=https://..."
```

the key of that account is in your backup. without it, a restored machine could get no certificates while the record is there.

## off again

take the `listen` line out, then:

```sh
rm /etc/caddy/ink/domains.global /etc/caddy/ink/domains.site
systemctl restart ink.service caddy.service
```

sites are only at `<name>.example.com` from then on. leave the caa record as long as cnames of writers lead to you.
