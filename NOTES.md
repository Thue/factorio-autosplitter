# Factorio autosplitter: notes

Started 2026-12-29. What it does and how to install it: `README.md`. This file: how it works, how to test it, what to do for a new version.

- One program for all: `src/` (Rust, `asr` crate) becomes a WASM auto splitter, which LiveSplit (Windows) and LiveSplit One (Linux) run. It reads the memory of the game from outside.
- Never publish `work/`: it has files of the game in it.
- Things that are only on the computer of the author are in `LOCAL.md`, which is not in Git.

## Rules
- speedrun.com allows an autosplitter, but it must not give the player extra information. So: only what the player just did, or what the game shows at that moment.
- The dice button is the official start in random seed categories, and pressing it again resets and starts. The first frame of the map is the start for set seed.
- Splits: named tech, achievement (by its popup), alert, blueprint pasted; victory screen; by hand. Rejected: rockets, platforms, planets, buildings, tech started, Nth paste.
- Reading memory is fine with the developers of Factorio.

## A new version of Factorio
1. `tools/offsets.py <install>/bin/x64/factorio <windows install>/bin/x64/factorio.pdb`: compares with the tables in `src/layout.rs`, a few seconds. It says what moved.
   It does not find on Linux: map, local_player, technology_size, and forces in 2.1. If it finds nothing for an offset, look at the function that `FIND` names.
2. Nothing moved: only test. Something moved: change the table. If the old version must still work, add a table, and put it into `tables` in `find()`.
3. `tests/test.sh splits <install>`, `tests/test.sh blueprint <install>`, then `tests/windows/windows.py <version> <part>`. Then the versions in `README.md`.

A version that does not fit is refused, not misread: `find()` looks for the offsets in the code of functions that use them (`LINUX_CHECKS`, `WINDOWS_CHECKS`), in the running game.
Offsets below 0x80 are one byte in the code and are not checked. 2.1.8 and 2.0.64 are refused, which is right: their offsets differ.

## How it finds things
- Everything starts at the global variable `global`. Linux: names from `.symtab` of the program (it has all of them); offsets from the code of small functions, mostly Lua getters.
  Windows: names and offsets from `factorio.pdb`, which is next to the program. `src/layout.rs` reads both files itself.
- Offsets differ between Linux and Windows (other standard library: `std::string`, `std::map`, `std::deque`; see `src/game.rs`) and between 2.0 and 2.1.
- A PDB dumper, such as `llvm-pdbutil`, prints the members of a class with offsets. Learn there what a member is called, then find it on Linux.
- **Dice**: the seed text of the newest window (`MapGeneratorGui`) becomes a number that the random generator of the game (taus88, at `global`+0x250, with Steam on Windows +0x248: read from the code of the button) gives next. A typed seed does not.
  The window also takes a random seed when it opens: changes in its first quarter of a second do not count.
- **Achievement**: the list of popups in the `GameView`. The game makes a popup only if the profile (`achievements.dat`) does not have the achievement yet.
  `Player.achievementStats` is per map, but was not used: it may show something that the game does not.
- **Alert**: the alerts of the player (`AlertCenter`), custom ones, by text. **Tech**: the level or the researched flag. **Victory**: an `InFinishedGameGui` in the windows.
- **Blueprint**: a new step on the undo stack of the player with something built in it, while the blueprint is in the hand, or was at the update before. In the hand: an item, a page of a
  book, a blueprint of the library, a page of a library book; as a character, in remote view, or as god.
- **Triggers** (`src/splits.rs`, no timer or game in it): names of the segments from the `.lss`, as a timer tells an auto splitter only the number of the segment. Then field, brackets, text file.
  Why two builds: LiveSplit 1.8.37 does not have `user_settings_add_text_input`, and a WASM program that asks for an unknown function is not loaded. When a release has it, one build is enough.
- **Order** (`Watch` in `src/lib.rs`, `due` in `src/splits.rs`): the triggers of all segments are watched all the time, and what counts is that something appears. A later segment that gets its
  trigger splits, after `skip_split` for those before it. So nothing splits again after an undo, or because it was there when the run, the map or the watching began.
- The builds for Steam are other programs than those from factorio.com, also with the same number. Compare them too: `tools/offsets.py <factorio.pdb of Steam>`. In 2.1.28 for Windows only the random generator is elsewhere. The one for Linux, and 2.0 for Steam, were not looked at.
- Steam on Windows starts the game as `Factorio.exe`, although the file is `factorio.exe`. The names of programs and modules may differ in upper and lower case. `EXE=Factorio.exe windows.py ...` tests that.
- Memory changes while it is read: every pointer may fail, then nothing happens in that update.
- Linux lists threads as processes: `is_process()` leaves them out, or attaching takes seconds.

## Tests
They were written for one computer, and need some setup elsewhere:
- `GAMES`: a folder with the installs `factorio_before_2.1` (2.0.77), `factorio` (2.1.28), `factorio2_old` (2.0.64) and `factorio_test` (2.1.8). Or give the installs to `test.sh`.
- `KIT`: a folder with the X tools (Xvfb, xdotool and so on, unpacked) in `cache/x/r/usr`, and `factorio.pdb` for each version in `cache/win/<version>/`.
- `VM`: the name of a VirtualBox VM with Windows 10, for `windows.py`.

`tests/test.sh`: everything on Linux, about 2 minutes. Real clicks in real games on hidden displays, nothing of `~/.factorio` is used. Results in `work/<part>-<version>/result.txt`.
- `lab.py` runs a game, `splits.py` / `blueprint.py` / `order.py` / `rocket.py` / `refuse.py` play, `host/` runs the WASM without a timer and is the parent process of the game (so that it may read it).
- `make_splits.py` writes the splits files for all tests. `cargo test` in `host/` tests `src/splits.rs`. `FIELDS=1 timer.sh ...` tests the build with fields.
- `../release.sh` makes the zips for the users. Test those too: `WASM=<unpacked file> FIELDS=1 timer.sh ...`.
- `windows/` has `setup.bat` for the Windows zip. It has no automatic test: try it by hand in the VM (LiveSplit open, folder moved, files changed).
- `mod/`: gives a test achievement, and runs Lua that is sent by UDP (`--enable-lua-udp`).
- `timer.sh <LiveSplitOne> <install>`: with the real timer, look at the screenshots. It uses `linux-start.sh`, which starts the game and then becomes the timer: this way no `sudo` is needed.

`tests/windows/windows.py <version> <part>`: the same tests in the VM with the real LiveSplit, about a minute, one at a time (it uses the mouse of the VM).
- The VM must run and be unlocked. Copy `tests/windows/*.ps1`, `LiveSplit.zip` (release) and `DefaultLayout.lsl` (from its source) to `work/vm/`, share that folder as `asplit`
  (`VBoxManage sharedfolder add <VM> --name asplit --hostpath $PWD/work/vm --transient`), and start `\\VBoxSvr\asplit\starter.ps1` in the VM
  (a window that stays open). `work/vm/quit.txt` ends it.
- In the VM all is in `E:\autosplit`; the games are `E:\factorio20` and `E:\factorio21`. The LiveSplit there has no network (its update window stops everything), and
  `LiveSplit.Register.exe` is renamed (it asks for administrator rights at each start).
- LiveSplit is asked through its pipe `\\.\pipe\LiveSplit`. **It does not answer unknown commands at all.** It can lose a command that is sent at once after connecting, so the tests wait 0.3 s. `settings.cfg` and the commands of the source are newer than the release.

## Timers (survey 2026-12-29, from their source code and READMEs)
| timer | auto splitters | remarks |
|---|---|---|
| LiveSplit (Windows) | ASL scripts, and WASM through its AutoSplittingRuntime component | the standard one. Tested with 1.8.37 |
| LiveSplit One Desktop (`LiveSplit/LiveSplitOneDesktop`) | WASM | official, X11 and Wayland, only a rolling "latest" build. Tested, it works |
| obs-livesplit-one | WASM | official OBS plugin, v0.5.3 (2026-09), hotkeys through OBS. Tested on Linux, it works. Its "Start Game" makes OBS the parent of the game |
| livesplit-one-druid | WASM | third party, 0.9.1 (2026-08), calls itself a prototype |
| LibreSplit | Lua, its own API | 0.3.2 (2026-11). Ignores global hotkeys on Wayland. No way to read the current segment found in its docs |

- WASM (`LiveSplit/asr`, Rust): attach, read memory, module address; start, split, skip, undo, reset; current segment index; settings with text fields; reads files below `/mnt`
  (the whole disk, read-only), so it can read the ELF symbols or the PDB itself.
- Manual and automatic splits mix in all of them: both are the same command to the timer.
- On Linux a timer may read the memory only of its child processes, so `linux-start.sh`. The other way is `sudo setcap cap_sys_ptrace=+eip <timer>`. It works, but is left out of the README on purpose: it is much harder for users, LiveSplit One cannot open file dialogs any more, it must be done again after each update, and it does not work on file systems mounted with `nosuid`.
  Tested (`APART=1 tests/timer.sh`); without it only splits by hand work. With it xdg-desktop-portal refuses the timer (cannot open `/proc/<pid>/root`): no file dialogs.
  A copy of a program does not keep this right. To test dialogs: a private `dbus-run-session` with its own `XDG_RUNTIME_DIR` and the GTK portal.

`github.com/mirasrael/LiveSplit.Factorio` (MIT, ASL and C#, Windows only) was the reference. Not a fork, since it cannot run on Linux and has no dice, blueprint, alert, victory or achievement.
