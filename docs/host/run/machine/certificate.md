# a certificate

one certificate for `example.com` and `*.example.com`. this is for a zone at cloudflare. for another one, install its certbot plugin
(`apt search python3-certbot-dns`) and use its options.

make a token that may edit this zone and nothing else, and put it in a file:

```sh
(umask 077; cat > /etc/ink/cloudflare.ini)
```

type `dns_cloudflare_api_token = <the token>`, then ctrl-d. then:

```sh
D=example.com
certbot certonly --dns-cloudflare --dns-cloudflare-credentials /etc/ink/cloudflare.ini -d "$D" -d "*.$D" \
  --deploy-hook /etc/letsencrypt/renewal-hooks/deploy/ink
ls -l /etc/ink/tls
```

there are two files of the group `caddy`. certbot renews the certificate by itself, and the hook gives caddy each new one. if the
files are not there, run the hook by hand:

```sh
RENEWED_LINEAGE=/etc/letsencrypt/live/$D /etc/letsencrypt/renewal-hooks/deploy/ink
```
