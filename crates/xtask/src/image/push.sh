# A repository with a picture kept by Git LFS, pushed with the real client, which must be told what works; and both of
# those ways tried. `$PORT` is where the server is, and `/key` a key of wren.
set -eu
cp /key /tmp/key
chmod 600 /tmp/key
export GIT_SSH_COMMAND="ssh -F none -p $PORT -i /tmp/key -o IdentitiesOnly=yes -o StrictHostKeyChecking=no -o UserKnownHostsFile=/dev/null"
export GIT_AUTHOR_NAME=wren GIT_AUTHOR_EMAIL=wren@localhost GIT_COMMITTER_NAME=wren GIT_COMMITTER_EMAIL=wren@localhost
git lfs install --skip-repo >/dev/null

blog() {
    git init -q -b main "/tmp/$1"
    cd "/tmp/$1"
    git lfs track '*.txt' >/dev/null
    echo "kept by $1" >_note.txt
    echo "# $1" >"$1.md"
    git add -A
    git commit -qm one
    git remote add ink 127.0.0.1:/
}

# What the server takes is there for the next one, so each way begins with it forgetting.
blog export
if git push ink main >/tmp/said 2>&1; then
    echo "a push with Git LFS was taken"
    exit 1
fi
grep -q 'git lfs migrate export --include="\*" --everything' /tmp/said || { cat /tmp/said; exit 1; }
git lfs migrate export --include="*" --everything >/dev/null
git push -q --force ink main

blog untrack
git lfs untrack '*.txt' >/dev/null
git add --renormalize .
git commit -qm two
git push -q --no-verify --force ink main
