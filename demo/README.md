# Demo
A game of a minute or two that shows everything the auto splitter can split on. For Factorio 2.1 with Space Age switched off, so that the rocket launch is the real victory of the base game.

- `autosplitter-demo/`: the mod. Copy it to the `mods` folder of Factorio, switch it on, and switch Space Age off. New games then start with a power plant, a lab, a chest with a speaker, and a rocket that is ready.
  Automation costs one science pack. **Switch it off afterwards**: it changes every new game, and the silo and Automation in existing games.
- `start.sh /path/to/LiveSplitOne /path/to/factorio`: starts the game and the timer. The game shows the popup of an achievement only once, so this script plays with an empty list of
  achievements for modded games, and puts the real one back when the game is closed. If the computer stops before that, the real one is `achievements-modded.dat.before-demo`.
  Start again for each recording.

| segment | trigger | what to do |
|---|---|---|
| Automation | `tech: automation` | choose the research, put the science pack in the lab: 5 seconds |
| Automate this | `achievement: automate-this` | make an assembling machine from what you have, and place it |
| Mall | `blueprint: Mall` | paste the blueprint from the inventory |
| By hand | `manual` | press the split key, or "forget" it: it is skipped |
| Gears are ready | `alert: Gears are ready` | put gears in the chest |
| Rocket | `victory` | open the silo and press Launch: the victory screen comes after about 20 seconds |

## The end of Space Age
`space-age-victory/` is a second mod, for a game with Space Age (switch off `autosplitter-demo`), to test `victory` with the real end of Space Age. Type `/fly` in the chat of a new game: a platform appears just before the solar system edge and arrives after
about 4 seconds. Space Age itself then opens the victory screen. Tested with 2.1.28 and LiveSplit One: it splits. The mod does nothing until you type the command.
