#!/bin/sh
# linux-start.sh <timer> <game> [arguments of the game]...
# Starts the game, and then becomes the timer. This way the timer is the parent of the game, and Linux lets it read the memory of the game.
[ $# -ge 2 ] || { echo "usage: $0 /path/to/LiveSplitOne /path/to/factorio/bin/x64/factorio" >&2; exit 1; }
timer=$1; shift
for f in "$timer" "$1"; do command -v "$f" >/dev/null || { echo "$0: cannot run $f" >&2; exit 1; }; done
"$@" &
exec "$timer"
