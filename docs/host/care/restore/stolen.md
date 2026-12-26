# somebody was in your machine

then they may have everything on it: the key of your server, what people sent, drafts too, the token of your bucket and the one
for dns.

1. **throw away the tokens** at your dns and your bucket, and make new ones. this is first, because it stops them from doing more.
2. **set up a new machine.** do not clean the old one, you cannot know what they left.
3. **take a backup from before they came.** they had the token, so the newest one may be theirs. the days are in
   [an older day](older.md).
4. **give the server a new key**, before you start it:

   ```sh
   rm /var/lib/ink/host_key
   ```

5. look who is there now, with `ink-server writers` and `ink-server keys`, close the writers and remove the keys you do not know.
6. use a new password for the backup, in a new bucket.

if only the key of the server got out, step 4 is all: stop ink, delete the file, start it again.

## tell people

their ssh will refuse the new key, and say that somebody may be listening. that is right, and they have to hear from you
what happened. the new fingerprint is on the page in your own docs for when ssh lets nobody in, `https://example.com/docs/help/key/`, and as root you get it with:

```sh
ssh-keyscan -t ed25519 example.com | ssh-keygen -lf -
```

each writer compares it, then types `ssh-keygen -R example.com` and connects again.

ink knows no mail address of anyone, so write to people the way you know them, or put it on a page. tell them what was on the
machine: their name, their public keys, every file they sent, and from where they connected in the last two weeks. in the eu you
may have to tell the authority for data protection within 72 hours.
