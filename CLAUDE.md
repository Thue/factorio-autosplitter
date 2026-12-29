# Factorio autosplitter
`README.md` is for users, `NOTES.md` for developers: read its part about what you change. `LOCAL.md`, if it exists, tells what is where on this computer (not in Git).

- **Rule**: the auto splitter must not tell the player anything that the game does not show at that moment. Do not add splits or status texts that do.
- **If it is not sure, it does nothing.** A version of the game that does not fit must be refused, not misread. Any read of memory can fail.
- `src/splits.rs` has the triggers and the order, without timer or game. `src/game.rs` reads the game, `src/layout.rs` has the offsets, `src/lib.rs` is the main loop.
- There are two builds: the normal one for all timers, and `--features fields`, which LiveSplit on Windows cannot load.

## Commands
- `cargo build --release` (the target is set in `.cargo/config.toml`), `./release.sh` for the zips in `dist/`
- `cd tests/host && cargo test`: the triggers, seconds
- `tests/test.sh [part installs...]`: real games on Linux, about 2 minutes
- `tests/windows/test.sh [part versions...]`: real LiveSplit in a VM, about 7 minutes. It takes the mouse of the VM: ask first
- `tools/offsets.py [programs or PDBs...]`: do the offsets fit this version of the game?

After a change in `src/`, run the first two tests. Before a release all of them, also `tests/timer.sh`, and `windows/setup.bat` by hand.
Never commit `work/` (files of the game). Text for users is in simple English.
