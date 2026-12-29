#!/bin/bash
# test.sh                      everything on Windows, in the VM, about 7 minutes: 2.0.77 and 2.1.28, and once with the name that Steam gives the game
# test.sh <part> <version>...  one part (splits, blueprint, order, rocket) with these versions
# One at a time, as it uses the mouse of the VM. Results: work/vm/<part>-<version>.txt, with screenshots in the folder of the same name.
# VM=<name> is the VirtualBox VM. It must run and be unlocked. What must be in it: see NOTES.md.
cd "$(dirname "$0")"; export VM=${VM:-Windows 10 (bigger C)}; S=$(realpath ../..)/work/vm; mkdir -p "$S"
[ -f "$S/LiveSplit.zip" ] || { echo "$S/LiveSplit.zip is missing: the release of LiveSplit, from https://github.com/LiveSplit/LiveSplit/releases" >&2; exit 1; }
(cd ../.. && ~/.cargo/bin/cargo build --release -q) || exit 1
cp agent.ps1 starter.ps1 "$S/"; rm -f "$S"/{quit,start,ping}.txt
VBoxManage sharedfolder add "$VM" --name asplit --hostpath "$S" --transient || exit 1
trap 'touch "$S/quit.txt"; sleep 1; rm -f "$S"/{quit,start,ping}.txt; VBoxManage sharedfolder remove "$VM" --name asplit --transient' EXIT
echo 'Start this in the VM (Win+R):  powershell -ExecutionPolicy Bypass -File \\VBoxSvr\asplit\starter.ps1'
touch "$S/ping.txt"; for ((i=0;i<600;i++)); do [ -f "$S/ping.txt" ] || break; sleep .2; done   # the starter deletes it
[ -f "$S/ping.txt" ] && { echo "nothing was started in the VM" >&2; exit 1; }
bad=0
one() { # part, version, name of the game
  local r=$S/$1-$2.txt; EXE=${3:-factorio.exe} timeout 150 python3 windows.py "$2" "$1" > "$r" 2>&1 || echo "FAIL windows.py ended with $?" >> "$r"
  local n=$(grep -c '^ok' "$r") f=$(grep -c '^FAIL\|^Traceback' "$r"); echo "$n ok, $f failed: $1 $2 ${3:-}"; grep -A20 '^FAIL\|^Traceback' "$r"
  [ "$n" -gt 0 ] && [ "$f" = 0 ] || bad=1; }
if [ $# -gt 0 ]; then p=$1; shift; for v in "$@"; do one "$p" "$v" $EXE; done; else
  one order 2.1.28 Factorio.exe; one order 2.0.77; for p in splits blueprint rocket; do one $p 2.1.28; one $p 2.0.77; done; fi
exit $bad
