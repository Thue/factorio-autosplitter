#!/bin/bash
# timer.sh <LiveSplitOne program> <install>: a short run with the real LiveSplit One, which is a parent process of the game, so that it may read
# its memory without more rights. With APART=1 it is not, so the timer needs: sudo setcap cap_sys_ptrace=+eip <program>. With FIELDS=1 it tests the build with fields. With WASM=<file> it tests that file. With FORGET=1 nobody splits by hand, so that segment must be skipped. About a minute. It has a hidden display and settings of its own. Look at work/timer-<version>/timer-*.png.
T=$(realpath "$1") || exit 1; I=$2; cd "$(dirname "$0")"; v=$("$I/bin/x64/factorio" --version | sed -n 's/^Version: \([0-9.]*\) .*/\1/p')
n=timer-$v; W=$(realpath ../work)/$n; X=${KIT:-~/factorio-replay-freecam-dev}/cache/x/r/usr; mkdir -p $W/data/livesplitone $W/cache $W/config
rm -f $W/{game.txt,host.txt,result.txt} $W/*.png $W/achievements*.dat
[ -f $W/atlas-cache.dat ] || for o in ../work/*-$v; do [ -f $o/atlas-cache.dat ] && cp $o/{atlas,crop}-cache.dat $W/ && break; done
: > $W/host.txt
cp "${WASM:-../target/${FIELDS:+fields/}wasm32-wasip1/release/factorio_autosplitter.wasm}" $W/ || exit 1
python3 make_splits.py $([ -n "$FIELDS" ] && echo fields || echo timer) $W $W/factorio_autosplitter.wasm /mnt$W | grep -q 3 || exit 1
echo "{\"version\":1,\"settings\":{\"language\":\"en\",\"theme\":\"dark\",\"hardware_acceleration\":false,\"always_on_top\":false,\"save_on_reset\":false},\"hotkeys\":{},\"integrations\":{\"speedrun_com\":false,\"the_run_gg\":{\"upload_key\":\"\",\"live_tracking\":false,\"stats_uploading\":false}},\"window_size\":{\"width\":300,\"height\":400},\"splits\":{\"current\":\"$W/splits.lss\",\"history\":{}},\"layouts\":{\"current\":null,\"history\":[]}}" > $W/data/livesplitone/config.json
D=$((60 + RANDOM % 30)); L="env LD_LIBRARY_PATH=$X/lib/x86_64-linux-gnu DISPLAY=:$D"
$L $X/bin/Xvfb :$D -screen 0 500x600x24 -nolisten tcp 2>/dev/null & XV=$!; sleep 1
# ../linux-start.sh starts the game and then becomes the timer
[ "$APART" = 1 ] && { python3 lab.py start "$I" $n > $W/lab.txt 2>&1 & }
( export XDG_DATA_HOME=$W/data XDG_CACHE_HOME=$W/cache XDG_CONFIG_HOME=$W/config DISPLAY=:$D WAYLAND_DISPLAY=; [ "$APART" = 1 ] && exec "$T"; exec ../linux-start.sh "$T" python3 lab.py start "$I" $n ) > $W/timer.txt 2>&1 & TP=$!; echo $TP > $W/timer.pid
trap 'kill $TP $XV; python3 lab.py stop '$n EXIT
for ((i=0;i<300;i++)); do grep -qs 'Factorio initialised' $W/game.txt && break; sleep .2; done; sleep 1
{ cat helpers.py; echo "TD=':$D'"; cat <<'P'
def see(n): time.sleep(.6); subprocess.run(['import', '-window', 'root', f'{W}/timer-{n}.png'], env=dict(env, DISPLAY=TD)); print(n)
def parents(p):
    o = []
    while p > 1: o.append(p); p = int(open(f'/proc/{p}/stat').read().rsplit(')', 1)[1].split()[1])
    return o
T = int(open(W + '/timer.pid').read())
print('the timer is a parent of the game:', T in parents(game.pid), '; its rights:', [l.split()[1] for l in open(f'/proc/{T}/status') if l.startswith('CapEff')])
menu(); generator(); see('0-map-generator')
click(819, 139); see('1-dice'); time.sleep(2); click(819, 139); see('2-dice-again')
click(760, 709, 'InGame'); skip()
lua('p.force.technologies["automation"].researched=true return 1'); see('3-tech')
if not os.environ.get('FORGET'): subprocess.run([XR + '/bin/xdotool', 'key', 'KP_1'], env=dict(lib, DISPLAY=TD)); see('4-by-hand')
lua('game.set_game_state{game_finished=true,player_won=true,can_continue=true,victorious_force=p.force} return 1'); see('5-victory')
P
} > $W/all.py
WAIT=100 python3 lab.py run $n $W/all.py | tee $W/result.txt; cat $W/timer.txt | tail -20
