//! Pathfind over the live map, including removed cut trees and spawned NPCs. US Rev 1.
use crate::{Result, play::Play};
use std::cmp::Reverse;
use std::collections::{BinaryHeap, HashMap, HashSet};
type Pt = (i32, i32);
mod eleven;
const DIR: [(i32, i32, u16); 4] = [(0, 1, 32), (0, -1, 16), (-1, 0, 64), (1, 0, 128)];
const FIELD: u32 = 0x80565c9;
// "Can't escape" by itself does not identify a trap: failing a slower
// speed check advances a turn. Require a displayed trapping effect *and*
// a subsequent refusal before using an emergency capture. Never consult
// binding counters or future wild actions.
#[derive(Default)]
struct Bound {
    trapped: bool,
    denied: bool,
}
impl Bound {
    fn observe(&mut self, s: &str) {
        if s.contains("APPEARED")
            || s.contains("GOT AWAY")
            || s.contains("WAS FREED FROM")
            || s.contains("WAS RELEASED FROM")
        {
            *self = Self::default();
        } else if s.contains(" USED ") {
            self.denied = false;
        } else if (s.contains("CAN'T ESCAPE NOW!") && !s.starts_with("WILD "))
            || s.contains("TRAPPED IN THE VORTEX")
            || s.contains("WAS WRAPPED BY")
            || (s.starts_with("WILD ") && s.contains(" CLAMPED ") && s.ends_with('!'))
            || s.contains("WAS CLAMPED BY")
            || s.contains("TRAPPED BY SAND TOMB")
            || s.contains("SQUEEZED BY")
            || s.contains("IS HURT BY FIRE SPIN")
            || s.contains("IS HURT BY WHIRLPOOL")
        {
            self.trapped = true;
        } else if s.contains("CAN'T ESCAPE!") {
            self.denied = self.trapped;
        }
    }
}
#[test]
fn clamp_needs_success_text_then_a_denied_run() {
    let mut b = Bound::default();
    for l in [
        "WILD SALAMENCE APPEARED!",
        "CAN'T ESCAPE!",
        "WILD SALAMENCE USED CLAMP!",
        "WILD SALAMENCE'S ATTACK MISSED!",
        "CAN'T ESCAPE!",
        "WILD SALAMENCE USED CLAMP!",
    ] {
        b.observe(l);
        assert!(!b.trapped && !b.denied);
    }
    b.observe("WILD SALAMENCE CLAMPED SABLEYE!");
    assert!(b.trapped && !b.denied);
    b.observe("CAN'T ESCAPE!");
    assert!(b.denied);
    b.observe("SABLEYE WAS FREED FROM CLAMP!");
    assert!(!b.trapped && !b.denied);
}
#[test]
fn ordinary_run_failure_is_not_a_bind() {
    let mut b = Bound::default();
    for l in [
        "WILD KABUTOPS APPEARED!",
        "CAN'T ESCAPE!",
        "WILD KABUTOPS USED FIRE SPIN!",
        "CYNDAQUIL WAS TRAPPED IN THE VORTEX!",
        "CYNDAQUIL IS HURT BY FIRE SPIN!",
    ] {
        b.observe(l);
        assert!(!b.denied);
    }
    b.observe("CAN'T ESCAPE!");
    assert!(b.denied);
    b.observe("CYNDAQUIL WAS FREED FROM FIRE SPIN!");
    b.observe("CAN'T ESCAPE!");
    assert!(!b.denied);
    for line in [
        "ROSELIA APPEARED!",
        "CAN'T ESCAPE!",
        "WILD ROSELIA USED MEAN LOOK!",
        "HUNTAIL CAN'T ESCAPE NOW!",
    ] {
        b.observe(line);
        assert!(!b.denied);
    }
    b.observe("CAN'T ESCAPE! ");
    assert!(b.denied);
    b.observe("WILD X APPEARED!");
    b.observe("CAN'T ESCAPE!");
    assert!(!b.denied);
    for l in [
        "WILD X USED WRAP!",
        "WILD X'S ATTACK MISSED!",
        "CAN'T ESCAPE!",
        "CAN'T ESCAPE!",
    ] {
        b.observe(l);
        assert!(!b.denied);
    }
}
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
    ) -> Result<Option<(Pt, u16)>> {
        // Costs and the first edge share one u32. We never consume the rest
        // of a path: moving can change NPC collisions before the next step.
        // The heap sorts by cost, then x, then y, as in the original solver.
        let index = |(x, y): Pt| (y * self.w + x) as usize;
        let mut cells = vec![u32::MAX; self.tiles.len()];
        if start.0 < 0 || start.1 < 0 || start.0 >= self.w || start.1 >= self.h {
            return Err("walker outside map".into());
        }
        cells[index(start)] = 0;
        let mut queue = BinaryHeap::with_capacity(128);
        queue.push(Reverse(((start.0 as u64) << 9) | start.1 as u64));
        let grass_cost = if crate::coach::active() { 90 } else { 14 };
        while let Some(Reverse(packed)) = queue.pop() {
            let p = (((packed >> 9) & 511) as i32, (packed & 511) as i32);
            let cost = (packed >> 18) as u32;
            let record = cells[index(p)];
            if record >> 16 != cost {
                continue;
            }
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
                if p == start {
                    return Ok(None);
                }
                let first = (record & 0x3fff) as i32;
                return Ok(Some((
                    (first % self.w, first / self.w),
                    DIR[((record >> 14) & 3) as usize].2,
                )));
            }
            let (_, e0, _) = self.get(p);
            for (k, (dx, dy, dir)) in DIR.into_iter().enumerate() {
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
                if matches!(b, 0x60..=0x71) && (q != goal || !matches!(mode, 'g' | 'v')) {
                    continue;
                }
                let mut slide = 0;
                if (0x54..=0x57).contains(&b) {
                    let mut direction = (0, 0);
                    while slide < 160 {
                        match self.get(q).2 {
                            0x54 => direction = (1, 0),
                            0x55 => direction = (-1, 0),
                            0x56 => direction = (0, -1),
                            0x57 => direction = (0, 1),
                            0x58 => break,
                            _ => (),
                        }
                        let dst = (q.0 + direction.0, q.1 + direction.1);
                        if self.get(dst).0 != 0 || self.objects.contains(&dst) {
                            break;
                        }
                        q = dst;
                        slide += 1;
                    }
                    if slide == 160 {
                        continue;
                    }
                }
                let next = cost
                    + slide * 5
                    + if jump {
                        21
                    } else if b == 2 {
                        grass_cost
                    } else {
                        10
                    };
                if next >= u16::MAX as u32 {
                    return Err("path cost exceeds packed map budget".into());
                }
                let at = index(q);
                if next < cells[at] >> 16 {
                    let edge = if p == start {
                        ((k as u32) << 14) | at as u32
                    } else {
                        record & 65535
                    };
                    cells[at] = (next << 16) | edge;
                    queue.push(Reverse(
                        ((next as u64) << 18) | ((q.0 as u64) << 9) | q.1 as u64,
                    ));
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
#[test]
fn first_edge_honors_ties_jumps_slides_and_blockers() {
    let mut g = Grid {
        w: 6,
        h: 3,
        tiles: vec![(0, 0, 0); 18],
        objects: HashSet::new(),
        surf: false,
    };
    let none = HashSet::new();
    assert_eq!(g.path((0, 0), (0, 0), 'g', &none).unwrap(), None);
    assert_eq!(
        g.path((0, 0), (2, 2), 'g', &none).unwrap(),
        Some(((0, 1), 32))
    );
    assert_eq!(
        g.path((0, 0), (2, 2), 'g', &HashSet::from([((0, 0), 32)]))
            .unwrap(),
        Some(((1, 0), 128))
    );
    g.tiles[1] = (1, 0, 0x38);
    assert_eq!(
        g.path((0, 0), (2, 0), 'g', &none).unwrap(),
        Some(((2, 0), 128))
    );
    g.tiles[1] = (0, 0, 0x54);
    g.tiles[4] = (0, 0, 0x58);
    assert_eq!(
        g.path((0, 0), (5, 0), 'g', &none).unwrap(),
        Some(((4, 0), 128))
    );
    g.objects.insert((3, 0));
    assert_eq!(
        g.path((0, 0), (2, 0), 'g', &none).unwrap(),
        Some(((2, 0), 128))
    );
    assert!(g.path((0, 0), (3, 0), 'g', &none).is_err());
    assert!(g.path((-1, 0), (3, 0), 'g', &none).is_err());
}
// The last Route 3 trainer walks one tile vertically from (40,11).
// Use only visible positions; never read movement intent or a trainer ID.
fn route3_target(pos: Pt, objects: &HashSet<Pt>) -> Result<Pt> {
    if (pos.0 - 40).abs() > 6 || (pos.1 - 11).abs() > 3 {
        return Ok((40, 11));
    }
    let mut near = (10..=12).map(|y| (40, y)).filter(|p| objects.contains(p));
    let npc = near.next().ok_or("missing wandering Route 3 trainer")?;
    if near.next().is_some() {
        return Err("ambiguous Route 3 trainer".into());
    }
    Ok(npc)
}
#[test]
fn follow_route3_only_when_the_whole_lane_is_visible() {
    for y in 10..=12 {
        let objects = HashSet::from([(40, y), (42, 10)]);
        assert_eq!(route3_target((40, 11), &objects).unwrap(), (40, y));
        assert_eq!(route3_target((30, 11), &objects).unwrap(), (40, 11));
    }
    assert!(route3_target((39, 11), &HashSet::new()).is_err());
    assert!(route3_target((39, 11), &HashSet::from([(40, 10), (40, 11)])).is_err());
}
fn celadon_cleared_target(map: u32, target: &str, wins: u8) -> bool {
    map == 10016 && wins == 7 && matches!(target, "t5,4" | "t7,4")
}
#[test]
fn finish_all_seven_before_skipping_a_displaced_trainer() {
    for t in ["t5,4", "t7,4"] {
        for n in 0..7 {
            assert!(!celadon_cleared_target(10016, t, n));
        }
        assert!(celadon_cleared_target(10016, t, 7));
        assert!(!celadon_cleared_target(10016, t, 8));
        assert!(!celadon_cleared_target(7005, t, 7));
    }
    for t in ["t6,4", "v6,18", "t6,8", "g5,4"] {
        assert!(!celadon_cleared_target(10016, t, 7));
    }
}
fn west_basement_trios(map: u32, start: Pt, target: &str) -> bool {
    // Both routes cross the same two level-32 teams before the item or ladder.
    map == 1082 && start == (27, 12) && matches!(target, "v2,3" | "t9,2")
}
#[test]
fn tunnel_west_follows_the_actual_first_waypoint() {
    let (_, west) = include_str!("../../../routes/blind/erika.inputs")
        .split_once("v20,13 map:1.82 ")
        .unwrap();
    let target = west.split_whitespace().next().unwrap();
    assert!(west_basement_trios(1082, (27, 12), target));
    assert!(west_basement_trios(1082, (27, 12), "v2,3"));
    assert!(!west_basement_trios(1082, (38, 28), target));
    assert!(!west_basement_trios(1081, (27, 12), target));
}
// Keep a breadcrumb trail only for the outbound leg on Route 25. The
// geometrically shortest path back can engage a different trainer. Refuse
// grass, obstacles and jumps rather than inventing a safe shortcut.
fn reversible(g: &Grid, trail: &[Pt]) -> bool {
    trail.first() == Some(&(0, 9))
        && trail.iter().all(|&p| {
            let (collision, _, kind) = g.get(p);
            collision == 0
                && !g.objects.contains(&p)
                && !matches!(kind,2 | 0x38..=0x3b | 0x54..=0x58 | 0x60..=0x71)
        })
        && trail
            .windows(2)
            .all(|a| (a[0].0 - a[1].0).abs() + (a[0].1 - a[1].1).abs() == 1)
}
#[test]
fn reverse_only_the_walked_safe_road() {
    let mut g = Grid {
        w: 4,
        h: 10,
        tiles: vec![(0, 3, 0); 40],
        objects: HashSet::new(),
        surf: false,
    };
    let trail = [(0, 9), (1, 9), (1, 8)];
    assert!(reversible(&g, &trail));
    assert!(!reversible(&g, &[(0, 9), (2, 9)]));
    assert!(!reversible(&g, &[(1, 9), (1, 8)]));
    g.objects.insert((1, 9));
    assert!(!reversible(&g, &trail));
    g.objects.clear();
    for kind in [2, 0x3b, 0x56, 0x60] {
        g.tiles[37].2 = kind;
        assert!(!reversible(&g, &trail));
    }
}
impl Play {
    fn bill_recover(&mut self, trail: &[Pt]) -> Result<bool> {
        // Poison on a long outdoor walk can itself knock out the lead.
        // Don't add a long detour under poison, or on any other map.
        if self.map() != 3044 || self.r(0x20242d4, 4) & 0x88 != 0 {
            return Ok(false);
        }
        if crate::coach::active() && self.field_choice("Between Route 25 trainers: retrace the walked path to Cerulean for a free heal or press on to Bill?", &["press","center"])? != "center" {return Ok(false);}
        // Non-coached calls are only from the fixed, disqualified UI fixture.
        let wins = self.blind_mut().wins;
        for &pt in trail.iter().rev().skip(1) {
            let pos = self.pos();
            let (_, _, dir) = DIR
                .iter()
                .find(|&&(x, y, _)| (pos.0 + x, pos.1 + y) == pt)
                .ok_or("bad Route 25 breadcrumb")?;
            if !self.one_step(*dir)? {
                return Err("blocked Route 25 return".into());
            }
            self.settle(false)?;
            if self.map() != 3044 || self.pos() != pt {
                return Err("Route 25 trail changed".into());
            }
        }
        self.fixed("w map:3.43 s map:3.3 v22,19 heal n e map:3.44")?;
        // A trainer can turn into line of sight on the reverse leg. Their
        // real fight and XP stand. Validate the destination, not an assumed
        // invariant that the number of victories never increased (#57093).
        let after = self.blind_mut().wins;
        if self.pos() != (0, 9) || after < wins || self.r(0x20242da, 2) == 0 {
            return Err("unexpected Route 25 recovery path".into());
        }
        if after > wins {
            crate::coach::event(&format!(
                "Checkpoint: {} extra trainer wins on Route 25 recovery; continue from the west entrance.",
                after - wins
            ));
        }
        println!(
            "road-center\t{}\tRoute 25, {after} wins, {} return steps",
            self.inputs.len(),
            trail.len() - 1
        );
        Ok(true)
    }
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
    pub(crate) fn locked(&self) -> bool {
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
            tiles: Vec::with_capacity((w * h) as usize),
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
        // Never route through the purified healing zone of Pokémon Tower.
        if self.map() == 1092 {
            for x in 10..=12 {
                for y in 8..=10 {
                    g.objects.insert((x, y));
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
    pub(crate) fn active_task(&self, f: u32) -> bool {
        (0..16).any(|i| {
            let a = 0x3005090 + i * 40;
            self.r(a + 4, 1) != 0 && self.r(a, 4) == f
        })
    }
    pub fn settle(&mut self, yes: bool) -> Result<()> {
        let mut wild_dialogue = crate::dialogue::Dialogue::default();
        let mut running = false;
        let resumed =
            crate::coach::active() && std::mem::take(&mut self.blind_mut().resume_trapped);
        let mut bind = Bound {
            trapped: resumed,
            denied: resumed,
        };
        for i in 0..6000 {
            if self.straight.is_some()
                && self.r(0x2024029, 1) > 0
                && self.r(0x20242dc, 2) > 0
                && self.r(0x20242da, 2) == 0
            {
                return Err("lead fainted in field or wild encounter".into());
            }
            if self.cb() == 0x8011115 {
                let flags = self.r(0x2022b4c, 4);
                if flags & 8 != 0 || (self.map() == 1093 && flags & 0xa000 == 0xa000) {
                    self.battle(16)?;
                    continue;
                }
                if crate::coach::active() {
                    if let Some(line) = wild_dialogue.line(&self.c)? {
                        let trapped = bind.trapped;
                        bind.observe(line);
                        if line.contains(" USED ")
                            || line.contains("ESCAPE")
                            || line.contains("APPEARED")
                            || line.contains("GOT AWAY")
                            || trapped != bind.trapped
                        {
                            crate::coach::event(line);
                        }
                    }
                    if self.control() != 0x802e44d {
                        running = false
                    } else if !running {
                        if bind.denied {
                            // A permanent trap and a failed speed check have
                            // different UI outcomes. Never keep tapping Run
                            // or assume a missing action is a faint.
                            let balls = self.ball_types();
                            if crate::field::rescue_map(self.map(), self.blind_mut().pivoted)
                                && !self.blind_mut().early_friend
                                && self.blind_mut().route_balls
                                && !balls.is_empty()
                            {
                                bind.denied = false;
                                self.trap_ball()?;
                                continue;
                            }
                            crate::coach::event(&format!(
                                "Checkpoint: trapped after rejected Run. Ball types {balls:?}, bag {:?}, available medicines {:?}.",
                                self.bag_contents(),
                                self.medicine_actions()
                            ));
                            return Err(
                                "confirmed wild escape lock: review remaining legal resources"
                                    .into(),
                            );
                        }
                        if self.coach_wild(&mut wild_dialogue)? {
                            continue;
                        }
                        running = true;
                    }
                }
                if self.control() == 0x802e44d || self.control() == 0x80dd5b9 {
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
                if crate::coach::active() && std::mem::take(&mut self.blind_mut().inspect_pickup) {
                    self.check_pickup()?;
                }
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
        let k = if std::env::var_os("SKIM_RUN").is_some() {
            k | 1
        } else {
            k
        };
        let before = self.pos();
        let map = self.map();
        let at = self.inputs.len();
        let state = if self.straight.is_none() {
            Some(self.c.snapshot()?)
        } else {
            None
        };
        for delay in 0..=if state.is_some() { 3 } else { 0 } {
            if delay > 0 {
                self.c.restore(state.as_ref().unwrap())?;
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
    // Solo Lapras for the strict route; also supports the exploratory branch
    // with a field-only helper. Search timing without changing the encounter.
    pub fn hunt(&mut self, first: usize, attempts: usize) -> Result<()> {
        if self.map() != 1066 || !(1..=2).contains(&self.r(0x2024029, 1)) || self.pos().1 != 27 {
            return Err("start on West grass row 27 with the pre-pivot lead".into());
        }
        let origin = self.c.snapshot()?;
        let base = self.inputs.len();
        let mut best = None;
        let mut total = 0;
        let mut slots = 0;
        for i in first..first + attempts {
            self.c.restore(&origin)?;
            self.inputs.truncate(base);
            self.frames(0, i);
            let mut right = true;
            for _ in 0..50 {
                let (x, y) = self.pos();
                if y != 27 || self.map() != 1066 || self.r(0x2039996, 2) < 5 {
                    break;
                }
                if x >= 24 {
                    right = false
                } else if x <= 18 {
                    right = true
                }
                let before = self.inputs.len();
                for _ in 0..30 {
                    self.frames(if right { 128 } else { 64 }, 1);
                    if self.pos() != (x, y) || self.locked() {
                        break;
                    }
                }
                self.frames(0, 3);
                for j in 0..1100 {
                    if self.control() == 0x80dd5b9
                        || (!self.locked()
                            && self.r(0x203707b, 1) == 0
                            && self.inputs.len() - before > 20)
                    {
                        break;
                    }
                    self.frames(if self.locked() && j % 2 == 0 { 1 } else { 0 }, 1)
                }
                if self.control() != 0x80dd5b9 {
                    continue;
                }
                total += 1;
                let a = 0x2023c3c;
                if self.r(a, 2) == 327 && self.r(a + 42, 1) == 41 && self.r(a + 46, 2) == 0 {
                    slots += 1;
                    let speed = self.r(a + 6, 2);
                    let spa = self.r(a + 8, 2);
                    let ability = self.r(a + 32, 1);
                    let score = speed * 5 + spa * 4 + if ability == 11 { 60 } else { 0 };
                    if best.as_ref().is_none_or(|(s, _, _)| score > *s) {
                        println!(
                            "Crawdaunt delay={i} Speed={speed} SpA={spa} ability={ability} score={score}"
                        );
                        best = Some((score, self.inputs[base..].to_vec(), i))
                    }
                }
                if total <= 3 {
                    println!(
                        "trial {i} species={} level={}",
                        self.r(a, 2),
                        self.r(a + 42, 1)
                    )
                }
                break;
            }
        }
        self.c.restore(&origin)?;
        self.inputs.truncate(base);
        let (_, trail, i) = best.ok_or_else(|| format!("no target among {total} encounters"))?;
        for key in trail {
            self.frames(key, 1)
        }
        if self.control() != 0x80dd5b9 || self.r(0x2023c3c, 2) != 327 {
            return Err("encounter replay mismatch".into());
        }
        println!("{slots}/{total} matching encounters; using delay {i}");
        Ok(())
    }
    pub fn push(&mut self, token: &str) -> Result<()> {
        let coords = token
            .split(',')
            .map(str::parse::<i32>)
            .collect::<std::result::Result<Vec<_>, _>>()?;
        let [x, y, gx, gy] = coords[..] else {
            return Err("push:x,y,gx,gy".into());
        };
        let mut rock = (x, y);
        let goal = (gx, gy);
        let mut banned = HashSet::new();
        for _ in 0..80 {
            if rock == goal {
                return Ok(());
            }
            let mut grid = self.grid(false)?;
            if !grid.objects.remove(&rock) {
                return Err(format!("no active boulder at {rock:?}; move closer").into());
            }
            let mut nodes = std::collections::VecDeque::from([(rock, self.pos(), None)]);
            let mut seen = HashSet::new();
            let mut answer = None;
            while let Some((b, p, first)) = nodes.pop_front() {
                if b == goal {
                    answer = first;
                    break;
                }
                if !seen.insert((b, p)) {
                    continue;
                }
                grid.objects.insert(b);
                for (dx, dy, dir) in DIR {
                    let from = (b.0 - dx, b.1 - dy);
                    let dest = (b.0 + dx, b.1 + dy);
                    if banned.contains(&(b, dir)) || grid.objects.contains(&dest) {
                        continue;
                    }
                    let (blocked, e, behavior) = grid.get(dest);
                    if blocked != 0
                        || e != grid.get(b).1
                        || matches!(behavior, 0x60..=0x71) && dest != goal
                    {
                        continue;
                    }
                    if grid.get(from).0 != 0 || grid.objects.contains(&from) {
                        continue;
                    }
                    if from != p && grid.path(p, from, 'g', &HashSet::new()).is_err() {
                        continue;
                    }
                    nodes.push_back((dest, b, first.or(Some((from, dest, dir)))));
                }
                grid.objects.remove(&b);
            }
            let (from, dest, dir) =
                answer.ok_or_else(|| format!("no push path {rock:?}->{goal:?}"))?;
            if self.pos() != from {
                self.walk(&format!("g{},{}", from.0, from.1))?;
            }
            let step_start = self.inputs.len();
            self.one_step(dir)?;
            self.frames(0, 18);
            self.settle(false)?;
            // Pushing does not require the avatar to change tile. When a
            // battle, dialogue or map animation consumes the input, check
            // the visible tiles again rather than eliminating the sole push.
            if self.is_blind()
                && self.inputs.len() - step_start > 120
                && self.grid(false)?.objects.contains(&rock)
            {
                continue;
            }
            // FireRed pushes the boulder while the player stays on the adjacent tile.
            let live = self.grid(false)?;
            if live.objects.contains(&rock) {
                println!(
                    "push obstruction {rock:?} towards {dest:?}, dir={dir}, elapsed={}",
                    self.inputs.len() - step_start
                );
                banned.insert((rock, dir));
                continue;
            }
            rock = dest;
            if rock != goal && !live.objects.contains(&rock) {
                return Err(format!("lost boulder {rock:?}").into());
            }
        }
        Err("boulder push limit".into())
    }
    pub fn walk(&mut self, t: &str) -> Result<()> {
        let interrupt = crate::coach::active() && self.map() == 3044 && t == "v51,4";
        if crate::coach::active() && west_basement_trios(self.map(), self.pos(), t) {
            self.blind_mut().tunnel_west = true;
            let out = self.walk_segment(t, false);
            self.blind_mut().tunnel_west = false;
            return out;
        }
        self.walk_segment(t, interrupt)
    }
    // This is a walk to Bill, not a dungeon or a gym. Other walks (including
    // every step of the return trip) do not insert any recovery checkpoints.
    pub(crate) fn walk_segment(&mut self, t: &str, bill: bool) -> Result<()> {
        if bill && (!self.is_blind() || self.map() != 3044 || t != "v51,4") {
            return Err("not the outbound Route 25 walk".into());
        }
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
        let mut visits = HashMap::new();
        let mut last_step = None;
        let mut trail = Vec::new();
        let follow = crate::coach::active()
            && entry == 3021
            && t == "t40,11"
            && self.blind_mut().route3_wins == 7;
        let mut wins = if bill { self.blind_mut().wins } else { 0 };
        for _ in 0..if bill { 1200 } else { 400 } {
            self.settle(false)?;
            let curr = self.map();
            // A trainer walking into the aisle can make her starting square
            // impossible to approach. Count actual victories, not talks.
            if crate::coach::active()
                && celadon_cleared_target(curr, t, self.blind_mut().celadon_wins)
            {
                return Ok(());
            }
            if bill && curr == entry {
                let pos = self.pos();
                if trail.last() != Some(&pos) {
                    trail.push(pos);
                }
                let now = self.blind_mut().wins;
                if now > wins {
                    wins = now;
                    let grid = self.grid(false)?;
                    if reversible(&grid, &trail) && self.bill_recover(&trail)? {
                        // Restart from the same west entrance. Trainers remain
                        // defeated; this is real travel, not a state restore.
                        trail.clear();
                        visits.clear();
                        banned.clear();
                        last_step = None;
                        wins = self.blind_mut().wins;
                        continue;
                    }
                }
            }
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
            if final_step.is_some()
                && last_step == Some(goal)
                && pos != goal
                && (entry == 14003 || (1047..=1057).contains(&entry))
            {
                println!("pad {goal:?} -> {pos:?}");
                return Ok(());
            }
            if self.is_blind()
                && matches!(curr, 1081 | 1082)
                && self.blind_mut().tunnel_repels > 0
                && self.blind_mut().tunnel_walked >= 105
            {
                self.tunnel_spray()?;
            }
            let count = visits.entry(pos).or_insert(0);
            *count += 1;
            if *count > 6 {
                return Err(format!("repeated position {pos:?} towards {t}").into());
            }
            let grid = self.grid(false)?;
            if follow {
                if self.blind_mut().route3_wins == 8 {
                    return Ok(());
                }
                goal = route3_target(pos, &grid.objects)?;
            }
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
            if let Some((next, dir)) = path {
                last_step = Some(next);
                if !self.one_step(dir)? {
                    last_step = None;
                    banned.insert((pos, dir));
                } else if self.is_blind()
                    && matches!(entry, 1081 | 1082)
                    && self.map() == entry
                    && self.pos() != pos
                    && self.blind_mut().tunnel_repels > 0
                {
                    // Count actual visible moves, not attempted inputs or
                    // battle frames. Ignore warps, biasing renewal late.
                    self.blind_mut().tunnel_walked =
                        self.blind_mut().tunnel_walked.saturating_add(1);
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
                if follow
                    && (self.locked()
                        || self.pos() != pos
                        || !self.grid(false)?.objects.contains(&goal))
                {
                    // Sight or movement interrupted the turn. Settle the
                    // actual event and update the target from the new view.
                    continue;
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
