# when a site has to go

a site on ink has no scripts and no forms, so nobody can ask for a password on one. it can still hold a picture that is not
theirs, a lie about somebody, or links to something bad.

## look first

ask for the exact address of the page. open it, and keep a copy of the page and of the message you got.

**not if it shows the abuse of a child.** do not save it or pass it on, since that can be a crime too. close the site, and go to the police.

for most reports a word to
the writer is enough, and `ink-server writers` says who let them in, if you do not know them.

there is no way yet to take down one page of a site. you ask the writer, or you close all of it.

## take it down

```sh
ink-server writers close wren
systemctl start ink-backup.service
```

the site is gone at once, and `wren` can send nothing more. what they sent is still there for you to look at, in
`/var/lib/ink/writers/wren/folder`. the second line makes a new backup in which they are closed. from an older one, a restore would bring the site back.

| command | what it does |
|---|---|
| `ink-server writers reopen wren` | it was a mistake. the site is built again |
| `ink-server writers delete wren` | deletes all they sent, for good; their name stays in `host.log`. start a backup after this too |

nobody else gets the name, and their keys get no other one. the backups have what they sent for about two months more.

their invites stay with whoever used them. look at those people too.

## an order from a court or the police

it has to be in writing. ask a lawyer before you hand anything out, and do not delete what it is
about. close the site instead of deleting it, then nothing of it is lost.

what you could be asked for is little: a name, who invited them, public keys, what they sent, and the addresses they connected
from in the last two weeks. ink does not know who reads what.

## tell the writer

say what you took down, why, and how they can answer. ink tells them only that they are closed, when they connect. in the eu
you may have to give them the reason.
