# writers

## they lost their key

somebody with a second computer in use adds the new one themselves, as `/docs/care/computers/` says. if they lost the only one, they send
you the line that is in the `.pub` file of a new key. **make sure it is them**, over something other than the mail it came with. then:

```sh
ink-server keys add wren "ssh-ed25519 AAAA... wren@home"
```

the name of a file with the key in it, `wren.pub`, does as well. from there they see the lost one with `ssh example.com keys`, and remove it with `ssh example.com keys remove <name>`. `ink-server keys`
lists all keys, and `ink-server keys remove SHA256:...`, as it is in that list, removes one for you.

## they need more room

```sh
ink-server writers room wren 1GiB
```

without a size they have the same as everyone again. less works too: what is there stays up, and they can send nothing more until
they are below it.

## they want what they sent

they can fetch it themselves with `scp` or `rsync`. for somebody who is closed or has no key, this puts all of it into one file:

```sh
tar -C /var/lib/ink/writers/wren -czf wren.tar.gz folder
```

## they want to leave

they do it themselves, with `ssh example.com leave`. their files, invites and keys are deleted, and a new backup without them
is made within ten minutes. the backups from before hold their files for about two months more, so that is the answer when
somebody asks if it is all gone. nobody else ever gets the name, so old links never lead to a stranger.

somebody who comes back gets their old name with `ink-server writers reopen wren`, and a key with `keys add`. the files are gone.
