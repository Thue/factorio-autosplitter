# Run by test.sh inside lab.py: uses the game, and compares what the auto splitter did (host.txt).
def said(): return [l.split(None, 1)[1] for l in open(W + '/host.txt').read().splitlines() if len(l.split(None, 1)) == 2 and l.split(None, 1)[1].split()[0] in ('START', 'RESET', 'SPLIT', 'SKIP', 'UNDO', 'start', 'CRASH')]
def status(): return ([''] + [l.split('status: ', 1)[1].strip() for l in open(W + '/host.txt') if 'status: ' in l])[-1]
N = [0]
def expect(what, *want, wait=2.0):
    end = time.time() + wait
    while time.time() < end and len(said()) - N[0] < len(want): time.sleep(.05)
    time.sleep(.25); got = said()[N[0]:]; N[0] = len(said())
    print('ok  ' if got == list(want) else 'FAIL', what, '' if got == list(want) else f'wanted {list(want)}, got {got}')
    if not got and want and want[-1].startswith('SPLIT'): hand('split'); N[0] = len(said())   # so that the next ones can be tested
    return got == list(want)
NAMES = {base + a + 16: n[11:] for n, a in SYM.items() if n.startswith('vtable for In')}
def newest(): return q(q(q(q(sym('global')) + 0x168) + 0x260) - 8)
def top():
    "The name of the newest window or mode of the game."
    try: return NAMES.get(q(newest()), '?')
    except Exception: return None
def until(state, wait=20):
    end = time.time() + wait
    while time.time() < end:
        if top() == state: time.sleep(.35); return
        time.sleep(.03)
    shot('stuck'); raise Exception(f'waited for {state}, but it is {top()}')
def click(a, b, state=None):
    "Clicks, and waits for the window that this opens. The mouse first moves for a few frames."
    old = top()
    for _ in range(4):
        x(f'mousemove {a} {b}'); time.sleep(.15); x('click 1'); end = time.time() + 2
        if not state: time.sleep(.15); return
        while time.time() < end and top() == old: time.sleep(.03)
        if top() != old: break   # else the menu was still being faded in
    until(state)
def hand(s): open(W + '/splits.lss.do.t', 'w').write(s); os.rename(W + '/splits.lss.do.t', W + '/splits.lss.do'); time.sleep(.4)
def quit_map():
    x('key Escape'); until('InGameMenu'); click(560, 530)
    for _ in range(40):
        if top() == 'InConfirmationBox': time.sleep(.3); click(720, 442)   # not if it was just saved
        if top() == 'InMainMenu': time.sleep(.4); return
        time.sleep(.1)
    until('InMainMenu')
def menu():
    for _ in range(100):
        if top() == 'InChangelogDialog': click(170, 751)
        if top() == 'InMainMenu': time.sleep(.3); return
        time.sleep(.2)
def generator(y=308): click(640, y, 'InSinglePlayerMenu'); click(640, 388, 'InNewGameDialog'); click(180, 160); click(1030, 733, 'InGenerateMapDialog')
def seed(): return cstr(q(newest() + 0x10) + (0x9f28 if V == '2.1' else 0x9f58))
def type_seed(n): click(740, 139); x('key ctrl+a', f'type --delay 40 {n}'); time.sleep(.3); print('     seed in the window:', seed())
def skip():
    until('InGame', 30)
    for _ in range(60):
        a = lua('return game.tick', 1).split()
        if a[0] == 'OK' and int(a[1]) > 150: break
        time.sleep(.1)
    x('key Tab'); time.sleep(.8)
def empty_place():
    "Grass without anything on it, and Lua functions for blueprints."
    print('    ', lua("""p.surface.request_to_generate_chunks(p.position, 3) p.surface.force_generate_chunk_requests()
for _,e in pairs(p.surface.find_entities_filtered{position=p.position,radius=60}) do if e ~= p.character then e.destroy() end end
local t={} for x=-60,60 do for y=-60,60 do t[#t+1]={name="grass-1",position={p.position.x+x,p.position.y+y}} end end p.surface.set_tiles(t)
function bp(s,label) s.set_stack{name="blueprint"} s.set_blueprint_entities{{entity_number=1,name="wooden-chest",position={0.5,0.5}},{entity_number=2,name="wooden-chest",position={1.5,0.5}}} s.label=label end
function hold(label) p.clear_cursor() bp(p.cursor_stack,label) return label end return "ready" """))
