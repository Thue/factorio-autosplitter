//! Auto splitter for Factorio 2.0 and 2.1. See README.md.
mod game;
mod layout;
mod splits;
use asr::{future::next_tick, print_message, settings::{gui::FileSelect, Gui}, timer, timer::TimerState, Process};
use game::{Game, Random};
use splits::{Files, Trigger};

asr::async_main!(stable);

#[derive(Gui)]
struct Settings {
    /// Random seed: (re)start the timer when the dice button is pressed
    #[default = true]
    dice: bool,
    /// Set seed: start the timer at the first tick of a new map (if it is not running)
    #[default = true]
    new_map: bool,
    /// Your splits file (.lss)
    ///
    /// The file that this timer has open. Write in the names of the segments when they split, such as "Mall [blueprint: Mall]", or put lines like "Mall = blueprint: Mall" in a text file next to it, with the same name but .txt. See README.md.
    #[filter(("LiveSplit splits", "*.lss"))]
    splits: FileSelect,
}

/// Shows whether the auto splitter works. The timers can show this variable in the layout; most of them do not show messages.
fn status(s: &str) { print_message(s); timer::set_variable("Factorio autosplitter", s); }

/// The settings, and what each segment waits for.
struct Config { settings: Settings, files: Files, triggers: Vec<Trigger>, wrong: Vec<String>, age: u64, #[cfg(feature = "fields")] fields: Fields }
impl Config {
    fn new() -> Self {
        Self { settings: Settings::register(), files: Files::default(), triggers: vec![], wrong: vec![], age: 0, #[cfg(feature = "fields")] fields: Fields::default() }
    }
    /// Each update. The files are looked at four times a second, so that they can be changed while the timer is open. Is there something new?
    fn update(&mut self) -> bool {
        self.settings.update();
        self.age += 1;
        if self.age % 30 != 1 { return false; }
        #[allow(unused_mut)] let mut new = self.files.update(&self.settings.splits.path);
        #[cfg(feature = "fields")] { new |= self.fields.update(self.files.names()); }
        if new {
            #[cfg(feature = "fields")] let field = |n: &str| self.fields.get(n);
            #[cfg(not(feature = "fields"))] let field = |_: &str| None;
            (self.triggers, self.wrong) = splits::resolve(self.files.names(), self.files.text(), field);
        }
        new
    }
    /// What to show when the game was found.
    fn status(&self) {
        status(&self.files.error().unwrap_or_else(|| {
            let n = self.triggers.iter().filter(|t| **t != Trigger::Manual).count();
            [format!("ready, {n} of {} segments split by themselves", self.triggers.len())].iter().chain(&self.wrong).cloned().collect::<Vec<_>>().join("; ")
        }));
    }
}

/// A text field in the settings for each segment. Only for timers that have such fields: others do not even load a program that asks for them.
/// A field cannot be taken away again, so those of segments that are gone stay until the auto splitter is loaded again.
#[cfg(feature = "fields")]
#[derive(Default)]
struct Fields { shown: Vec<String>, values: Vec<(String, String)> }
#[cfg(feature = "fields")]
impl Fields {
    fn key(name: &str) -> String { format!("trigger of {name}") }
    fn update(&mut self, names: &[String]) -> bool {
        use asr::settings::{gui, Map};
        for n in names {
            if self.shown.contains(n) { continue; }
            if self.shown.is_empty() {
                gui::add_title("fields", "When does each segment split?", 0);
                gui::set_tooltip("fields", "tech: NAME, achievement: NAME, alert: TEXT, blueprint: NAME, victory or manual. If it is empty, the name of the segment or the text file decides. See README.md.");
            }
            gui::add_text_input(&Self::key(n), if n.is_empty() { "(no name)" } else { n }, "");
            self.shown.push(n.clone());
        }
        let map = Map::load();
        let values = names.iter().map(|n| (n.clone(), map.get(&Self::key(n)).and_then(|v| v.get_string()).unwrap_or_default())).collect();
        let new = self.values != values;
        self.values = values;
        new
    }
    fn get(&self, name: &str) -> Option<String> { self.values.iter().find(|v| v.0 == name).map(|v| v.1.clone()) }
}

/// What was in the hand, and the last step that could be undone, at the update before.
#[derive(Default)]
struct Paste { held: Option<String>, last: Option<u64> }
impl Paste {
    /// The names of what was in the hand, if it was pasted since the last update.
    fn now(&mut self, g: &Game, map: u64) -> Option<Vec<String>> {
        let held = g.held_blueprint(map);
        let (tick, built) = g.last_step(map)?;
        // the tick is older after "undo"
        let pasted = built && self.last.is_some_and(|l| tick > l);
        let names = if pasted { [&held, &self.held].into_iter().flatten().map(|h| h.trim().to_string()).collect() } else { vec![] };
        *self = Self { held, last: Some(tick) };
        Some(names)
    }
}

/// Watches what all segments wait for, during a run in one map.
struct Watch { map: u64, age: usize, technologies: Vec<(String, Option<u64>)>, paste: Paste, before: Vec<(Trigger, bool)> }
impl Watch {
    fn new(map: u64) -> Self { Self { map, age: 0, technologies: vec![], paste: Paste::default(), before: vec![] } }
    /// To find a technology takes a while, so there is one for each update, and one that does not exist is looked for once a second.
    fn researched(&mut self, g: &Game, name: &str) -> Option<bool> {
        let i = self.technologies.iter().position(|t| t.0 == name).unwrap_or_else(|| { self.technologies.push((name.into(), None)); self.technologies.len() - 1 });
        if self.technologies[i].1.is_none() && self.age % 120 == i % 120 { self.technologies[i].1 = g.technology(self.map, name); }
        g.researched(self.technologies[i].1?)
    }
    /// What appeared since the last update. What was there already when it was looked at for the first time does not count.
    fn update(&mut self, g: &Game, triggers: &[Trigger]) -> Vec<Trigger> {
        let any = |f: fn(&Trigger) -> bool| triggers.iter().any(f);
        let popups = any(|t| matches!(t, Trigger::Achievement(_))).then(|| g.popups(self.map)).flatten();
        let alerts = any(|t| matches!(t, Trigger::Alert(_))).then(|| g.alerts(self.map)).flatten();
        let pasted = any(|t| matches!(t, Trigger::Blueprint(_))).then(|| self.paste.now(g, self.map)).flatten();
        let mut new = vec![];
        for (i, t) in triggers.iter().enumerate() {
            if triggers[..i].contains(t) { continue; }
            // None: it cannot be read now
            let there = match t {
                Trigger::Manual => None,
                Trigger::Tech(name) => self.researched(g, name),
                Trigger::Achievement(name) => popups.as_ref().map(|p| p.contains(name)),
                Trigger::Alert(text) => alerts.as_ref().map(|a| a.iter().any(|a| a.trim() == text)),
                Trigger::Blueprint(name) => pasted.as_ref().map(|p| p.contains(name)),
                Trigger::Victory => Some(g.victory_screen()),
            };
            let Some(there) = there else { continue };
            match self.before.iter_mut().find(|b| b.0 == *t) {
                Some(b) => { if there && !b.1 { new.push(t.clone()); } b.1 = there; }
                None => self.before.push((t.clone(), there)),
            }
        }
        self.age += 1;
        new
    }
}

/// On Linux the threads of the game are in the list of processes too.
fn is_process(id: &asr::ProcessId) -> bool {
    let id = format!("{id:?}").chars().filter(|c| c.is_ascii_digit()).collect::<String>();
    std::fs::read_to_string(format!("/mnt/proc/{id}/status")).map_or(true, |s| s.lines().any(|l| l.strip_prefix("Tgid:").is_some_and(|t| t.trim() == id)))
}

async fn main() {
    let mut config = Config::new();
    let mut said: Vec<String> = vec![];
    status("waiting for the game");
    loop {
        // Every process with this name: there may be a second game, or one whose memory may not be read.
        for id in ["factorio", "factorio.exe"].iter().flat_map(|n| Process::list_by_name(n).unwrap_or_default()).filter(is_process) {
            let Some(p) = Process::attach_by_pid(id) else { continue };
            let mut ran = false;
            p.until_closes(async {
                match Game::find(&p) {
                    Ok(g) => { ran = true; config.age = 0; config.update(); config.status(); run(&g, &mut config).await }
                    Err(e) => if !said.contains(&e) { status(&e); said.push(e); }
                }
            }).await;
            if ran { status("waiting for the game"); break; } // the list is old now
        }
        for _ in 0..240 { config.update(); next_tick().await; }
    }
}

async fn run(g: &Game<'_>, config: &mut Config) {
    let mut window: Option<(u64, String)> = None;                                 // the map generator, as it was
    let mut window_age = 0;                                                       // updates since it was opened
    let mut random: Option<Random> = None;                                        // before the window was read the last time
    let mut last_tick: Option<(u64, u64)> = None;                                 // map, tick
    let mut watch: Option<Watch> = None;
    loop {
        if config.update() { config.status(); }

        // The dice button
        let now = g.random(); let seen = g.seed();
        if let (Some((a, old)), Some((b, new)), Some(r)) = (&window, &seen, random) {
            window_age = if a == b { window_age + 1 } else { 0 };
            // The game also takes a random seed when it opens the window: nobody presses the button in the first quarter of a second.
            if window_age > 30 && !old.is_empty() && old != new && config.settings.dice && new.parse().is_ok_and(|s| r.gives(s)) {
                print_message(&format!("dice: seed {old} -> {new}"));
                if timer::state() != TimerState::NotRunning { timer::reset(); }
                timer::start();
            }
        }
        if seen.is_none() { window_age = 0; }
        window = seen; random = now;

        // The first tick of a map. A save that is loaded does not begin there.
        let map = g.map();
        let tick = map.and_then(|m| Some((m, g.tick(m)?)));
        if let Some((m, t)) = tick {
            let before = last_tick.filter(|l| l.0 == m).map(|l| l.1);
            if t > 0 && t < 60 && before.unwrap_or(0) == 0 && config.settings.new_map && timer::state() == TimerState::NotRunning {
                print_message(&format!("new map, tick {t}"));
                timer::start();
            }
        }
        last_tick = tick;

        // The splits: when what a segment waits for appears. The segments before it that did not split are skipped.
        let segment = (timer::state() == TimerState::Running).then(timer::current_split_index).flatten();
        if let (Some((m, _)), Some(i)) = (tick, segment) {
            if watch.as_ref().is_none_or(|w| w.map != m) { watch = Some(Watch::new(m)); }
            let new = watch.as_mut().unwrap().update(g, &config.triggers);
            let mut at = i as usize;
            for k in splits::due(&config.triggers, at, new) {
                print_message(&format!("split {k}: {:?}", config.triggers[k]));
                for _ in at..k { timer::skip_split(); }
                timer::split();
                at = k + 1;
            }
        } else { watch = None; }
        next_tick().await;
    }
}
