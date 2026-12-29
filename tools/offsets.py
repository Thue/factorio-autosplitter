#!/usr/bin/env python3
"""offsets.py [factorio program | factorio.pdb]... : finds the offsets of src/layout.rs in a version of the game, and compares them with the tables there.
Without starting the game, a few seconds each. Default: 2.0.77 and 2.1.28, Linux and Windows. For a new version of Factorio: run this first.
Windows: the names and offsets are in factorio.pdb. Linux: each offset is read from a small function that is known to use it. If a pattern finds nothing or several values, that is said: then look at the function."""
import re, subprocess, sys, os, struct
from concurrent.futures import ThreadPoolExecutor, ProcessPoolExecutor
H = os.path.dirname(os.path.abspath(__file__)); SRC = open(H + '/../src/layout.rs').read()
def table(n):
    t = re.search(r'const %s: Offsets = Offsets \{(.*?)\};' % n, SRC, re.S).group(1)
    return {k: int(v, 16) for k, v in re.findall(r'(\w+): (0x[0-9a-f]+)', t)}
X = r'(0x[0-9a-f]+)'; R = r'%\w+'
# what: (function, bytes to read, pattern for 2.1, pattern for 2.0 if it is another one)
FIND = {
 'tick (entityTick - 8)': ('LuaGameScript::luaReadTick(', 60, rf'mov +0x38\(%rdi\),%rax\nmov +{X}\(%rax\),%rax'),
 'ticks played': ('LuaGameScript::luaReadTicksPlayed(', 60, rf'mov +0x38\(%rdi\),%rax\nmov +{X}\(%rax\),%rax'),
 'forces': ('LuaForce::luaReadName(', 60, None, rf'mov +{X}\(%rax\),%rax\nmov +\(%rax,%rcx,8\)'),
 'force_name': ('LuaForce::luaReadName(', 60, rf'mov +0x28\(%rdi\),%rax\n(?:.*\n){{0,4}}mov +{X}\(%rax\),%r15', rf'mov +{X}\(%rax\),%r15'),
 'technologies': ('LuaTechnology::luaReadResearched(', 110, rf'mov +{X}\(%rax\),%rax\nmovzwl', rf'\(%rax,%rcx,8\),%rax\nmov +{X}\(%rax\),%rax\nmovzwl'),
 'research_count': ('LuaTechnology::luaReadResearched(', 110, rf'mov +{X}\(%rax,%rcx,[18]\),%ebx'),
 'last level': ('LuaTechnology::luaReadResearched(', 110, rf'mov +{X}\(%rax\),%r14d'),
 'level': ('LuaTechnology::luaReadResearched(', 110, rf'sub +{X}\(%rax\),%r14d'),
 'game': ('LuaPlayer::luaUnlockAchievement(', 400, rf'mov +0x20\(%rax\),%rcx\n(?:.*\n)?mov +{X}\(%rcx\),%rdx'),
 'view': ('Map::getLocalPlayer()', 90, rf'mov +{X}\(%rdx\),%rcx\ntest.*\nje'),
 'view_player': ('Map::getLocalPlayer()', 90, rf'mov +{X}\(%rcx\),%rcx'),
 'popups': ('AchievementNotificationContainer::onAchievementGained(', 700, rf'mov +{X}\(%rdi\),%r[ab]x\n(?:.*\n){{0,3}}mov +0x58\(%r[ab]x\)'),
 'popup: list': ('AchievementNotificationContainer::onAchievementGained(', 700, rf'mov +0x39[08]\(%rdi\),%r[ab]x\n(?:.*\n){{0,3}}?mov +{X}\(%r[ab]x\)'),
 'players (connected - 0x18)': ('LuaGameScript::luaReadConnectedPlayers(', 20, rf'mov +\${X},%eax'),
 'alerts: in the player': ('LuaPlayer::luaAddCustomAlert(', 900, rf'sub +\${X},%rdi\nmovzbl', rf'add +\${X},%rdi\nmovzbl'),
 'alerts: list': ('AlertCenter::addCustomAlert(', 500, rf'lea +{X}\(%rdi\),%r8', rf'lea +{X}\(%r14\),%rax'),
 'popup_id': ('AchievementNotificationContainer::onAchievementGained(', 700, rf'cmp +%\w+,{X}\(%rax\)'),
 'states (end)': ('AppManager::popStateInternal(', 60, rf'mov +{X}\(%rdi\),%rax'),
 'undo': ('LuaUndoRedoStack::luaGetUndoItemCount(', 160, rf'mov +{X}\(%rax\),%rdi'),
 'controller': ('LuaControl::luaReadCursorStack(', 300, rf'mov +0x8\(%r12\),%rax\nmov +{X}\(%rax\),%r12'),
 'hand': ('CharacterController::getCursorStack()', 24, rf'mov +\${X},%eax'),
 'character': ('CharacterController::getCursorStack()', 24, rf'add +{X}\(%rdi\),%rax'),
 'remote_hand': ('RemoteController::getCursorStack()', 16, rf'lea +{X}\(%rdi\),%rax'),
 'god_hand': ('GodController::getCursorStack()', 16, rf'lea +{X}\(%rdi\),%rax'),
 'book_pages': ('BlueprintBookRecord::getActiveIndex(', 130, rf'mov +{X}\(%r(?:dx|si)\),%r9'),
 'book: page': ('BlueprintBook::getSelectedBlueprintStack()', 60, rf'movzwl +{X}\(%rdi\),%eax'),
 'book: size': ('BlueprintBook::getSelectedBlueprintStack()', 60, rf'cmp +{X}\(%rdi\),%ax'),
 'book: blueprints': ('BlueprintBook::getSelectedBlueprintStack()', 60, rf'mov +{X}\(%rdi\),%r14'),
 'library_hands': ('CursorAdapter::getSelectedBlueprintRecord() const', 90, rf'mov +{X}\(%rax\),%r8\ntest'),
 'library_index': ('CursorAdapter::getSelectedBlueprintRecord() const', 220, rf'mov +{X}\(%rax\),%r9\ntest'),
 'random generator': ('MapGeneratorGui::randomizeSeed(', 60, rf'mov +{X}\(%rax\),%rdx'),
 'seed field': ('MapGeneratorGui::randomizeSeed(', 420, rf'lea +{X}\(%r(?:bx|di)\),%r15'),
}
FIXED = {'last level': 0x1d0, 'popup: list': 0x58, 'book: page': 0x118, 'book: size': 0x98, 'book: blueprints': 0x90, 'random generator': 0x250}
def check(binary):
    out = subprocess.run([binary, '--version'], capture_output=True, text=True).stdout; v = re.search(r'Version: ([\d.]+)', out).group(1)
    old = v.startswith('2.0'); name = 'LINUX_20' if old else 'LINUX_21'; want = {**FIXED, **table(name)}
    sym = {}; raw = set()
    for l in subprocess.run(['nm', binary], capture_output=True, text=True).stdout.splitlines(): raw.add(l[19:])
    for l in subprocess.run(['nm', '-C', binary], capture_output=True, text=True).stdout.splitlines(): sym.setdefault(l[19:], l[:16])
    def one(item):
        what, (f, size, *pat) = item; p = pat[-1] if old else pat[0]
        if p is None: return what, None
        a = next((sym[s] for s in sym if s.startswith(f)), None)
        if a is None: return what, f'no function {f}'
        a = int(a, 16); d = subprocess.run(['objdump', '-d', '--no-show-raw-insn', f'--start-address={a}', f'--stop-address={a + size}', binary], capture_output=True, text=True).stdout
        code = '\n'.join(re.sub(r' +[#<].*', '', l.split('\t', 1)[1]) for l in d.splitlines() if re.match(r' *[0-9a-f]+:\t', l))
        found = {int(x, 16) for x in re.findall(p, code)}
        return what, found.pop() if len(found) == 1 else f'{len(found)} values in {f}: {[hex(x) for x in found]}'
    with ThreadPoolExecutor(4) as e: got = dict(e.map(one, FIND.items()))
    t = got.pop('ticks played'); got['tick'] = got.pop('tick (entityTick - 8)')
    if isinstance(got['tick'], int): got['tick'] -= 8
    for new, a, plus in (('players', 'players (connected - 0x18)', -0x18), ('seed', 'seed field', 0x9f0 if old else 0x9e0), ('states', 'states (end)', -8)):   # the text is there in the field
        x = got.pop(a); got[new] = x + plus if isinstance(x, int) else x
    a, l = got.pop('alerts: in the player'), got.pop('alerts: list')
    got['alerts'] = (a if a < 1 << 63 else (1 << 64) - a) + l + 8 if isinstance(a, int) and isinstance(l, int) else f'{a}, {l}'
    bad = [f'{s} is missing' for s in re.findall(r'"(global|_Z\w+)"', SRC) if s not in raw]
    for k, x in got.items():
        if x is not None and x != want.get(k, x): bad.append(f'{k}: {hex(x) if isinstance(x, int) else x}, the table has {want[k]:#x}')
        elif isinstance(x, str): bad.append(f'{k}: {x}')
    if t != want['tick'] + 0x10: bad.append(f'ticks played: {t if isinstance(t, str) or t is None else hex(t)}')
    n = [k for k in table(name) if k not in got or got[k] is None]
    return v, bad, f'{len(got)} offsets checked with {name}; not found by this tool: {", ".join(n)}'
def check_windows(pdb):
    """The same for Windows: everything is in the PDB."""
    from pdb_reader import P
    p = P(pdb); names = {s for _, s in p.syms()}; p.types()
    v = next((n for n in re.findall(r'\d+\.\d+\.\d+', pdb)), '?')
    def at(*path):   # 'Map', 'updateTick' -> offset; more: members of the member, which class follows after ':'
        x = 0
        for step in path:
            c, m = step.split('.'); x += next(o for o, n, _ in p.fields(p.C[c][1]) if n == m)
        return x
    def base(c, b): return next(o for o, n, ty in p.fields(p.C[c][1]) if n == '<base>' and ty == b)
    force = 'ForceManager.' + ('indexToForce' if 'indexToForce' in [n for _, n, _ in p.fields(p.C['ForceManager'][1])] else 'sortedForceDataList')
    PATHS = {'states': ['AppManager.stateStack'], 'map': ['Scenario.map'], 'seed': ['MapGeneratorGui.mapSeedField', 'agui::TextBox.resizableText', 'agui::ResizableText.data'],
     'tick': ['Map.updateTick'], 'players': ['Map.players'], 'forces': ['Map.forceManager', force, 'SmallVector<ForceData *,10,0>.begin_'], 'game': ['Map.game'],
     'library_index': ['Map.blueprintLibrary', 'BlueprintLibrary.index'], 'library_hands': ['Map.blueprintLibrary', 'BlueprintLibrary.cursorBlueprintRecordIDs'],
     'local_player': ['Game.localPlayer'], 'view': ['Game.gameView'], 'view_player': ['GameView.player'], 'popups': ['GameView.achievementNotificationContainer'],
     'popup_id': ['AchievementNotification.achievementID'], 'force_name': ['ForceData.name'], 'technologies': ['ForceData.technologies'], 'research_count': ['Technology.researchCount'],
     'level': ['TechnologyPrototype.level'], 'alerts': ['Player.alertCenter', 'AlertCenter.customAlerts'], 'controller': ['Player.controllerManager', 'ControllerManager.controller'],
     'undo': ['Player.undoRedoStack', 'UndoRedoStack.undoStack', 'UndoItemStack.items'], 'book_pages': ['Player.externalBlueprintBookActiveIndexes'],
     'character': ['CharacterController.character', 'TargeterBase.target'], 'hand': ['Character.cursorStack', 'ItemStack.item'], 'remote_hand': ['RemoteController.cursorStack', 'ItemStack.item'],
     'god_hand': ['GodController.cursorStack', 'ItemStack.item'],
     # numbers that are written in game.rs, the same for all
     'scenario': ['GlobalContext.scenario'], 'appManager': ['GlobalContext.appManager'], 'random': ['GlobalContext.randomGenerator'], 'gui': ['AppManagerStateWithGuiManualConstruction<MapGeneratorGui>.gui'],
     'technology list': ['Technologies.indexToInstance'], 'prototype name': ['PrototypeBase.name'], 'max level - 4': ['TechnologyPrototype.maxLevel'], 'popup list': ['agui::Widget.children'],
     'alert text': ['CustomAlert.message'], 'player index': ['Player.index'], 'book id': ['BlueprintRecord.id'], 'record label': ['BlueprintRecord.label'], 'records': ['BlueprintBookRecord.records'],
     'record page': ['BlueprintBookRecord.activeIndex'], 'item label': ['ItemWithLabel.labelData', 'ItemLabelData.label'], 'book page': ['BlueprintBook.activeIndex'],
     'book list': ['ItemWithInventory.inventory', 'Inventory.data'], 'book size': ['ItemWithInventory.inventory', 'Inventory.dataSize'], 'step tick': ['UndoItem.tickAdded'], 'step actions': ['UndoItem.actions']}
    CODE = {'scenario': 0x78, 'appManager': 0x168, 'random': 0x250, 'gui': 0x10, 'technology list': 8, 'prototype name': 8, 'max level - 4': 0x1d4, 'popup list': 0x58, 'alert text': 0x60, 'player index': 0x28,
     'book id': 8, 'record label': 0x28, 'records': 0x48, 'record page': 0x60, 'item label': 0x48, 'book page': 0x118, 'book list': 0x90, 'book size': 0x98, 'step tick': 0x20, 'step actions': 8}
    got = {}
    for k, path in PATHS.items():
        try: got[k] = at(*path) - (8 if k in ('hand', 'remote_hand', 'god_hand') else 0)
        except (StopIteration, KeyError): got[k] = f'{path} is not in the PDB'
    if got['random'] == 0x248: got['random'] = 0x250   # Steam: layout.rs knows both (RANDOM)
    got['technology_size'] = p.C['Technology'][0]
    for c, n in (('CustomAlert', 0xd0), ('ItemStack', 0x18), ('UndoItem', 0x48)): CODE['size of ' + c] = n; got['size of ' + c] = p.C[c][0]
    best = None
    for name in ('WINDOWS_21', 'WINDOWS_20'):
        want = {**CODE, **table(name)}
        bad = [f'{s} is missing' for s in re.findall(r'"(\?[^"]+)"', SRC) if s not in names]
        bad += [f'{k}: {hex(x) if isinstance(x, int) else x}, expected {want[k]:#x}' for k, x in got.items() if x != want[k]] + [f'{k} is not checked' for k in want if k not in got]
        if best is None or len(bad) < len(best[1]): best = (f'{v} Windows', bad, f'{len(got)} offsets checked with {name}')
    return best
def run(b): return check_windows(b) if b.endswith('.pdb') else check(b)
if __name__ == '__main__':
    r = 0
    all = sys.argv[1:] or [os.path.expanduser(os.environ.get('GAMES', '~/local') + f'/{d}/bin/x64/factorio') for d in ('factorio_before_2.1', 'factorio')] + [
        os.environ.get('KIT', os.path.expanduser('~/factorio-replay-freecam-dev')) + f'/cache/win/{v}/factorio.pdb' for v in ('2.0.77', '2.1.28')]
    with ProcessPoolExecutor(4) as e:
        for v, bad, note in e.map(run, all): r |= bool(bad); print('FAIL ' if bad else 'ok   ', v, note, *['\n        ' + x for x in bad])
    sys.exit(r)
