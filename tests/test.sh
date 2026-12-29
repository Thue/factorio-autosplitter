#!/bin/bash
# test.sh                     everything, about 2 minutes: 2.0.77 and 2.1.28, and two versions that must be refused
# T=<folder> test.sh ...     builds there, not in target/, which a timer may be using
# test.sh <part> <install>... one part (splits, blueprint, order, rocket, refuse) with these versions, two at a time
# The games run on hidden displays with settings and saves of their own in work/. Results: work/<part>-<version>/result.txt, with screenshots.
cd "$(dirname "$0")"; L=${GAMES:-~/local}; W0=$PWD/../work; mkdir -p $W0; T=${T:-$PWD/../target}
python3 -c '[compile(open(f).read(), f, "exec") for f in ("lab.py", "helpers.py", "splits.py", "blueprint.py", "order.py", "rocket.py", "refuse.py", "make_splits.py", "windows/windows.py")]' || exit 1
(cd .. && ~/.cargo/bin/cargo build --release -q --target-dir $T && ~/.cargo/bin/cargo build --release -q --features fields --target-dir $T/fields) && (cd host && ~/.cargo/bin/cargo build -q && ~/.cargo/bin/cargo test -q 2>&1 | grep "test result\|FAILED\|panicked") || exit 1
one() { # part, install
  local v=$("$2/bin/x64/factorio" --version | sed -n 's/^Version: \([0-9.]*\) .*/\1/p') n W
  n=$1-$v; W=$W0/$n; mkdir -p $W
  rm -f $W/{game.txt,pid,host.txt,result.txt,stuck.png,blueprint-storage*.dat} $W/achievements*.dat $W/saves/_autosave-test.zip   # it must start without achievements, saves and blueprints
  # the big caches of the graphics are the same for all parts
  [ -f $W/atlas-cache.dat ] || for o in $W0/*-$v; do [ -f $o/atlas-cache.dat ] && cp $o/{atlas,crop}-cache.dat $W/ && break; done
  local s=$(python3 make_splits.py $1 $W); cat helpers.py $1.py > $W/all.py
  host/target/x86_64-unknown-linux-gnu/debug/host $T/wasm32-wasip1/release/factorio_autosplitter.wasm $W/splits.lss $s -- python3 lab.py start "$2" $n > $W/host.txt 2>&1 &
  for ((i=0;i<300;i++)); do grep -qs 'Factorio initialised' $W/game.txt && break; sleep .2; done; sleep 1
  WAIT=100 python3 lab.py run $n $W/all.py > $W/result.txt 2>&1 || echo 'FAIL no answer' >> $W/result.txt
  python3 lab.py stop $n; wait
  echo "$(grep -c '^ok' $W/result.txt) ok, $(grep -c '^FAIL\|^Traceback' $W/result.txt) failed: $1 $v"; grep -A20 '^FAIL\|^Traceback' $W/result.txt; }
part() { local p=$1; shift; for d in "$@"; do while [ $(jobs -rp | wc -l) -ge 2 ]; do wait -n; done; one $p "$d" & done; }
{ if [ $# -gt 0 ]; then part "$@"; else
  part splits $L/factorio_before_2.1 $L/factorio; part blueprint $L/factorio_before_2.1 $L/factorio; part order $L/factorio_before_2.1 $L/factorio; part rocket $L/factorio_before_2.1 $L/factorio; part refuse $L/factorio2_old $L/factorio_test; fi; wait; } | tee $W0/summary.txt
! grep -q 'FAIL\|Traceback' $W0/summary.txt
