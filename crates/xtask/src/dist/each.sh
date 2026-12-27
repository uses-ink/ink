#!/bin/sh
# each.sh: what cargo-zigbuild takes for cargo while it tests, so that each test has a process of its own, as everywhere else.
[ "$1" = test ] || exec cargo "$@"
shift
exec cargo nextest run "$@"
