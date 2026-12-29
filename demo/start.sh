#!/bin/bash
# start.sh <LiveSplitOne> <Factorio folder>: starts the game and then the timer, like ../linux-start.sh, for a recording with the mod autosplitter-demo.
# The game shows the popup of an achievement only once. So it plays with an empty list of achievements for modded games, and gets the real one back when it is closed.
[ $# = 2 ] && [ -x "$1" ] && [ -x "$2/bin/x64/factorio" ] || { echo "usage: $0 /path/to/LiveSplitOne /path/to/factorio" >&2; exit 1; }
A=$2/achievements-modded.dat; B=$A.before-demo
pgrep -f "^$2/bin/x64/factorio" > /dev/null && { echo "Factorio is running already: close it first" >&2; exit 1; }
# if it is there already, the last demo did not end normally, and that is the real one
if [ ! -e "$B" ]; then if [ -e "$A" ]; then mv "$A" "$B" || exit 1; fi; else rm -f "$A"; fi
(
  trap : INT TERM HUP   # Ctrl+C ends the game, but not this
  "$2/bin/x64/factorio" & game=$!
  while kill -0 $game 2>/dev/null; do wait $game; done
  [ -e "$B" ] && mv -f "$B" "$A"
) &
exec "$1"
