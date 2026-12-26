# a second copy at home

the lock counts from the day a file was written. what never changes, like the key of the server, is in files much older than 28
days, and whoever has your machine could delete those. so a computer at home fetches a copy each hour, and your server cannot reach it.

make another token for the bucket, one that only reads. on the computer at home, as yourself, in `~/.config/ink/copy.env` with mode
600:

```sh
RESTIC_FROM_REPOSITORY=s3:https://<account>.eu.r2.cloudflarestorage.com/<bucket>
RESTIC_FROM_PASSWORD=<of the bucket>
RESTIC_REPOSITORY=<a folder at home>
RESTIC_PASSWORD=<another one>
AWS_ACCESS_KEY_ID=<of the token that reads>
AWS_SECRET_ACCESS_KEY=<of the token that reads>
AWS_DEFAULT_REGION=auto
```

then, from the top of the repository:

```sh
install -D -m 644 -t ~/.config/systemd/user deploy/ink-copy.service deploy/ink-copy.timer
systemctl --user daemon-reload
systemd-run --user --pipe --wait -p EnvironmentFile=$HOME/.config/ink/copy.env restic init --copy-chunker-params
systemctl --user enable --now ink-copy.timer
systemctl --user start ink-copy.service
systemctl --user status ink-copy.service
```

a computer that is off fetches it when it is on again. `loginctl enable-linger` lets the timer run when you are not logged in.

the copy keeps 60 days. if someone empties the bucket, the next run fails and the copy stays as it is.
