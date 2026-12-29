# Factorio autosplitter

Starts and splits your speedrun timer by itself, for Factorio 2.0 and 2.1 on Linux and Windows. It only reads the memory of the game: no mod, nothing
is changed in the game. It reacts only to things that you did or that the game shows you at that moment, and it does not tell you anything about the
game. (It is up to the moderators of a leaderboard whether they allow it.)

**Timer start**
- *Random seed*: when you press the **dice button** in the map generator. Press it again and the timer resets and starts again.
- *Set seed*: at the **first tick of a new map**, if the timer is not running yet. Loading a save does not start it.

Both can be switched off in the settings.

**Splits**: for each segment of your splits you say what it waits for, its *trigger*:

| trigger | splits when |
|---|---|
| `tech: NAME` | this technology is finished |
| `achievement: NAME` | the popup of this achievement appears |
| `alert: TEXT` | an alert with exactly this text appears, from a programmable speaker with "Show alert" |
| `blueprint: NAME` | you paste the blueprint with this name: from the inventory, from a book or from the blueprint library |
| `victory` | the victory screen opens |
| `manual`, or nothing | you press the split key |

You can write the triggers in three places. If a segment has more than one, the first of these counts:

1. **In the settings of the auto splitter**, where each segment has a text field. Only with LiveSplit One and OBS, with the file from the download for Linux.
2. **In the name of the segment**, in brackets at the end: `Mall [blueprint: Mall]`. This shows in the timer.
3. **In a text file** next to your splits file, with the same name: `any%.txt` for `any%.lss`. A line for each segment, `NAME OF THE SEGMENT = TRIGGER`, in any order:

       # lines like this one, and empty lines, do not count
       Automation = tech: automation
       Starter mall = blueprint: Mall
       Trains = achievement: getting-on-track
       Base = alert: Base is done
       Rocket = victory

   Upper and lower case do not matter in the name of the segment, and marks for subsplits (`-Name`, `{Group}Name`) are left out.

- The names of the segments come from your splits file (`.lss`), so **save your splits** after you changed them. Both files are read again when they change; the timer can stay open.
- `tech` and `achievement` want the internal name, such as `logistic-science-pack` or `automate-this`. The game shows it in tooltips with the debug option
  `show-debug-info-in-tooltips` (F4). `alert` and `blueprint` want the text as you typed it.
- You can always split, undo, skip or reset by hand too.
- **The order does not have to be exact.** When a later segment gets what it waits for, it splits, and the segments before it that did not split yet are skipped. So a manual split that you
  forgot does not stop the automatic ones. A skipped segment gets no time, and it does not split any more if its trigger comes later. If it skipped something by mistake, undo until you are back.
- If you notice a forgotten manual split after the timer went on, do not press the split key any more: it would split the current segment.
- If more segments have the same trigger, such as a blueprint that you paste twice, only the first can split before its turn. The others wait until they are the current segment.
- **Achievements: the game shows the popup only the first time**, for each player profile. If you already have the achievement, there is no popup and no split.
- Blueprints: the name of the blueprint counts, not the name of the book. A paste where nothing could be placed does not count.
- Fields: if you rename a segment, it gets a new, empty field. The old one stays until the auto splitter is loaded again.

## Installation
Download `factorio-autosplitter-linux.zip` or `factorio-autosplitter-windows.zip` from the [releases](https://github.com/Thue/factorio-autosplitter/releases), and unpack it where it can stay. The auto splitter is the file `factorio_autosplitter.wasm` in it.
You also need your splits, saved as a file (`.lss`). You choose this file once more in the settings of the auto splitter: a timer does not tell it which
splits are open.

**Windows, [LiveSplit](https://livesplit.org)**: close LiveSplit, start `setup.bat` from the unpacked folder, and show it where `LiveSplit.exe` is. LiveSplit then opens with example splits and a layout
that has everything in it. Windows may warn about the file, as it is from the internet and not signed: "More info", then "Run anyway".

- Your splits are `Factorio.lss`: right click → Edit Splits…, and save them. The triggers are in `Factorio.txt`, which you can change with Notepad.
- Your own splits and layouts are not changed. But LiveSplit always opens what was open the last time, so next time it opens these. To go back: right click → Open Splits and Open Layout, where your own are in the list.
- If you move the folder, start `setup.bat` again. It keeps your splits, triggers and layout.

By hand, for a layout of your own: right click → Edit Layout… → + → Control → Auto Splitting Runtime. Double-click it, choose `factorio_autosplitter.wasm` as the script path, then your splits file.
LiveSplit does not show which splits file is chosen. Save the layout afterwards.
To see the splits, the layout needs + → List → Splits. To see whether it works (see below): + → Information → Text, with "Custom Variable" switched on and `Factorio autosplitter` as the right text.

The game needs `factorio.pdb` next to `factorio.exe`, where it normally is, also with Steam.

**Linux, [LiveSplit One](https://github.com/LiveSplit/LiveSplitOneDesktop)**: right click → Splits → Auto Splitter… → Use Local Auto Splitter, choose `factorio_autosplitter.wasm`,
then your splits file. Save the splits.

Start the timer and the game together with the script `linux-start.sh` from the download:

    ./linux-start.sh /path/to/LiveSplitOne /path/to/factorio/bin/x64/factorio

Linux lets a program read only the memory of programs that it started itself, so it must be done like this each time. If you close the timer and open it again, start the game again too.
It does not work if Steam starts the game. Use the version from [factorio.com](https://factorio.com) instead: if you own the game on Steam, you can link your accounts there and download it.

**Linux, OBS with [obs-livesplit-one](https://github.com/LiveSplit/obs-livesplit-one)** (the timer as a source in OBS): in the properties of the source, switch on "Use local auto splitter" and choose the files.
OBS must start the game: choose the Factorio program as the game in the properties, and press "Start Game" there.
If OBS says that the plugin failed to load, `libobs.so` may be missing; on Ubuntu: `sudo apt install libobs-dev`.

**Does it work?** The timer variable `Factorio autosplitter` says what is going on: `waiting for the game`, `ready, 4 of 5 segments split by
themselves`, or what is wrong, such as a line in the text file for a segment that does not exist. Add a Text component to the
layout, and let it show this custom variable.

## Versions
Tested with 2.0.77 and 2.1.28, on Linux and on Windows, and with 2.1.28 from Steam on Windows. Other versions may work: at the start it checks whether the game looks as expected, and if not, it says
`this version of the game is not supported` and does nothing.

Tested timers: LiveSplit 1.8.37 on Windows 10 and 11, LiveSplit One Desktop (December 2026) and obs-livesplit-one 0.5.3 (OBS 32.1) on Linux.
It does not work in LibreSplit, which has another kind of auto splitters.

## Building
With [Rust](https://rustup.rs) and its target `wasm32-wasip1`, `./release.sh` makes the two zip files in `dist/`. The one for Linux also has a text field for each segment, for LiveSplit One and OBS.
LiveSplit 1.8.37 on Windows does not have text fields and cannot load that one, so it has a file of its own.

`demo/` has a mod for a short game that shows all the triggers. `NOTES.md` tells how it works, how to test it, and what to do for a new version of Factorio.

Thanks to [mirasrael/LiveSplit.Factorio](https://github.com/mirasrael/LiveSplit.Factorio), an earlier auto splitter for Windows, which served as a reference.

## License
MIT, see `LICENSE`.
