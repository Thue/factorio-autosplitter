//! host <auto splitter.wasm> <file with the splits> <number of segments> -- <command that starts the game>
//! Runs the auto splitter without a timer, and prints what it does. The game is started by this program, so that its memory may be read.
//! A line "split" / "reset" / "undosplit" in <file>.do is what the user would do by hand.
#[cfg(test)] #[path = "../../../src/splits.rs"] mod splits;
use livesplit_auto_splitting::{settings, time, Config, LogLevel, Runtime, Timer, TimerState};
use std::{fmt, fs, process::Command, sync::{Arc, Mutex}, thread::sleep, time::Instant};

struct Run { at: Option<usize>, n: usize, t0: Instant }
impl Run { fn say(&self, s: &str) { println!("{:9.3} {s}", self.t0.elapsed().as_secs_f64()); } }
#[derive(Clone)]
struct T(Arc<Mutex<Run>>);
impl Timer for T {
    fn state(&self) -> TimerState { let r = self.0.lock().unwrap(); match r.at { None => TimerState::NotRunning, Some(i) if i >= r.n => TimerState::Ended, _ => TimerState::Running } }
    fn current_split_index(&self) -> Option<usize> { self.0.lock().unwrap().at }
    fn segment_splitted(&self, i: usize) -> Option<bool> { self.0.lock().unwrap().at.filter(|&a| i < a).map(|_| true) }
    fn start(&mut self) { let mut r = self.0.lock().unwrap(); if r.at.is_none() { r.at = Some(0); r.say("START"); } else { r.say("start ignored"); } }
    fn split(&mut self) { let mut r = self.0.lock().unwrap(); if let Some(i) = r.at.filter(|&i| i < r.n) { r.at = Some(i + 1); r.say(&format!("SPLIT {i}")); } }
    
    fn skip_split(&mut self) { let mut r = self.0.lock().unwrap(); if let Some(i) = r.at.filter(|&i| i + 1 < r.n) { r.at = Some(i + 1); r.say(&format!("SKIP {i}")); } }
    fn undo_split(&mut self) { let mut r = self.0.lock().unwrap(); if let Some(i) = r.at.filter(|&i| i > 0) { r.at = Some(i - 1); r.say(&format!("UNDO {}", i - 1)); } }
    fn reset(&mut self) { let mut r = self.0.lock().unwrap(); r.at = None; r.say("RESET"); }
    fn set_game_time(&mut self, _: time::Duration) {} fn pause_game_time(&mut self) {} fn resume_game_time(&mut self) {}
    fn set_variable(&mut self, _: &str, s: &str) { println!("  status: {s}"); }
    fn log_auto_splitter(&mut self, m: fmt::Arguments) { self.0.lock().unwrap().say(&format!("  {m}")); }
    fn log_runtime(&mut self, m: fmt::Arguments, _: LogLevel) { self.0.lock().unwrap().say(&format!("  [runtime] {m}")); }
}
fn main() {
    let a: Vec<String> = std::env::args().collect();
    let (file, hand) = (a[2].clone(), format!("{}.do", a[2]));
    let mut game = Command::new(&a[5]).args(&a[6..]).spawn().unwrap();
    let mut timer = T(Arc::new(Mutex::new(Run { at: None, n: a[3].parse().unwrap(), t0: Instant::now() })));
    let mut map = settings::Map::new();
    map.insert("splits".into(), settings::Value::String(format!("/mnt{}", fs::canonicalize(&file).unwrap().display()).into()));
    let c = Runtime::new(Config::default()).unwrap().compile(&fs::read(&a[1]).unwrap()).unwrap();
    let s = c.instantiate(timer.clone(), Some(map), None).unwrap();
    let (mut worst, mut n) = (0.0f64, 0u32);
    while game.try_wait().unwrap().is_none() {
        let t = Instant::now();
        if let Err(e) = s.lock().update() { println!("CRASH {e:?}"); break; }
        let d = t.elapsed().as_secs_f64() * 1000.; n += 1; if n % 120 != 0 && d > worst && d > 4. { worst = d; println!("          (slowest update {d:.1} ms)"); }
        if n % 20 == 0 {
            if let Ok(x) = fs::read_to_string(&hand) { let _ = fs::remove_file(&hand); match x.trim() { "split" => timer.split(), "reset" => timer.reset(), "undosplit" => timer.undo_split(), _ => {} } }
        }
        sleep(s.tick_rate().saturating_sub(t.elapsed()));
    }
    let _ = game.kill();
}
