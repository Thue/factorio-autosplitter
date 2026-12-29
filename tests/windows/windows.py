#!/usr/bin/env python3
"""windows.py <2.0.77|2.1.28> <part> : runs a part of the tests (splits, blueprint, order) in the Windows VM, with the real LiveSplit. About a minute.
Needs the VM running and unlocked, with the shared folder connected: see connect.sh. In the VM, everything is in E:\\autosplit; the installations are E:\\factorio20 and 21."""
import os, sys, time, struct, subprocess, shutil, glob
H = os.path.dirname(os.path.abspath(__file__)); ROOT = H + '/../../work/vm'; VM = os.environ.get('VM', 'Windows 10 (bigger C)')
version, part = sys.argv[1:3]; k = version[0] + version[2]; V = version[:3]
W = f'{ROOT}/{part}-{version}'; R = rf'\\VBoxSvr\asplit\{part}-{version}'; E = rf'E:\autosplit\{part}{k}'
PDB = os.environ.get('KIT', os.path.expanduser('~/factorio-replay-freecam-dev')) + f'/cache/win/{version}/syms'
def write(f, s): open(f, 'w', newline='').write(s)
os.makedirs(W, exist_ok=True)
for f in glob.glob(W + '/*'): os.remove(f)
subprocess.run([sys.executable, H + '/../make_splits.py', part, W], check=True)
write(W + '/data.lua', open(H + '/../mod/data.lua').read()); write(W + '/control.lua', open(H + '/../mod/control.lua').read())
write(W + '/info.json', '{"name":"as-test","version":"1.0.0","title":"test","author":"t","factorio_version":"%s","dependencies":["base"]}' % V)
write(W + '/mod-list.json', '{"mods":[{"name":"base","enabled":true},{"name":"space-age","enabled":false},{"name":"quality","enabled":false},{"name":"elevated-rails","enabled":false}]}')
write(W + '/cfg.ini', f'''; version=12
[path]
read-data=__PATH__executable__/../../data
write-data={E}
[general]
locale=en
[other]
check-updates=false
enable-crash-log-uploading=false
[interface]
show-tips-and-tricks-notifications=false
[graphics]
full-screen=false
graphics-quality=low
video-memory-usage=low
cache-sprite-atlas=true
[sound]
master-volume=0
''')
shutil.copy(H + '/../../target/wasm32-wasip1/release/factorio_autosplitter.wasm', W)
write(W + '/settings.cfg', '<?xml version="1.0" encoding="UTF-8"?><Settings version="1.8.17"><WarnOnReset>False</WarnOnReset><CheckForUpdatesOnStartup>False</CheckForUpdatesOnStartup><RecentLayouts/></Settings>')
wasi = E.replace('E:', '/mnt/e').replace('\\', '/')
d = open(H + '/../../work/vm/DefaultLayout.lsl', encoding='utf-8-sig').read()
write(W + '/layout.lsl', d.replace('</Components>', f'<Component><Path>LiveSplit.AutoSplittingRuntime.dll</Path><Settings><Version>1.0</Version><ScriptPath>{E}\\factorio_autosplitter.wasm</ScriptPath><CustomSettings><Setting id="splits" type="string" value="{wasi}/splits.lss" /></CustomSettings></Settings></Component></Components>'))
n = [0]
def ps(code, wait=30, box=None):
    n[0] += 1; f = f'{W}/c{n[0]:05}'; write(f + '.t', code); os.rename(f + '.t', f + '.ps1')
    for _ in range(int(wait / .02)):
        if os.path.exists(f + '.out'): s = open(f + '.out', encoding='utf-8-sig').read(); os.remove(f + '.out'); return s
        time.sleep(.02)
    raise Exception('no answer from the VM: ' + code[:100])
# the helper of connect.sh starts our agent
b = f'{ROOT}/start.t'; write(b, R); os.rename(b, ROOT + '/start.txt')
assert ps('1 + 1') == '2'
print(ps(rf'''$e = '{E}'; mkdir $e\mods\as-test, $e\saves -Force | Out-Null; rm $e\achievements*.dat, $e\blueprint-storage*.dat, $e\saves\_autosave-test.zip, $e\factorio-current.log -EA 0
if (-not (Test-Path E:\autosplit\LiveSplit\LiveSplit.exe)) {{ Expand-Archive \\VBoxSvr\asplit\LiveSplit.zip E:\autosplit\LiveSplit }}
if (Test-Path E:\autosplit\LiveSplit\LiveSplit.Register.exe) {{ ren E:\autosplit\LiveSplit\LiveSplit.Register.exe LiveSplit.Register.off }}   # it asks for administrator rights at each start
$c = 'E:\autosplit\LiveSplit\LiveSplit.exe.config'; $t = [IO.File]::ReadAllText($c)   # no network, or it asks about updates
if ($t -notmatch 'defaultProxy') {{ [IO.File]::WriteAllText($c, $t.Replace('</configuration>', '<system.net><defaultProxy><proxy proxyaddress="http://127.0.0.1:9" bypassonlocal="false" /></defaultProxy></system.net></configuration>')) }}
$s = '{R}'; cp $s\cfg.ini, $s\splits.txt, $s\layout.lsl, $s\splits.lss, $s\factorio_autosplitter.wasm $e; cp $s\data.lua, $s\control.lua, $s\info.json $e\mods\as-test; cp $s\mod-list.json $e\mods; cp $s\settings.cfg E:\autosplit\LiveSplit
[A]::port = 20500; $global:ls = Start-Process E:\autosplit\LiveSplit\LiveSplit.exe "-s $e\splits.lss -l $e\layout.lsl" -WorkingDirectory E:\autosplit\LiveSplit -PassThru
$global:game = Start-Process E:\factorio{k}\bin\x64\{os.environ.get("EXE", "factorio.exe")} "--config $e\cfg.ini --window-size 1280x830 --enable-lua-udp 20500" -PassThru; "started $($ls.Id) $($game.Id)"''', 90))
LOG = E + r'\factorio-current.log'
def log(): return ps(f"[A]::All('{LOG}')")
base = 0
def rd(a, n):
    s = ps(f'[A]::Read({a}, {n})')
    if s == 'error': raise OSError(hex(a))
    return bytes.fromhex(s)
def q(a): return struct.unpack('<Q', rd(a, 8))[0]
def cstr(a): d = rd(a, 32); m, r = struct.unpack('<2Q', d[16:]); return (d[:m] if r < 16 else rd(struct.unpack('<Q', d[:8])[0], m)).decode('utf8', 'replace') if m < 4096 else '?'
SYM = {}
for l in open(PDB, encoding='latin1'):
    a, s = l.rstrip('\n').split(' ', 1)
    if s.startswith('??_7In') and s.endswith('@@6B@'): SYM['vtable for ' + s[4:-5]] = int(a, 16) - 16
    if s.startswith('?global@@3'): SYM['global'] = int(a, 16)
def sym(s): return base + SYM[s]
VK = {'Tab': 9, 'Escape': 27, 'ctrl': 17, 'shift': 16}
def key(s, down): return f"[A]::Key({VK.get(s) or ord(s.upper())}, ${str(down).lower()})"
def x(*cs):
    o = []
    for c in cs:
        c = c.split(); a = c[0]
        if a == 'mousemove': o.append(f'[A]::Move({c[1]}, {c[2]})')
        if a == 'click': o += [f'[A]::Button({c[1]}, $true)', 'Start-Sleep -m 50', f'[A]::Button({c[1]}, $false)']
        if a in ('mousedown', 'mouseup'): o.append(f"[A]::Button({c[1]}, ${str(a == 'mousedown').lower()})")
        if a in ('keydown', 'keyup'): o.append(key(c[1], a == 'keydown'))
        if a == 'key': s = c[1].split('+'); o += [key(i, True) for i in s] + ['Start-Sleep -m 50'] + [key(i, False) for i in reversed(s)]
        if a == 'type':
            for i in c[-1]: o += [key(i, True), 'Start-Sleep -m 30', key(i, False), 'Start-Sleep -m 30']
    ps('; '.join(o) + '; ""')
def shot(name):
    f = f'{ROOT}/s{os.getpid()}.png'; subprocess.run(['VBoxManage', 'controlvm', VM, 'screenshotpng', f], check=True)
    os.rename(f, f'{W}/{name}.png')
def lua(code, wait=3): return ps(f"[A]::Lua('{LOG}', '{code.replace(chr(39), chr(39) * 2)}', {int(wait * 1000)})")
try:
    for _ in range(240):
        try:
            if 'Factorio initialised' in log(): break
        except Exception: pass
        time.sleep(.5)
    else: raise Exception('the game does not start')
    time.sleep(2); base = int(ps('[A]::Attach($game.Id)')); print('window at', ps('[A]::Origin()')); ps(rf"[A]::Watch('{R}'); ''"); 
    for _ in range(110):
        if os.path.exists(W + '/host.txt'): break
        time.sleep(.2)
    print(open(W + '/host.txt').read().strip()); assert 'connected' in open(W + '/host.txt').read()
    over = "\ndef newest(): return q(q(q(q(sym('global')) + 0x168) + 0x278) - 8)\ndef top():\n    try: return NAMES.get(q(newest()), '?')\n    except Exception: return None\ndef status(): return ps(\"[A]::Ask('getcustomvariablevalue Factorio autosplitter', 3000)\")\ndef seed(): return cstr(q(newest() + 0x10) + (0x9f78 if V == '2.1' else 0x9f98))\n"
    h = open(H + '/../helpers.py').read()
    exec(compile(h + over + open(f'{H}/../{part}.py').read(), part, 'exec'), globals())
except Exception:
    import traceback; traceback.print_exc(file=sys.stdout); shot('stuck')
finally:
    ps("Stop-Process $game.Id, $ls.Id -Force -EA 0; ''"); write(W + '/stop', '')
