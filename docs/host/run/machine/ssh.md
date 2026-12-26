# free port 22

writers type `ssh example.com`, which goes to port 22. your own ssh moves to port 2200 first.

a mistake here can lock you out. so find out how you get in without ssh, on the console of whoever rents you the machine, and log in
there once with a password (`passwd <you>`). keep the session you have open until the end.

## let it listen on both

```sh
printf 'Port 22\nPort 2200\nPasswordAuthentication no\nKbdInteractiveAuthentication no\n' > /etc/ssh/sshd_config.d/10-ink.conf
sshd -t && systemctl reload ssh
```

in a new terminal at home, `ssh -p 2200 <you>@<address>` has to work before you go on.

## start the firewall

the first line turns the firewall off again after five minutes, in case you wrote down the wrong address:

```sh
systemd-run --on-active=5min --unit=ink-undo nft delete table inet ink
systemctl enable nftables && systemctl restart nftables
```

log in on port 2200 from a new terminal once more. if that works:

```sh
systemctl stop ink-undo.timer
```

if your provider has a firewall too, open 22, 80, 443 and 2200 there.

## leave port 22

```sh
printf 'Port 2200\nPasswordAuthentication no\nKbdInteractiveAuthentication no\n' > /etc/ssh/sshd_config.d/10-ink.conf
sshd -t && systemctl reload ssh
ss -tlnp
```

nothing listens on port 22 now, and you can still log in on 2200.

if your address at home changes, the firewall keeps you out. use the console, put the new address in `/etc/nftables.conf`, and type
`systemctl restart nftables`.
