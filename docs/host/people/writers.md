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

they can fetch it themselves with `scp` or `rsync`. for somebody who is closed or has no key, or who asks for all you have of them:

```sh
ink-server writers export wren > wren.tar
```

you can run it while the server runs and they send; what arrives at that moment may or may not be in it. `wren/folder`
is what they sent, and `wren/repo` what they pushed with git. beside those are `wren/keys`, their public keys with the
names of their computers, and what ink knows of them: `who`, `reads` and `domain`. `wren/README` says all this to
whoever you give the file to, and how to go on without your server. earlier versions that only `undo` has are not in it.

their uploads wait while it is set aside, not while it is written. with 100,000 files that was about 6 seconds on a
32-core machine, and one try that came meanwhile waited 14; after 10 an upload is refused and has to be tried again. a
warning about a key file that cannot be read means one of their keys may be missing from `wren/keys`.

in containers it is `podman exec ink ink-server writers export wren > wren.tar`, without `-t`. if it ends with an error,
the file is not all of it. `host.log` says `began to export wren` before the first byte and `exported wren` after the
last.

## they want to leave

they do it themselves, with `ssh example.com leave`. their files, invites and keys are deleted, and a new backup without
them is made within ten minutes. the backups from before hold their files for about two months more, so that is the
answer when somebody asks if it is all gone. nobody else ever gets the name, so old links never lead to a stranger. for
the same reason the name is kept, and it stays in `host.log` too where you did something to their account;
[care](../care/README.md) says how to take a line out.

somebody who comes back gets their old name with `ink-server writers reopen wren`, and a key with `keys add`. the files are gone.
