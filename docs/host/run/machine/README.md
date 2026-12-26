# a machine of its own

this is for debian 13, with nothing else on the machine. it takes about an hour, and most of that is waiting. type everything as
root (`sudo -i`), unless it says otherwise.

1. [install](install.md): build `ink-server`, and let a script set up the rest.
2. [free port 22](ssh.md): writers get it, so your own ssh moves to another port.
3. [a certificate](certificate.md) for your domain and every name under it.
4. [a volume for builds](volume.md), if you let in people you do not know.
5. [start](start.md), and make the first invite.

then set up [the backup](../../care/backup/README.md), before anyone else signs up.

`deploy/prepare` does step 1 and is short enough to read. on another system, read it and do the same by hand.
