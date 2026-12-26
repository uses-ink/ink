# settings

`/etc/ink/ink.toml` has every setting in it, with what it does and what it is when you say nothing. take the `#` away from a line and
change it. one that no page here names is for the odd case, and can stay as it is. every command of `ink-server` reads that file by
itself. then:

```sh
ink-server check
systemctl restart ink
```

a restart lets people who are sending something finish, for ten seconds. sites stay up while they are built again.

- [what people may use](limits.md): room, files, keys, invites.
- [what the machine gives](machine.md): memory, disk, builds, the log.

## three ways to say it

| | for `idle` under `[ssh]` |
|---|---|
| in the file | `idle = "5m"` |
| as a variable | `INK_SSH_IDLE=5m` |
| typed | `ink-server run --ssh.idle 5m` |

what you type wins over a variable, and a variable over the file. sizes are like `50MiB` and times like `10m`.

a setting ink does not know stops the start. a limit with a typo would be no limit. `ink-server run --help` lists all of them.

## where people can reach you

```toml
contact = "mailto:hello@example.com"
```

your pages show it to whoever has no invite. it can be a page too. set it before you tell anyone about your server.
