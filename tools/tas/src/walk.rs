//! Pathfind over the live map, including removed cut trees and spawned NPCs. US Rev 1.
use crate::{Result, play::Play};
use std::cmp::Reverse;
use std::collections::{BinaryHeap, HashMap, HashSet};
type Pt = (i32, i32);
const DIR: [(i32, i32, u16); 4] = [(0, 1, 32), (0, -1, 16), (-1, 0, 64), (1, 0, 128)];
const FIELD: u32 = 0x80565c9;
struct Grid {
    w: i32,
    h: i32,
    tiles: Vec<(u8, u8, u8)>,
    objects: HashSet<Pt>,
    surf: bool,
}
impl Grid {
    fn get(&self, (x, y): Pt) -> (u8, u8, u8) {
        if x < 0 || y < 0 || x >= self.w || y >= self.h {
            return (1, 0, 0);
        }
        self.tiles[(y * self.w + x) as usize]
    }
    fn path(
        &self,
        start: Pt,
        goal: Pt,
        mode: char,
        banned: &HashSet<(Pt, u16)>,
    ) -> Result<Vec<(Pt, u16)>> {
        let mut costs = HashMap::from([(start, 0)]);
        let mut parent = HashMap::new();
        let mut queue = BinaryHeap::from([Reverse((0, start))]);
        while let Some(Reverse((cost, p))) = queue.pop() {
            let dist = (p.0 - goal.0).abs() + (p.1 - goal.1).abs();
            let hit = match mode {
                't' | 'f' => dist == 1,
                'n' => p.1 == 0,
                's' => p.1 == self.h - 1,
                'e' => p.0 == self.w - 1,
                'w' => p.0 == 0,
                _ => p == goal,
            };
            if hit {
                let mut route = Vec::new();
                let mut cur = p;
                while cur != start {
                    let &(prev, dir) = parent.get(&cur).ok_or("no predecessor")?;
                    route.push((cur, dir));
                    cur = prev
                }
                route.reverse();
                return Ok(route);
            }
            if costs.get(&p) != Some(&cost) {
                continue;
            }
            let (_, e0, _) = self.get(p);
            for (dx, dy, dir) in DIR {
                if banned.contains(&(p, dir)) {
                    continue;
                }
                let mut q = (p.0 + dx, p.1 + dy);
                let mut tile = self.get(q);
                let jump = matches!(
                    (tile.2, dir),
                    (0x38, 128) | (0x39, 64) | (0x3a, 16) | (0x3b, 32)
                );
                if jump {
                    q = (q.0 + dx, q.1 + dy);
                    tile = self.get(q)
                }
                let (coll, e, b) = tile;
                if self.objects.contains(&q)
                    || coll != 0
                    || (e0 != 0 && e != 0 && e0 != e && e0 != 15 && e != 15 && !jump)
                {
                    continue;
                }
                if matches!(b,0x10..=0x15|0x19..=0x1b) && !self.surf {
                    continue;
                }
                if (matches!(b,0x60..=0x71|0x54..=0x57))
                    && (q != goal || !matches!(mode, 'g' | 'v'))
                {
                    continue;
                }
                let next = cost
                    + if jump {
                        21
                    } else if b == 2 {
                        14
                    } else {
                        10
                    };
                if costs.get(&q).is_none_or(|&old| old > next) {
                    costs.insert(q, next);
                    parent.insert(q, (p, dir));
                    queue.push(Reverse((next, q)))
                }
            }
        }
        Err(format!(
            "no path from {start:?} to {mode}{goal:?}, tile {:?}",
            self.get(goal)
        )
        .into())
    }
}
impl Play {
    pub fn sb(&self) -> u32 {
        self.r(0x3005008, 4)
    }
    pub fn map(&self) -> u32 {
        let p = self.sb();
        if (0x02000000..0x0203fff0).contains(&p) {
            self.r(p + 4, 1) * 1000 + self.r(p + 5, 1)
        } else {
            u32::MAX
        }
    }
    pub fn pos(&self) -> Pt {
        let p = self.sb();
        (self.r(p, 2) as i16 as i32, self.r(p + 2, 2) as i16 as i32)
    }
    fn locked(&self) -> bool {
        self.r(0x3000f9c, 1) != 0 || self.cb() != FIELD || self.r(0x2037ab8 + 7, 1) & 0x80 != 0
    }
    fn grid(&self, show: bool) -> Result<Grid> {
        let w = self.r(0x3005040, 4) as i32 - 15;
        let h = self.r(0x3005044, 4) as i32 - 14;
        if !(1..=500).contains(&w) || !(1..=500).contains(&h) || (w + 15) * (h + 14) > 0x2800 {
            return Err("no map".into());
        }
        let read_ptr = |x: usize| -> Result<usize> {
            let ptr = u32::from_le_bytes(self.cart.get(x..x + 4).ok_or("layout")?.try_into()?);
            Ok((ptr & 0xffffff) as usize)
        };
        let layout = (self.r(0x2036dfc, 4) & 0xffffff) as usize;
        let t1 = read_ptr(read_ptr(layout + 16)? + 20)?;
        let t2 = read_ptr(read_ptr(layout + 20)? + 20)?;
        let mut g = Grid {
            w,
            h,
            tiles: Vec::new(),
            objects: HashSet::new(),
            surf: self.r(0x2037078, 1) & 8 != 0,
        };
        for i in 1..16 {
            let a = 0x2036e38 + i * 36;
            if self.r(a, 1) & 1 != 0 {
                let pt = (self.r(a + 16, 2) as i32 - 7, self.r(a + 18, 2) as i32 - 7);
                g.objects.insert(pt);
                if show {
                    print!(" {}@{},{}", self.r(a + 8, 1), pt.0, pt.1)
                }
            }
        }
        let p = self.pos();
        if show {
            println!(
                " | {w}x{h} face={} lock={} cb={:x}",
                self.r(0x2036e50, 1) & 15,
                self.locked(),
                self.cb()
            )
        }
        for y in 0..h {
            let mut row = String::new();
            for x in 0..w {
                let tile = self.r(0x2031dfc + 2 * ((y + 7) * (w + 15) + x + 7) as u32, 2) as usize;
                let id = tile & 1023;
                let off = if id < 640 {
                    t1 + 4 * id
                } else {
                    t2 + 4 * (id - 640)
                };
                let b = *self.cart.get(off).ok_or("tile outside ROM")?;
                let c = ((tile >> 10) & 3) as u8;
                let e = (tile >> 12) as u8;
                g.tiles.push((c, e, b));
                if show {
                    row.push(if p == (x, y) {
                        '@'
                    } else if g.objects.contains(&(x, y)) {
                        'o'
                    } else {
                        match b {
                            0x38..=0x3b => 'v',
                            0x60..=0x71 => 'W',
                            0x54..=0x57 => ['>', '<', '^', 'v'][(b - 0x54) as usize],
                            _ if c != 0 => '#',
                            2 => ',',
                            0x10..=0x15 => '~',
                            _ => '.',
                        }
                    })
                }
            }
            if show {
                println!("{y:2} {row}")
            }
        }
        Ok(g)
    }
    fn active_task(&self, f: u32) -> bool {
        (0..16).any(|i| {
            let a = 0x3005090 + i * 40;
            self.r(a + 4, 1) != 0 && self.r(a, 4) == f
        })
    }
    pub fn settle(&mut self, yes: bool) -> Result<()> {
        for i in 0..6000 {
            if self.cb() == 0x8011115 {
                let flags = self.r(0x2022b4c, 4);
                if flags & 8 != 0 {
                    self.battle(16)?;
                    continue;
                }
                if flags & 0x80 != 0 {
                    return Err("Safari: explicit capture required".into());
                }
                if self.control() == 0x802e44d {
                    let cursor = self.r(0x2023ff8, 1);
                    self.tap(match cursor {
                        0 | 2 => 128,
                        1 => 32,
                        _ => 256,
                    });
                    continue;
                }
            }
            if i > 1 && !self.locked() && self.r(0x203707b, 1) == 0 {
                return Ok(());
            }
            self.frames(
                if i % 2 == 0 {
                    if yes { 256 } else { 1 }
                } else {
                    0
                },
                1,
            );
        }
        Err(format!("field timeout, callback {:x}", self.cb()).into())
    }
    fn one_step(&mut self, k: u16) -> Result<bool> {
        let before = self.pos();
        let map = self.map();
        let at = self.inputs.len();
        let state = self.c.snapshot()?;
        for delay in 0..=3 {
            if delay > 0 {
                self.c.restore(&state)?;
                self.inputs.truncate(at);
                self.frames(0, delay)
            }
            for _ in 0..27 {
                self.frames(k, 1);
                if self.map() != map || self.pos() != before || self.locked() {
                    break;
                }
            }
            self.frames(0, 3);
            for _ in 0..52 {
                if self.map() != map || self.locked() || self.r(0x203707b, 1) == 0 {
                    break;
                }
                self.frames(0, 1)
            }
            self.frames(0, 3);
            if (self.active_task(0x807f635) || self.active_task(0x80d098d))
                && self.r(0x2022b4c, 4) & 8 == 0
            {
                continue;
            }
            return Ok(self.map() != map || self.pos() != before || self.locked());
        }
        // FRLG has a separate encounter generator. Waiting may not change it; run away.
        self.settle(false)?;
        Ok(true)
    }
    pub fn walk(&mut self, t: &str) -> Result<()> {
        if t == "grid" {
            self.grid(true)?;
            return Ok(());
        }
        let entry = self.map();
        let mut mode = t.chars().next().ok_or("empty target")?;
        let mut goal = if t.len() == 1 {
            (0, 0)
        } else {
            let (x, y) = t[1..].split_once(',').ok_or("expected x,y")?;
            (x.parse()?, y.parse()?)
        };
        let mut banned = HashSet::new();
        let mut final_step = None;
        for _ in 0..400 {
            self.settle(false)?;
            let curr = self.map();
            if curr != entry {
                println!(
                    "{} map {}.{} at {:?}",
                    self.inputs.len(),
                    curr / 1000,
                    curr % 1000,
                    self.pos()
                );
                return Ok(());
            }
            let pos = self.pos();
            let grid = self.grid(false)?;
            if mode == 'v' {
                let (_, _, b) = grid.get(goal);
                let k = match b {
                    0x62 | 0x6c | 0x6e => 128,
                    0x63 | 0x6d | 0x6f => 64,
                    0x64 => 16,
                    0x65 => 32,
                    0x69 | 0x60 if grid.get(goal).0 != 0 => {
                        goal.1 += 1;
                        16
                    }
                    _ => 0,
                };
                final_step = Some(k);
                mode = 'g'
            }
            let path = grid.path(pos, goal, mode, &banned)?;
            if let Some(&(_, dir)) = path.first() {
                if !self.one_step(dir)? {
                    banned.insert((pos, dir));
                }
                continue;
            }
            if matches!(mode, 't' | 'f') {
                let (i, (_, _, dir)) = DIR
                    .iter()
                    .enumerate()
                    .find(|(_, d)| pos.0 + d.0 == goal.0 && pos.1 + d.1 == goal.1)
                    .ok_or("not adjacent")?;
                if self.r(0x2036e50, 1) & 15 != i as u32 + 1 {
                    self.frames(*dir, 1);
                    self.frames(0, 10)
                }
                if self.pos() != pos || self.r(0x2036e50, 1) & 15 != i as u32 + 1 {
                    return Err("failed to face target".into());
                }
                if mode == 't' {
                    self.tap(256);
                    self.frames(0, 5)
                }
                return Ok(());
            }
            let k = match mode {
                'n' => 16,
                's' => 32,
                'w' => 64,
                'e' => 128,
                _ => final_step.unwrap_or(0),
            };
            if k != 0 {
                self.one_step(k)?;
                self.frames(0, 18)
            }
            if k != 0 || final_step.is_some() {
                self.settle(false)?;
                if self.map() == entry {
                    return Err(format!("no warp at {pos:?} {t}").into());
                }
            }
            return Ok(());
        }
        Err("navigation step limit".into())
    }
}
