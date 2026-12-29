//! Reading the state of the game from its memory. Only reads. See NOTES.md for how things were found.
use crate::layout::{self, Name, Offsets, N};
use asr::{Address, Process};

pub struct Game<'a> { p: &'a Process, o: &'static Offsets, names: [u64; N], random: u64 }

impl<'a> Game<'a> {
    pub fn find(p: &'a Process) -> Result<Self, String> { layout::find(p).map(|(o, names, random)| Self { p, o, names, random }) }
    fn global(&self) -> Option<u64> { self.ptr(self.names[Name::Global as usize]) }
    /// Is the object at this address of this class?
    fn is(&self, a: u64, class: Name) -> bool { self.ptr(a) == Some(self.names[class as usize] + if self.o.windows { 0 } else { 16 }) }
    fn u16(&self, a: u64) -> Option<u16> { self.p.read(Address::new(a)).ok() }
    fn u32(&self, a: u64) -> Option<u32> { self.p.read(Address::new(a)).ok() }
    /// A pointer, or None if it is null.
    fn ptr(&self, a: u64) -> Option<u64> { self.p.read::<u64>(Address::new(a)).ok().filter(|&x| x > 0xffff) }
    /// std::string
    fn text(&self, a: u64) -> Option<String> {
        let (at, len) = if self.o.windows {
            // a short text is in the string itself
            let [at, _, len, room]: [u64; 4] = self.p.read(Address::new(a)).ok()?;
            (if room < 16 { a } else { at }, len)
        } else { let [at, len]: [u64; 2] = self.p.read(Address::new(a)).ok()?; (at, len) };
        if len > 1000 { return None; }
        let mut b = vec![0; len as usize];
        self.p.read_into_buf(Address::new(at), &mut b).ok()?;
        String::from_utf8(b).ok()
    }
    /// The elements of a std::vector of pointers.
    fn pointers(&self, a: u64) -> Option<Vec<u64>> {
        let [b, e]: [u64; 2] = self.p.read(Address::new(a)).ok()?;
        let n = e.checked_sub(b)? / 8;
        if n > 1000 { return None; }
        self.p.read_vec(Address::new(b), n as usize).ok()
    }

    /// The windows and modes of the game, the newest last.
    fn states(&self) -> Option<Vec<u64>> { self.pointers(self.ptr(self.global()? + 0x168)? + self.o.states) }
    pub fn victory_screen(&self) -> bool { self.states().is_some_and(|s| s.iter().any(|&s| self.is(s, Name::FinishedGame))) }
    /// The window of the map generator, if it is open, and the text of its seed.
    pub fn seed(&self) -> Option<(u64, String)> {
        let s = *self.states()?.last()?;
        if !self.is(s, Name::MapGenerator) { return None; }
        let gui = self.ptr(s + 0x10)?;
        Some((gui, self.text(gui + self.o.seed)?))
    }
    pub fn random(&self) -> Option<Random> { self.p.read(Address::new(self.ptr(self.global()? + self.random)?)).ok().map(Random) }

    pub fn map(&self) -> Option<u64> { self.ptr(self.ptr(self.global()? + 0x78)? + self.o.map) }
    pub fn tick(&self, map: u64) -> Option<u64> { self.p.read(Address::new(map + self.o.tick)).ok() }
    /// The address of a technology of the force "player".
    pub fn technology(&self, map: u64, name: &str) -> Option<u64> {
        let list = self.ptr(map + self.o.forces)?;
        let force = (0..4).filter_map(|i| self.ptr(list + i * 8)).find(|f| self.text(f + self.o.force_name).as_deref() == Some("player"))?;
        let all = self.ptr(force + self.o.technologies)?;
        let [b, e]: [u64; 2] = self.p.read(Address::new(all + 8)).ok()?;
        if e.checked_sub(b)? > 10000 * self.o.technology_size { return None; }
        (b..e).step_by(self.o.technology_size as usize).find(|&t| self.ptr(t).and_then(|p| self.text(p + 8)).as_deref() == Some(name))
    }
    pub fn researched(&self, technology: u64) -> Option<bool> {
        let prototype = self.ptr(technology)?;
        let [level, last]: [u32; 2] = self.p.read(Address::new(prototype + self.o.level)).ok()?;
        Some(self.u32(technology + self.o.research_count)? > last.wrapping_sub(level))
    }
    /// The achievements whose popups are on the screen.
    pub fn popups(&self, map: u64) -> Option<Vec<String>> {
        let view = self.view(map)?;
        let all = self.ptr(self.names[Name::Achievements as usize])?;
        Some(self.pointers(self.ptr(view + self.o.popups)? + 0x58)?.iter().filter_map(|w| {
            let id: u16 = self.p.read(Address::new(w + self.o.popup_id)).ok()?;
            self.text(self.ptr(all + id as u64 * 8)? + 8)
        }).collect())
    }
    /// The first element of the tree of a std::map, and the two below an element. None if there is none.
    fn root(&self, a: u64) -> Option<u64> {
        if self.o.windows { self.ptr(self.ptr(a)? + 8).filter(|&n| matches!(self.p.read::<u8>(Address::new(n + 0x19)), Ok(0))) } else { self.ptr(a) }
    }
    fn below(&self, n: u64) -> [Option<u64>; 2] {
        if self.o.windows { [0, 0x10].map(|k| self.ptr(n + k).filter(|&n| matches!(self.p.read::<u8>(Address::new(n + 0x19)), Ok(0)))) }
        else { [0x10, 0x18].map(|k| self.ptr(n + k)) }
    }
    /// The addresses of the entries of a std::map, given its root. `align`: of the entries, 4 or 8 bytes.
    fn entries(&self, root: u64, align: u64) -> Option<Vec<u64>> {
        self.ptr(root).or_else(|| (!self.o.windows).then_some(0))?;
        let (mut todo, mut found) = (Vec::from_iter(self.root(root)), vec![]);
        while let Some(n) = todo.pop() {
            if found.len() > 100_000 { return None; }
            todo.extend(self.below(n).into_iter().flatten());
            found.push(n + self.entry_at(align));
        }
        Some(found)
    }
    fn entry_at(&self, align: u64) -> u64 { if self.o.windows && align == 4 { 0x1c } else { 0x20 } }
    /// The entry of a std::map with a blueprint's number (player, number) as key.
    fn entry(&self, root: u64, align: u64, (player, number): (u16, u32)) -> Option<u64> {
        let mut n = self.root(root)?;
        for _ in 0..64 {
            let e = n + self.entry_at(align);
            let (k, want) = ((self.u32(e + 4)?, self.u16(e)?), (number, player));
            if k == want { return Some(e); }
            n = self.below(n)[(k < want) as usize]?;
        }
        None
    }
    fn game(&self, map: u64) -> Option<u64> { self.ptr(map + self.o.game) }
    fn view(&self, map: u64) -> Option<u64> { self.ptr(self.game(map)? + self.o.view) }
    /// The player at this computer.
    fn player(&self, map: u64) -> Option<u64> {
        self.game(map).and_then(|g| self.ptr(g + self.o.local_player))
            .or_else(|| self.view(map).and_then(|v| self.ptr(v + self.o.view_player)))
            .or_else(|| self.ptr(self.ptr(map + self.o.players)?))
    }
    /// The messages of the programmable speakers that the player sees.
    pub fn alerts(&self, map: u64) -> Option<Vec<String>> {
        let mut found = vec![];
        for surface in self.entries(self.player(map)? + self.o.alerts, 8)? {
            let [b, e]: [u64; 2] = self.p.read(Address::new(surface + 8)).ok()?;
            if e.checked_sub(b)? > 1000 * 0xd0 { return None; }
            found.extend((b..e).step_by(0xd0).filter_map(|a| self.text(a + 0x60)));
        }
        Some(found)
    }

    /// The name of the blueprint in the hand of the player: of an item, or from the library. Of a book: the blueprint that is chosen in it.
    pub fn held_blueprint(&self, map: u64) -> Option<String> { self.held_item(map).or_else(|| self.held_record(map)) }
    fn held_item(&self, map: u64) -> Option<String> {
        let c = self.ptr(self.player(map)? + self.o.controller)?;
        let stack = if self.is(c, Name::Character) { self.ptr(c + self.o.character)? + self.o.hand }
            else if self.is(c, Name::Remote) { c + self.o.remote_hand } else if self.is(c, Name::God) { c + self.o.god_hand } else { return None };
        let mut item = self.ptr(stack + 8)?;
        for _ in 0..20 {
            if self.is(item, Name::Blueprint) { return self.text(item + 0x48); }
            if !self.is(item, Name::Book) { return None; }
            let page = self.u16(item + 0x118)?;
            if page >= self.u16(item + 0x98)? { return None; }
            item = self.ptr(self.ptr(item + 0x90)? + page as u64 * 0x18 + 8)?;
        }
        None
    }
    fn held_record(&self, map: u64) -> Option<String> {
        let player = self.player(map)?;
        let index = self.u16(player + 0x28)?;
        let id = self.entries(map + self.o.library_hands, 4)?.into_iter().find(|&e| self.u16(e) == Some(index))? + 4;
        let mut record = self.ptr(self.entry(map + self.o.library_index, 8, (self.u16(id)?, self.u32(id + 4)?))? + 8)?;
        for _ in 0..20 {
            if !self.is(record, Name::BookRecord) { return self.text(record + 0x28); }
            // the page of a book that this player chose, else the page of the book itself
            let id = (self.u16(record + 8)?, self.u32(record + 12)?);
            let page = self.entry(player + self.o.book_pages, 4, id).and_then(|e| self.u16(e + 8)).or_else(|| self.u16(record + 0x60))?;
            record = *self.pointers(record + 0x48)?.get(page as usize)?;
            if record == 0 { return None; }
        }
        None
    }
    /// The newest step that the player could undo: its tick, and whether it built something (and did not only remove or rotate).
    pub fn last_step(&self, map: u64) -> Option<(u64, bool)> {
        let steps = self.player(map)? + self.o.undo;
        let step = if self.o.windows {
            // std::deque with a block for each element: address of the list of blocks, its length, first element, number of elements
            let [blocks, length, first, count]: [u64; 4] = self.p.read(Address::new(steps + 8)).ok()?;
            if count == 0 { return Some((0, false)); }
            self.ptr(blocks + (first + count - 1) % length.max(1) * 8)?
        } else {
            // the end of a std::deque with 7 elements of 0x48 bytes in each block
            let [end, first, _, block]: [u64; 4] = self.p.read(Address::new(steps)).ok()?;
            if end == self.p.read::<u64>(Address::new(steps - 0x20)).ok()? { return Some((0, false)); }
            if end == first { self.ptr(block - 8)? + 6 * 0x48 } else { end - 0x48 }
        };
        let tick = self.p.read(Address::new(step + 0x20)).ok()?;
        let built = self.pointers(step + 8)?.iter().any(|&a| {
            ![Name::RemovedEntity, Name::RemovedTile, Name::RemovedWire, Name::Rotated].iter().any(|&n| self.is(a, n))
        });
        Some((tick, built))
    }
}

/// The game's random generator. The dice button takes the next number from it, a seed that was typed does not come from there.
#[derive(Clone, Copy)]
pub struct Random([u32; 3]);
impl Random {
    fn next(&mut self) -> u32 {
        let [a, b, c] = self.0;
        self.0 = [((a << 13) ^ a) >> 19 ^ (a & !1) << 12, ((b << 2) ^ b) >> 25 ^ (b & !7) << 4, ((c << 3) ^ c) >> 11 ^ (c & !15) << 17];
        self.0[0] ^ self.0[1] ^ self.0[2]
    }
    /// Is this seed one of the next numbers? Other parts of the game take numbers too, so it need not be the first.
    pub fn gives(mut self, seed: u32) -> bool { (0..100_000).any(|_| { let x = self.next().wrapping_add(1); x.max(1) == seed }) }
}
