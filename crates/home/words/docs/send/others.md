---
title: small ways
description: one file, a pipe, or a look around with sftp.
---

| you type | what happens |
|---|---|
| `{{ scp }}` | sends one file |
| `echo "# hi" \| {{ ssh }} hi.md` | makes a file of what comes out of the pipe |
| `{{ sftp }}` | lets you look around, move and delete things by hand |

windows powershell spoils accents in a pipe, so send a file from there.

## other programs

anything that speaks `scp` or `sftp` will do. these were tried:

| program | what to know |
|---|---|
| `scp` and `sftp` on windows 10 and 11 | nothing to install |
| FileZilla, WinSCP | pick sftp, and your key; not scp in WinSCP, which does not work here |
| PuTTY's `pscp` and `psftp` | your key as a `.ppk` file; `pscp` gets everything back with a star, `/*`, and not with `/` alone |
| `rclone`, `lftp` | `rclone copy` and `lftp mirror -R` send what is new; `rclone sync` and `mirror -R --delete` also delete here what you deleted at home |
| `curl` | `sftp://` and `scp://` both |
| `sshfs` | your folder as a disk; the site follows when you save |
| `openrsync` | the rsync of BSD, with `--delete` too |
| a GitHub Action | one that runs `rsync`; one that unpacks an archive here cannot work |

most of these show little of what ink says. WinSCP, `rclone`, `lftp` and `curl` say all went well even when the top of a post is
broken and it is not on the site. `{{ ssh }} status` tells you.
