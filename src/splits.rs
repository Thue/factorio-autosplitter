//! What each segment waits for. The names of the segments come from the splits file (.lss) of the timer. For each segment, the first of these counts:
//! its field in the settings (only in the build with fields), [brackets] at the end of its name, a line "NAME = TRIGGER" in the text file next to the splits file.
//! This file does not use the timer or the game, so that `cargo test` in tests/host can test it.
use std::{fs, time::SystemTime};

#[derive(PartialEq, Clone, Debug)]
pub enum Trigger { Manual, Tech(String), Achievement(String), Alert(String), Blueprint(String), Victory }

pub fn trigger(s: &str) -> Option<Trigger> {
    let (kind, name) = s.split_once(':').map_or((s.trim(), None), |(k, n)| (k.trim(), Some(n.trim()).filter(|n| !n.is_empty())));
    Some(match (kind.to_lowercase().as_str(), name.map(str::to_string)) {
        ("tech", Some(n)) => Trigger::Tech(n), ("achievement", Some(n)) => Trigger::Achievement(n),
        ("alert", Some(n)) => Trigger::Alert(n), ("blueprint", Some(n)) => Trigger::Blueprint(n),
        ("victory", None) => Trigger::Victory, ("manual", None) => Trigger::Manual,
        _ => return None,
    })
}

fn unescape(s: &str) -> String {
    let (mut out, mut rest) = (String::new(), s);
    while let Some(i) = rest.find('&') {
        out.push_str(&rest[..i]); rest = &rest[i..];
        let c = rest.find(';').and_then(|e| {
            let c = match &rest[1..e] {
                "amp" => '&', "lt" => '<', "gt" => '>', "quot" => '"', "apos" => '\'',
                n => char::from_u32(match n.strip_prefix("#x") { Some(h) => u32::from_str_radix(h, 16).ok()?, None => n.strip_prefix('#')?.parse().ok()? })?,
            };
            Some((c, e + 1))
        });
        let (c, n) = c.unwrap_or(('&', 1));
        out.push(c); rest = &rest[n..];
    }
    out + rest
}

/// The names of the segments in a splits file. None if it is not a (complete) splits file.
pub fn segments(xml: &str) -> Option<Vec<String>> {
    let all = xml.split_once("<Segments>")?.1.split_once("</Segments>")?.0;
    all.split("<Segment>").skip(1).map(|s| {
        // the name comes before anything else that has a name
        let s = s.trim_start();
        if s.starts_with("<Name/>") || s.starts_with("<Name />") { return Some(String::new()); }
        Some(unescape(s.split_once("<Name>")?.1.split_once("</Name>")?.0))
    }).collect()
}

/// The name without the marks for subsplits ("-Name", "{Group}Name"), and without upper case.
fn plain(name: &str) -> String {
    let n = name.trim();
    let n = n.strip_prefix('-').or_else(|| n.strip_prefix('{').and_then(|r| r.split_once('}')).map(|r| r.1)).unwrap_or(n);
    n.trim().to_lowercase()
}

/// "Mall [blueprint: Mall]". A name may have other brackets too: Some(Err) only if it looks like a mistake.
fn brackets(name: &str) -> Option<Result<Trigger, String>> {
    let n = name.trim().strip_suffix(']')?;
    let all = || n.match_indices('[').map(|(i, _)| &n[i + 1..]);
    all().find_map(trigger).map(Ok).or_else(|| all().find(|b| b.contains(':')).map(|b| Err(b.to_string())))
}

/// The trigger for each segment, and what is wrong.
pub fn resolve(names: &[String], text: &str, field: impl Fn(&str) -> Option<String>) -> (Vec<Trigger>, Vec<String>) {
    let (mut wrong, plains) = (vec![], names.iter().map(|n| plain(n)).collect::<Vec<_>>());
    let mut lines: Vec<(String, Trigger)> = vec![];
    for l in text.trim_start_matches('\u{feff}').lines().map(str::trim).filter(|l| !l.is_empty() && !l.starts_with('#')) {
        // there may be a "=" in the names too
        let parts: Vec<_> = l.match_indices('=').map(|(i, _)| (plain(&l[..i]), trigger(&l[i + 1..]))).collect();
        match parts.iter().find(|p| plains.contains(&p.0)).or(parts.iter().find(|p| p.1.is_some())) {
            Some((name, Some(t))) => {
                if !plains.contains(name) { wrong.push(format!("no segment for the line: {l}")); }
                else if lines.iter().any(|x| x.0 == *name) { wrong.push(format!("a second line for the same segment: {l}")); }
                else { lines.push((name.clone(), t.clone())); }
            }
            _ => wrong.push(format!("not understood: {l}")),
        }
    }
    let all = names.iter().zip(&plains).map(|(name, plain)| {
        if let Some(f) = field(name).filter(|f| !f.trim().is_empty()) {
            return trigger(&f).unwrap_or_else(|| { wrong.push(format!("not understood: {f}")); Trigger::Manual });
        }
        match brackets(name) {
            Some(Ok(t)) => return t,
            Some(Err(b)) => wrong.push(format!("not understood: [{b}]")),
            None => {}
        }
        lines.iter().find(|l| l.0 == *plain).map_or(Trigger::Manual, |l| l.1.clone())
    }).collect();
    (all, wrong)
}

/// The segments that split now, if these triggers appeared. It may be a later segment than the current one: then those between are skipped.
/// If more segments have the same trigger, only the first can split before its turn: else the same blueprint, pasted again, would skip a part of the run.
pub fn due(triggers: &[Trigger], current: usize, mut new: Vec<Trigger>) -> Vec<usize> {
    let (mut at, mut all) = (current, vec![]);
    for k in current..triggers.len() {
        let Some(n) = new.iter().position(|t| *t == triggers[k]) else { continue };
        if k > at && triggers[..k].contains(&triggers[k]) { continue; }
        new.remove(n); all.push(k); at = k + 1;
    }
    all
}

/// A file that is read again when it changes.
#[derive(Default)]
struct File { stamp: Option<(SystemTime, u64)>, text: Option<String> }
impl File {
    fn update(&mut self, path: &str) -> bool {
        let stamp = fs::metadata(path).ok().and_then(|m| Some((m.modified().ok()?, m.len())));
        if stamp == self.stamp && (stamp.is_none() || self.text.is_some()) { return false; }
        *self = File { stamp, text: fs::read_to_string(path).ok() };
        true
    }
}

/// The splits file and the text file next to it.
#[derive(Default)]
pub struct Files { path: String, splits: File, lines: File, names: Option<Vec<String>> }
impl Files {
    /// Did something change?
    pub fn update(&mut self, path: &str) -> bool {
        let other = path != self.path;
        if other { *self = Files { path: path.into(), ..Default::default() }; }
        if path.is_empty() { return other; }
        let new = self.splits.update(path);
        if new {
            // only the names are kept: the file has all runs in it, and can be big
            let text = self.splits.text.as_mut().map(std::mem::take);
            let names = text.as_deref().and_then(segments);
            // it may be read while the timer writes it: keep the names, and try again
            if names.is_none() { self.splits.text = None; }
            if names.is_some() || self.splits.stamp.is_none() || other { self.names = names; }
        }
        self.lines.update(&format!("{}.txt", path.rsplit_once('.').map_or(path, |p| p.0))) || new || other
    }
    pub fn names(&self) -> &[String] { self.names.as_deref().unwrap_or(&[]) }
    pub fn text(&self) -> &str { self.lines.text.as_deref().unwrap_or("") }
    pub fn error(&self) -> Option<String> {
        if self.path.is_empty() { return Some("ready, but no splits file (.lss) is chosen in the settings".into()); }
        self.names.is_none().then(|| format!("this is not a splits file (.lss) that can be read: {}", self.path.trim_start_matches("/mnt")))
    }
}

#[cfg(test)]
mod tests {
    use super::{Trigger::*, *};
    fn names(n: &[&str]) -> Vec<String> { n.iter().map(|s| s.to_string()).collect() }
    fn go(n: &[&str], text: &str) -> (Vec<Trigger>, Vec<String>) { resolve(&names(n), text, |_| None) }
    #[test] fn triggers() {
        assert_eq!(trigger(" Tech : automation "), Some(Tech("automation".into())));
        assert_eq!(trigger("alert: a: b"), Some(Alert("a: b".into())));
        assert_eq!(trigger("VICTORY"), Some(Victory));
        for bad in ["", "tech", "tech:", "teck: automation", "victory: x", "optional"] { assert_eq!(trigger(bad), None, "{bad}"); }
    }
    #[test] fn splits_file() {
        let x = "<Run><GameName>G</GameName><Segments><Segment><Name>A &amp; B &#x41;&#66; &lt;x&gt; & c</Name><Icon/><SplitTimes/></Segment>\r\n  <Segment>\r\n <Name />\r\n<Icon /></Segment><Segment><Name/></Segment></Segments><SegmentGroups/></Run>";
        assert_eq!(segments(x), Some(names(&["A & B AB <x> & c", "", ""])));
        assert_eq!(segments(&x[..150]), None);
        assert_eq!(segments("tech: automation"), None);
    }
    #[test] fn by_name_in_any_order() {
        let (t, w) = go(&["Automation", "Clean up", "-Starter mall", "{Group} End"], "\u{feff}# comment\r\nend=victory\r\n\r\nstarter MALL = blueprint: Mall\r\nAutomation = tech: automation\r\n");
        assert_eq!(t, [Tech("automation".into()), Manual, Blueprint("Mall".into()), Victory]);
        assert!(w.is_empty(), "{w:?}");
    }
    #[test] fn mistakes_are_told() {
        let (t, w) = go(&["A", "B [teck: x]", "C [optional]"], "Old = tech: a\ntech: automation\nA = tech: a\nA = tech: b\nB = nonsense");
        assert_eq!(t, [Tech("a".into()), Manual, Manual]);
        assert_eq!(w, ["no segment for the line: Old = tech: a", "not understood: tech: automation", "a second line for the same segment: A = tech: b", "not understood: B = nonsense", "not understood: [teck: x]"]);
    }
    #[test] fn brackets_and_equal_signs() {
        let (t, w) = go(&["M [blueprint: [item=iron-plate] Mall [v2]]", "x = y", "Win [victory]", "C [optional]"], "x = y = blueprint: [item=pipe] P\nC [optional] = tech: c\nM [blueprint: [item=iron-plate] Mall [v2]] = tech: no");
        assert_eq!(t, [Blueprint("[item=iron-plate] Mall [v2]".into()), Blueprint("[item=pipe] P".into()), Victory, Tech("c".into())]);
        assert!(w.is_empty(), "{w:?}");
    }
    #[test] fn later_segments() {
        let b = |n: &str| Blueprint(n.into());
        let t = [Manual, b("Mall"), Tech("a".into()), Manual, b("Mall"), b("Mall"), Victory];
        let d = |at, new: &[Trigger]| due(&t, at, new.to_vec());
        assert_eq!(d(0, &[b("Mall")]), [1]);
        assert_eq!(d(0, &[Victory, Tech("a".into())]), [2, 6]);
        assert!(d(2, &[b("Mall")]).is_empty(), "not before its turn");
        assert_eq!(d(4, &[b("Mall")]), [4], "one paste, one split");
        assert!(d(3, &[Tech("a".into())]).is_empty() && d(7, &[Victory]).is_empty() && d(0, &[]).is_empty());
    }
    #[test] fn fields_come_first() {
        let (t, w) = resolve(&names(&["A [victory]", "B", "C"]), "B = victory\nC = victory", |n| Some(match n { "A [victory]" => "manual", "B" => "tech: b", _ => " " }.into()));
        assert_eq!((t, w), (vec![Manual, Tech("b".into()), Victory], vec![]));
    }
    #[test] fn files_are_read_again() {
        let d = std::env::temp_dir().join(format!("as-splits-{}", std::process::id())); fs::create_dir_all(&d).unwrap();
        let (lss, txt) = (d.join("any%.lss"), d.join("any%.txt")); let p = lss.to_str().unwrap();
        let x = |n: &str| format!("<Segments><Segment><Name>{n}</Name></Segment></Segments>");
        let mut f = Files::default();
        assert!(!f.update("")); assert!(f.error().is_some());
        assert!(f.update(p)); assert!(f.error().unwrap().contains("any%.lss"));
        fs::write(&lss, x("A")).unwrap(); assert!(f.update(p)); assert_eq!((f.names(), f.text(), f.error()), (&names(&["A"])[..], "", None)); assert!(!f.update(p));
        fs::write(&txt, "A = victory").unwrap(); assert!(f.update(p)); assert_eq!(f.text(), "A = victory"); assert!(!f.update(p));
        fs::write(&lss, "<Segments><Segm").unwrap(); f.update(p); assert_eq!(f.names(), names(&["A"]), "half written");
        fs::write(&lss, x("Longer")).unwrap(); assert!(f.update(p)); assert_eq!(f.names(), names(&["Longer"]));
        fs::remove_dir_all(&d).unwrap();
    }
}
