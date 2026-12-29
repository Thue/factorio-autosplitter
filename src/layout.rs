//! Where things are in the memory of Factorio, for each platform and version. tools/offsets.py compares this file with a version of the game.
use asr::{Address, Process};
use std::{fs::File, io::{Read, Seek, SeekFrom}};

/// Offsets of members. "root": of a std::map, where the pointer to its tree is.
pub struct Offsets {
    pub windows: bool,
    // GlobalContext, AppManager, Scenario, MapGeneratorGui
    pub states: u64, pub map: u64, pub seed: u64,
    // Map
    pub tick: u64, pub players: u64, pub forces: u64, pub game: u64, pub library_index: u64, pub library_hands: u64,
    // Game, GameView, the window with the popup
    pub local_player: u64, pub view: u64, pub view_player: u64, pub popups: u64, pub popup_id: u64,
    // ForceData, Technology, its prototype
    pub force_name: u64, pub technologies: u64, pub technology_size: u64, pub research_count: u64, pub level: u64,
    // Player; alerts and book_pages: roots
    pub alerts: u64, pub controller: u64, pub undo: u64, pub book_pages: u64,
    // what is in the hand: in a character (which is in the controller), in the remote view, in the god controller
    pub character: u64, pub hand: u64, pub remote_hand: u64, pub god_hand: u64,
}
const LINUX_20: Offsets = Offsets { windows: false, states: 0x258, map: 0x740, seed: 0x9f58,
    tick: 0x170, players: 0x190, forces: 0x3c8, game: 0x480, library_index: 0x5c8, library_hands: 0x600,
    local_player: 0x348, view: 0x330, view_player: 0x38, popups: 0x390, popup_id: 0x6f8,
    force_name: 0x10, technologies: 0x70, technology_size: 0x28, research_count: 0x24, level: 0x1cc,
    alerts: 0xb8, controller: 0x740, undo: 0x408, book_pages: 0xd28,
    character: 0x170, hand: 0x4d8, remote_hand: 0x450, god_hand: 0x478 };
const LINUX_21: Offsets = Offsets { windows: false, states: 0x258, map: 0x740, seed: 0x9f28,
    tick: 0x188, players: 0x1a8, forces: 0x360, game: 0x490, library_index: 0x5c8, library_hands: 0x600,
    local_player: 0x80, view: 0x68, view_player: 0x40, popups: 0x398, popup_id: 0x6f8,
    force_name: 0x28, technologies: 0x88, technology_size: 0x20, research_count: 0x1c, level: 0x1cc,
    alerts: 0x5f0, controller: 0xbd8, undo: 0x898, book_pages: 0x1230,
    character: 0x170, hand: 0x4e8, remote_hand: 0x458, god_hand: 0x478 };
const WINDOWS_20: Offsets = Offsets { windows: true, states: 0x270, map: 0x720, seed: 0x9f98,
    tick: 0x190, players: 0x1b0, forces: 0x3e8, game: 0x4a0, library_index: 0x638, library_hands: 0x650,
    local_player: 0x208, view: 0x1f0, view_player: 0x38, popups: 0x368, popup_id: 0x700,
    force_name: 0x10, technologies: 0x50, technology_size: 0x28, research_count: 0x24, level: 0x1d0,
    alerts: 0x88, controller: 0x618, undo: 0x348, book_pages: 0xb70,
    character: 0x188, hand: 0x4d8, remote_hand: 0x508, god_hand: 0x530 };
const WINDOWS_21: Offsets = Offsets { windows: true, states: 0x270, map: 0x720, seed: 0x9f78,
    tick: 0x1a8, players: 0x1c8, forces: 0x3e8, game: 0x4b0, library_index: 0x618, library_hands: 0x630,
    local_player: 0x80, view: 0x68, view_player: 0x40, popups: 0x370, popup_id: 0x700,
    force_name: 0x28, technologies: 0x68, technology_size: 0x20, research_count: 0x1c, level: 0x1d0,
    alerts: 0x380, controller: 0x870, undo: 0x598, book_pages: 0xe18,
    character: 0x188, hand: 0x4e8, remote_hand: 0x510, god_hand: 0x530 };

/// The global variables and classes that are looked up by name. For a class: its table of virtual functions, which every object of it points to.
#[derive(Clone, Copy)]
#[repr(usize)]
pub enum Name { Global, Achievements, FinishedGame, MapGenerator, Character, God, Remote, Blueprint, Book, BookRecord, RemovedEntity, RemovedTile, RemovedWire, Rotated }
pub const N: usize = 14;
const LINUX_NAMES: [&str; N] = ["global", "_ZN13PrototypeListI20AchievementPrototypeE16indexToPrototypeE",
    "_ZTV17InFinishedGameGui", "_ZTV19InGenerateMapDialog", "_ZTV19CharacterController", "_ZTV13GodController", "_ZTV16RemoteController",
    "_ZTV13BlueprintItem", "_ZTV13BlueprintBook", "_ZTV19BlueprintBookRecord",
    "_ZTV23RemovedEntityUndoAction", "_ZTV21RemovedTileUndoAction", "_ZTV21WireRemovedUndoAction", "_ZTV23RotatedEntityUndoAction"];
const WINDOWS_NAMES: [&str; N] = ["?global@@3PEAVGlobalContext@@EA",
    "?indexToPrototype@?$PrototypeList@VAchievementPrototype@@@@2V?$vector@PEAVAchievementPrototype@@V?$allocator@PEAVAchievementPrototype@@@std@@@std@@A",
    "??_7InFinishedGameGui@@6B@", "??_7InGenerateMapDialog@@6B@", "??_7CharacterController@@6BTargetable@@@", "??_7GodController@@6BTargetable@@@",
    "??_7RemoteController@@6BTargetable@@@", "??_7BlueprintItem@@6B@", "??_7BlueprintBook@@6BItemWithLabel@@@", "??_7BlueprintBookRecord@@6B@",
    "??_7RemovedEntityUndoAction@@6B@", "??_7RemovedTileUndoAction@@6B@", "??_7WireRemovedUndoAction@@6B@", "??_7RotatedEntityUndoAction@@6B@"];

/// Functions, and offsets that must occur in their code. If one does not, the game is laid out differently than this program thinks.
/// The last one is the function of the dice button: it tells where the random generator is, see RANDOM.
type Check = (&'static str, fn(&Offsets) -> Vec<u64>);
const LINUX_CHECKS: [Check; 12] = [
    ("_ZN13LuaGameScript18luaReadTicksPlayedEP9lua_State", |o| vec![o.tick + 0x10]),
    ("_ZN16LuaUndoRedoStack19luaGetUndoItemCountEP9lua_State", |o| vec![o.undo]),
    ("_ZN10LuaControl18luaReadCursorStackEP9lua_State", |o| vec![o.controller]),
    ("_ZN19CharacterController14getCursorStackEv", |o| vec![o.hand, o.character]),
    ("_ZN16RemoteController14getCursorStackEv", |o| vec![o.remote_hand]),
    ("_ZNK19BlueprintBookRecord14getActiveIndexEPK6PlayerP12LatencyState", |o| vec![o.book_pages]),
    ("_ZNK13CursorAdapter26getSelectedBlueprintRecordEv", |o| vec![o.library_hands, o.library_index]),
    ("_ZN32AchievementNotificationContainer19onAchievementGainedER8GameView2IDI20AchievementPrototypetE", |o| vec![o.popups, o.popup_id]),
    ("_ZN9LuaPlayer20luaUnlockAchievementEP9lua_State", |o| vec![o.game]),
    ("_ZN13LuaTechnology17luaReadResearchedEP9lua_State", |o| vec![o.technologies, o.level, o.level + 4]),
    ("_ZN10AppManager16popStateInternalEv", |o| vec![o.states + 8]),
    ("_ZN15MapGeneratorGui13randomizeSeedEb", |_| vec![])];
const WINDOWS_CHECKS: [Check; 9] = [
    ("?luaReadTicksPlayed@LuaGameScript@@QEAAHPEAUlua_State@@@Z", |o| vec![o.tick + 0x10]),
    ("?luaReadCursorStack@LuaControl@@QEAAHPEAUlua_State@@@Z", |o| vec![o.controller]),
    ("?getCursorStack@CharacterController@@UEAAPEAVItemStack@@XZ", |o| vec![o.hand, o.character]),
    ("?getCursorStack@RemoteController@@UEAAPEAVItemStack@@XZ", |o| vec![o.remote_hand]),
    ("?getActiveIndex@BlueprintBookRecord@@QEBAGPEBVPlayer@@PEAVLatencyState@@@Z", |o| vec![o.book_pages]),
    ("?onAchievementGained@AchievementNotificationContainer@@SAXAEAVGameView@@V?$ID@VAchievementPrototype@@G@@@Z", |o| vec![o.popups, o.popup_id]),
    ("?luaReadResearched@LuaTechnology@@QEAAHPEAUlua_State@@@Z", |o| vec![o.level + 4]),
    ("?popStateInternal@AppManager@@AEAAXXZ", |o| vec![o.states + 8]),
    ("?randomizeSeed@MapGeneratorGui@@QEAAX_N@Z", |_| vec![])];

/// Where the random generator can be in GlobalContext: the version of Steam on Windows is different from the others.
const RANDOM: [u64; 2] = [0x250, 0x248];

/// The offsets for this game, the addresses of the names, and where the random generator is in GlobalContext.
pub fn find(p: &Process) -> Result<(&'static Offsets, [u64; N], u64), String> {
    const DENIED: &str = "cannot read the memory of the game: see README.md about permissions";
    let path = p.get_path().map_err(|_| "cannot find the program file of the game")?;
    let windows = path.to_lowercase().ends_with(".exe");
    let (names, checks, tables): (_, &[Check], _) =
        if windows { (&WINDOWS_NAMES, &WINDOWS_CHECKS, [&WINDOWS_21, &WINDOWS_20]) } else { (&LINUX_NAMES, &LINUX_CHECKS, [&LINUX_21, &LINUX_20]) };
    // The timer compares upper and lower case, and Steam on Windows starts "Factorio.exe", although the file is factorio.exe
    let file = path.rsplit(['/', '\\']).next().unwrap_or("");
    let base = [file, "factorio", "factorio.exe", "Factorio.exe"].iter().find_map(|m| p.get_module_address(m).ok()).ok_or(DENIED)?.value();
    let all: Vec<&str> = names.iter().copied().chain(checks.iter().map(|c| c.0)).collect();
    let (file, found) = if windows { let f = format!("{}pdb", &path[..path.len() - 3]); let s = pdb_symbols(&f, &all); (f, s) } else { let s = elf_symbols(&path, &all); (path, s) };
    let found = found.ok_or_else(|| format!("cannot read the names in {file}"))?;
    if let Some(i) = found.iter().position(|&x| x == 0) { return Err(format!("this version of the game is not supported: it has no {}", all[i])); }
    let mut codes = vec![];
    for a in &found[N..] { codes.push(p.read::<[u8; 1024]>(Address::new(a + base)).map_err(|_| DENIED)?); }
    let wrong = |o: &Offsets| checks.iter().zip(&codes).find_map(|(c, code)| {
        // (smaller ones are a single byte in the code)
        c.1(o).into_iter().find(|&x| x >= 0x80 && !code.windows(4).any(|w| w == (x as u32).to_le_bytes())).map(|x| format!("{x:#x} is not in {}", c.0))
    });
    let dice = codes.last().unwrap();
    let random = dice.windows(4).find_map(|w| RANDOM.into_iter().find(|&x| w == (x as u32).to_le_bytes()))
        .ok_or("this version of the game is not supported: the random generator is not where it was")?;
    let results = tables.map(|t| (t, wrong(t)));
    match results.iter().find(|r| r.1.is_none()) {
        Some(r) => Ok((r.0, std::array::from_fn(|i| found[i] + base), random)),
        None => Err(format!("this version of the game is not supported. As 2.1: {}. As 2.0: {}", results[0].1.as_ref().unwrap(), results[1].1.as_ref().unwrap())),
    }
}

fn part(f: &mut File, at: u64, len: usize) -> Option<Vec<u8>> { let mut b = vec![0; len]; f.seek(SeekFrom::Start(at)).ok()?; f.read_exact(&mut b).ok()?; Some(b) }
/// A little endian number.
fn n(b: &[u8], at: usize, len: usize) -> Option<u64> { Some(b.get(at..at + len)?.iter().rev().fold(0, |a, &x| a << 8 | x as u64)) }

/// The values of these names in the symbol table of a Linux program, 0 if a name is not there.
fn elf_symbols(path: &str, names: &[&str]) -> Option<Vec<u64>> {
    let f = &mut File::open(path).ok()?;
    let h = part(f, 0, 64)?;
    if h[..4] != *b"\x7fELF" { return None; }
    let sections = part(f, n(&h, 40, 8)?, n(&h, 60, 2)? as usize * 64)?;
    let table = sections.chunks(64).find(|s| n(s, 4, 4) == Some(2))?;
    let strings = sections.chunks(64).nth(n(table, 40, 4)? as usize)?;
    let text = part(f, n(strings, 24, 8)?, n(strings, 32, 8)? as usize)?;
    let mut found = vec![0; names.len()];
    for s in part(f, n(table, 24, 8)?, n(table, 32, 8)? as usize)?.chunks(24) {
        let name = &text[n(s, 0, 4)? as usize..];
        if let Some(i) = names.iter().position(|w| name.starts_with(w.as_bytes()) && name.get(w.len()) == Some(&0)) {
            if n(s, 8, 8)? != 0 { found[i] = n(s, 8, 8)?; }
        }
    }
    Some(found)
}

/// The same for a PDB file, which is next to a Windows program: the public symbols, relative to the start of the program.
fn pdb_symbols(path: &str, names: &[&str]) -> Option<Vec<u64>> {
    let f = &mut File::open(path).ok()?;
    let h = part(f, 0, 56)?;
    if !h.starts_with(b"Microsoft C/C++ MSF 7.00") { return None; }
    let (block, length) = (n(&h, 32, 4)? as usize, n(&h, 44, 4)? as usize);
    // a list of block numbers -> what is in these blocks
    let gather = |f: &mut File, blocks: &[u8], from: usize, len: usize| -> Option<Vec<u8>> {
        let mut out = Vec::with_capacity(len + 2 * block);
        let (first, last) = (from / block, (from + len).div_ceil(block));
        let mut i = first;
        while i < last {
            let start = n(blocks, i * 4, 4)?;
            let mut count = 1;
            while i + count < last && n(blocks, (i + count) * 4, 4)? == start + count as u64 { count += 1; } // read neighbours at once
            out.extend(part(f, start * block as u64, count * block)?);
            i += count;
        }
        Some(out.get(from - first * block..from - first * block + len)?.to_vec())
    };
    let list = part(f, n(&h, 52, 4)? * block as u64, length.div_ceil(block) * 4)?;
    let directory = gather(f, &list, 0, length)?;
    let streams = n(&directory, 0, 4)? as usize;
    // the block numbers and the size of a stream
    let stream = |i: usize| -> Option<(&[u8], usize)> {
        let size = |i: usize| n(&directory, 4 + 4 * i, 4).map(|s| if s == 0xffff_ffff { 0 } else { s as usize });
        let mut at = 4 + 4 * streams;
        for j in 0..i { at += 4 * size(j)?.div_ceil(block); }
        Some((directory.get(at..)?, size(i)?))
    };
    let (dbi, _) = stream(3)?;
    let head = gather(f, dbi, 0, 64)?;
    let mut debug = 64;
    for at in [24, 28, 32, 36, 40, 52] { debug += n(&head, at, 4)? as usize; }
    let (blocks, size) = stream(n(&gather(f, dbi, debug + 10, 2)?, 0, 2)? as usize)?;
    let sections = gather(f, blocks, 0, size)?;
    let (blocks, size) = stream(n(&head, 20, 2)? as usize)?;
    let records = gather(f, blocks, 0, size)?;
    let mut found = vec![0; names.len()];
    let mut at = 0;
    while at + 16 < records.len() {
        let next = at + n(&records, at, 2)? as usize + 2;
        if n(&records, at + 2, 2)? == 0x110e {
            let name = records.get(at + 14..next)?;
            if name[0] == b'?' {
                if let Some(i) = names.iter().position(|w| name.starts_with(w.as_bytes()) && name.get(w.len()) == Some(&0)) {
                    let section = n(&records, at + 12, 2)? as usize;
                    found[i] = n(&sections, (section.checked_sub(1)?) * 40 + 12, 4)? + n(&records, at + 8, 4)?;
                }
            }
        }
        at = next;
    }
    Some(found)
}
