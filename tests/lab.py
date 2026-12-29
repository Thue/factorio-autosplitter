#!/usr/bin/env python3
"""lab.py start <install dir> <name> : runs Factorio on a hidden display, with settings and saves of its own, and stays its parent process, so
that its memory may be read. Python files put into <work>/<name>/in are run inside, their output is in the same name with .out.
lab.py run <name> <file.py>   : does that, and prints the output.   lab.py stop <name>
Inside the files: q(addr) u32 u8 cstr(addr of a std::string) sym(name) base, x('click 1', ..) for xdotool, shot(name), lua(code) with the test mod, G (kept between files)."""
import socket, os, sys, time, struct, subprocess, io, contextlib, traceback, signal
WORK = os.environ.get('LAB', os.path.dirname(os.path.dirname(os.path.abspath(__file__))) + '/work')
XR = os.environ.get('KIT', os.path.expanduser('~/factorio-replay-freecam-dev')) + '/cache/x/r/usr'
cmd, name = sys.argv[1], sys.argv[3] if sys.argv[1] == 'start' else sys.argv[2]
W = f'{WORK}/{name}'
if cmd == 'run':
    t = f'{W}/in/{time.time_ns()}'
    open(t + '.tmp', 'w').write(open(sys.argv[3]).read()); os.rename(t + '.tmp', t + '.py')
    for _ in range(int(os.environ.get('WAIT', '25')) * 10):
        if os.path.exists(t + '.out'): print(open(t + '.out').read(), end=''); sys.exit()
        time.sleep(.1)
    sys.exit('no answer')
if cmd == 'stop': os.kill(int(open(f'{W}/pid').read()), signal.SIGTERM); sys.exit()

os.makedirs(W + '/in', exist_ok=True); os.makedirs(W + '/saves', exist_ok=True); os.makedirs(W + '/mods', exist_ok=True)
for f in os.listdir(W + '/in'): os.remove(f'{W}/in/{f}')
open(W + '/pid', 'w').write(str(os.getpid()))
BIN = os.path.join(sys.argv[2], 'bin/x64/factorio')
open(W + '/cfg.ini', 'w').write(f'''; version=12
[path]
read-data=__PATH__executable__/../../data
write-data={W}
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
cache-sprite-atlas=true
[sound]
master-volume=0
''')
V = '2.0' if subprocess.run([BIN, '--version'], capture_output=True, text=True).stdout.startswith('Version: 2.0') else '2.1'
if os.environ.get('MOD', '1') == '1':
    M = W + '/mods/as-test'; os.makedirs(M, exist_ok=True)
    for f in ('data.lua', 'control.lua'): open(f'{M}/{f}', 'w').write(open(os.path.dirname(os.path.abspath(__file__)) + '/mod/' + f).read())
    open(M + '/info.json', 'w').write('{"name":"as-test","version":"1.0.0","title":"test","author":"t","factorio_version":"%s","dependencies":["base"]}' % V)
if not os.path.exists(W + '/mods/mod-list.json'):
    open(W + '/mods/mod-list.json', 'w').write('{"mods":[{"name":"base","enabled":true}' + ''.join(',{"name":"%s","enabled":false}' % m for m in ('space-age', 'quality', 'elevated-rails')) + ']}')
D = next(d for d in range(120 + os.getpid() % 40, 200) if not os.path.exists(f'/tmp/.X{d}-lock'))
PORT = 20000 + D
lib = dict(os.environ, LD_LIBRARY_PATH=XR + '/lib/x86_64-linux-gnu', DISPLAY=f':{D}')
xv = subprocess.Popen([XR + '/bin/Xvfb', f':{D}', '-screen', '0', '1280x830x24', '-nolisten', 'tcp'], env=lib, stderr=subprocess.DEVNULL)
time.sleep(1.5)
env = dict(os.environ, DISPLAY=f':{D}', WAYLAND_DISPLAY='', SDL_VIDEODRIVER='x11', SDL_VIDEO_DRIVER='x11', SDL_AUDIODRIVER='dummy', SDL_AUDIO_DRIVER='dummy', LP_NUM_THREADS='4', SteamAppId='427520')
game = subprocess.Popen(['nice', BIN, '--config', W + '/cfg.ini', '--window-size', '1280x830', '--enable-lua-udp', str(PORT)], env=env, stdout=open(W + '/game.txt', 'w'), stderr=subprocess.STDOUT)
def end(*_):
    for p in (game, xv):
        p.terminate()
        try: p.wait(10)
        except subprocess.TimeoutExpired: p.kill()
    sys.exit()
signal.signal(signal.SIGTERM, end)

SYM = {}
for l in subprocess.run(['nm', '-C', BIN], capture_output=True, text=True).stdout.splitlines():
    if l[:1] != ' ': SYM.setdefault(l[19:], int(l[:16], 16))
mem = open(f'/proc/{game.pid}/mem', 'rb', 0); G = {}
base = 0
def rd(a, n): mem.seek(a); return mem.read(n)
def q(a): return struct.unpack('<Q', rd(a, 8))[0]
def u32(a): return struct.unpack('<I', rd(a, 4))[0]
def u8(a): return rd(a, 1)[0]
def cstr(a): n = q(a + 8); return rd(q(a), n).decode('utf8', 'replace') if n < 4096 else '?'
def sym(n): return base + SYM[n]
def x(*cs):
    for c in cs: subprocess.run([XR + '/bin/xdotool'] + c.split(), env=lib)
def shot(n): subprocess.run(['import', '-window', 'root', f'{W}/{n}.png'], env=env)
def lua(code, wait=3):
    n = log().count('LUA '); socket.socket(socket.AF_INET, socket.SOCK_DGRAM).sendto(code.encode(), ('127.0.0.1', PORT))
    for _ in range(wait * 20):
        l = [i for i in log().splitlines() if 'LUA ' in i]
        if len(l) > n: return l[-1].split('LUA ', 1)[1]
        time.sleep(.05)
    return 'NO ANSWER'
def log(): return open(W + '/game.txt').read()
while game.poll() is None:
    if not base:
        m = [l for l in open(f'/proc/{game.pid}/maps') if l.rstrip().endswith('/bin/x64/factorio')]
        if m: base = int(m[0].split('-')[0], 16)
    for f in sorted(os.listdir(W + '/in')):
        if game.poll() is None and f.endswith('.py') and not os.path.exists(f'{W}/in/{f[:-3]}.out'):
            o = io.StringIO()
            with contextlib.redirect_stdout(o):
                try: exec(compile(open(f'{W}/in/{f}').read(), f, 'exec'), dict(globals()))
                except Exception: traceback.print_exc(file=o)
            open(f'{W}/in/{f[:-3]}.tmp', 'w').write(o.getvalue()); os.rename(f'{W}/in/{f[:-3]}.tmp', f'{W}/in/{f[:-3]}.out')
    time.sleep(.05)
end()
