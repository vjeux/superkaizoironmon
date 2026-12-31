//! Belief search. Only public observations and stock mechanics cross this API.
//! The tree is keyed by action/observation history, never by a sampled world.
//! Root sequential halving shares synthetic draws across candidates. Deeper
//! nodes use UCB with a public heuristic prior. No save/load or emulation.
use super::{Name, Notes, View, accuracy, damage, legal, power, scenarios};
use crate::{
    rom::{Chart, Move},
    scout::Actor,
};
use std::collections::HashMap;
const BAG: usize = 4;
const N: usize = 5;
const HORIZON: usize = 9;
#[derive(Clone, Copy, Default, Debug)]
struct Edge {
    sum: i64,
    n: u32,
    won: u32,
    dead: u32,
}
impl Edge {
    fn add(&mut self, v: i32) {
        self.sum += i64::from(v);
        self.n += 1;
        self.won += u32::from(v >= 10000);
        self.dead += u32::from(v < 0)
    }
    fn mean(self) -> i32 {
        (self.sum / i64::from(self.n.max(1))) as i32
    }
}
#[derive(Clone, Copy, Default)]
struct Node {
    edges: [Edge; N],
    visits: u32,
}
#[derive(Clone, Copy, Debug, Default)]
pub struct Context {
    pub heal: u32,
    pub asleep: bool,
    pub reflect: bool,
    pub roots: bool,
    pub recharge: bool,
    pub evasion: i8,
    pub speed_stage: i8,
    pub poisoned: bool,
    pub first_turn: bool,
    pub mask: u8,
    pub burn: bool,
    pub paralyzed: bool,
    pub foe_paralyzed: bool,
    pub seen_faster: Option<bool>,
}
#[derive(Debug)]
pub struct Search {
    pub first: usize,
    pub second: Option<usize>,
    pub nodes: usize,
    pub transitions: usize,
    pub report: String,
}
#[derive(Clone, Copy, Default)]
struct Position {
    hp: u32,
    enemy: u32,
    pp: [u8; 4],
    used: bool,
    asleep: bool,
    paralyzed: bool,
    weak: u8,
    drop: [u8; 2],
    def_drop: [u8; 2],
    poison: bool,
    confused: bool,
    charged: u8,
    recover: bool,
    guard: u8,
    screen: u8,
    elapsed: u8,
}
#[derive(Clone, Copy)]
struct World {
    foe: Actor,
    hit: u32,
    physical: bool,
    faster: bool,
    reply_acc: u32,
}
#[derive(Clone, Copy)]
struct Draw(u64);
impl Draw {
    fn at(self, t: usize, lane: u64) -> u32 {
        let mut z = (self.0 + 1).wrapping_mul(0x9e3779b97f4a7c15)
            ^ ((t as u64 + 1) * 0x23a7d133)
            ^ (lane * 0xa33589d5);
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58476d1ce4e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d049bb133111eb);
        ((z ^ (z >> 31)) >> 32) as u32
    }
}
fn sleep(id: usize) -> bool {
    matches!(id, 47 | 79 | 95 | 142 | 320)
}
fn charge(id: usize) -> bool {
    matches!(id, 13 | 76 | 91 | 130 | 143 | 340)
}
fn effective(m: &Move) -> bool {
    m.power > 0 || matches!(m.id, 49 | 69 | 82 | 101 | 162 | 283)
}
fn supported(m: &Move) -> bool {
    (effective(m) && !matches!(m.id, 117 | 173 | 264 | 283 | 329 | 12 | 32 | 90 | 206 | 353))
        || sleep(m.id)
        || matches!(
            m.id,
            39 | 43
                | 45
                | 48
                | 77
                | 78
                | 86
                | 92
                | 103
                | 109
                | 113
                | 115
                | 137
                | 204
                | 261
                | 313
                | 319
                | 321
        )
}
fn aim(m: &Move, ability: u8, evasion: i8) -> u32 {
    if evasion == 0
        || m.accuracy == 0
        || matches!(m.id, 113 | 115 | 233 | 332 | 185 | 129 | 325 | 351)
    {
        return accuracy(m, ability);
    }
    let base = u32::from(m.accuracy);
    let n = u32::from(evasion.unsigned_abs());
    let scaled = if evasion > 0 {
        base * 3 / (3 + n)
    } else {
        base * (3 + n) / 3
    };
    match ability {
        14 => (scaled * 13 / 10).min(100),
        55 if m.kind <= 8 => (scaled * 4 / 5).min(100),
        _ => scaled.min(100),
    }
}
#[test]
fn minimize_changes_accuracy() {
    let m = Move {
        id: 152,
        accuracy: 85,
        ..Default::default()
    };
    assert_eq!(aim(&m, 0, 1), 63);
    assert_eq!(aim(&m, 14, 1), 81);
    assert_eq!(aim(&m, 0, 0), 85);
}
fn roots(hp: u32, max: u32) -> u32 {
    if hp == 0 {
        0
    } else {
        (hp + (max / 16).max(1)).min(max)
    }
}
#[test]
fn ingrain_heals_only_survivors() {
    assert_eq!(roots(0, 33), 0);
    assert_eq!(roots(32, 33), 33);
    assert_eq!(roots(20, 33), 22);
    assert_eq!(roots(1, 12), 2);
}
fn stage(n: u32, delta: u8) -> u32 {
    (n * 2 / (2 + u32::from(delta))).max(1)
}
fn bar(p: Position, w: World) -> u32 {
    if p.enemy == 0 {
        0
    } else {
        (48 * p.enemy / w.foe.stats[0].max(1)).clamp(1, 48)
    }
}
fn observation(p: Position, w: World, max: u32) -> u64 {
    // Coarse bins pool experience from different plausible spreads. No internal
    // enemy HP, private timers, sampled moves or future rolls in this key.
    let own = (p.hp * 10 / max.max(1)).min(10);
    let enemy = bar(p, w).div_ceil(6);
    let mut key = u64::from(own * 10 + enemy);
    for x in [
        p.asleep,
        p.paralyzed,
        p.confused,
        p.poison,
        p.used,
        p.recover,
    ] {
        key = key * 2 + u64::from(x)
    }
    for x in [
        p.weak,
        p.drop[0],
        p.drop[1],
        p.def_drop[0],
        p.def_drop[1],
        p.charged,
        p.guard,
        p.screen,
    ] {
        key = key * 8 + u64::from(x)
    }
    key
}
struct Tree<'a> {
    v: &'a View,
    notes: &'a Notes,
    chart: &'a Chart,
    ctx: Context,
    worlds: Vec<World>,
    prior: [i32; N],
    nodes: Vec<Node>,
    links: HashMap<(u32, u8, u64), u32>,
    steps: usize,
}
impl Tree<'_> {
    fn options(&self, p: Position) -> u8 {
        if p.recover {
            return 1;
        }
        if p.charged > 0 {
            return 1 << (p.charged - 1);
        }
        let mut mask = self.ctx.mask;
        if p.used || p.hp == self.v.mine.stats[0] || self.ctx.heal == 0 {
            mask &= !(1 << BAG)
        }
        for (i, m) in self.v.moves.iter().enumerate() {
            if p.pp[i] == 0
                || (m.id == 252 && (p.elapsed != 0 || !self.ctx.first_turn))
                || (m.id == 138 && !p.asleep)
                || (sleep(m.id) && (p.asleep || p.paralyzed || p.poison))
                || (matches!(m.id, 78 | 86 | 137 | 77 | 92 | 261)
                    && (p.asleep || p.paralyzed || p.poison))
                || (matches!(m.id, 48 | 109) && p.confused)
                || (matches!(m.id, 113 | 115) && p.screen != 0)
                || (p.elapsed > 0 && !effective(m) && p.elapsed > 4)
            {
                mask &= !(1 << i)
            }
        }
        mask
    }
    fn hint(&self, p: Position, i: usize, b: u32) -> i32 {
        let max = self.v.mine.stats[0];
        if i == BAG {
            return if p.hp * 3 <= max && self.ctx.heal >= max / 3 {
                3700
            } else {
                -3000
            };
        }
        let m = &self.v.moves[i];
        let mut val = self.prior[i];
        if m.id == 138 && p.asleep {
            val += 4000
        }
        if sleep(m.id) {
            val = if b > 24 && p.elapsed < 2 { 2000 } else { -1900 }
        }
        if effective(m) && b <= 12 {
            val +=
                accuracy(m, self.v.mine.ability) as i32 * 25 + if m.priority > 0 { 2500 } else { 0 }
        }
        if m.id == 252 {
            val += 3500
        }
        if p.drop[usize::from(m.kind > 8)] > 0 {
            val /= 2
        }
        val
    }
    fn select(&mut self, node: u32, p: Position, b: u32, mask: u8) -> usize {
        let parent = &self.nodes[node as usize];
        let mut best = i32::MIN;
        let mut pick = 0;
        for i in 0..N {
            if mask & (1 << i) == 0 {
                continue;
            }
            let e = parent.edges[i];
            let bonus =
                (5400. * (((parent.visits + 2) as f32).ln() / (e.n + 1) as f32).sqrt()) as i32;
            let val = (e.sum / (i64::from(e.n) + 2)) as i32
                + bonus
                + self.hint(p, i, b) * 3 / (e.n as i32 + 3);
            if val > best {
                pick = i;
                best = val
            }
        }
        pick
    }
    fn reply(&self, p: &mut Position, w: World, r: Draw, t: usize) {
        if t == 0 && self.ctx.recharge {
            return;
        }
        if p.asleep {
            if r.at(t, 2) % 100 < 68 {
                return;
            }
            p.asleep = false;
        }
        if p.confused {
            if r.at(t, 3) % 100 < 28 {
                p.confused = false
            } else if r.at(t, 4).is_multiple_of(2) {
                p.enemy = p.enemy.saturating_sub((w.foe.stats[0] / 9).max(1));
                return;
            }
        }
        if (p.paralyzed && r.at(t, 5).is_multiple_of(4)) || r.at(t, 6) % 100 >= w.reply_acc {
            return;
        }
        let crit = !matches!(self.v.mine.ability, 4 | 75) && r.at(t, 7).is_multiple_of(16);
        let mut hit = w.hit * (85 + r.at(t, 8) % 16) / 100;
        if crit {
            hit *= 2
        } else {
            if w.physical {
                hit = stage(hit, p.weak)
            }
            if p.screen > 0 && (w.physical && p.guard == 1 || !w.physical && p.guard == 2) {
                hit /= 2
            }
        }
        p.hp = p.hp.saturating_sub(hit.max(1));
    }
    fn apply(&self, p: &mut Position, w: World, r: Draw, t: usize, a: usize) {
        p.elapsed += 1;
        let mut avoid = false;
        if p.recover {
            p.recover = false;
            self.reply(p, w, r, t)
        } else if a == BAG {
            p.used = true;
            p.hp = (p.hp + self.ctx.heal).min(self.v.mine.stats[0]);
            self.reply(p, w, r, t)
        } else {
            let m = &self.v.moves[a];
            let first = m.priority > 0 || m.priority == 0 && (w.faster || p.paralyzed);
            let release = p.charged > 0;
            let hiding = matches!(m.id, 91 | 340);
            if !(first || release && hiding) {
                self.reply(p, w, r, t)
            }
            if p.hp == 0 || p.enemy == 0 {
                return;
            }
            if !release {
                p.pp[a] = p.pp[a].saturating_sub(1)
            }
            p.charged = 0;
            if self.ctx.paralyzed && r.at(t, 10).is_multiple_of(4) { /* lost turn */
            } else if charge(m.id) && !release && !(m.id == 76 && self.v.mine.ability == 70) {
                p.charged = a as u8 + 1;
                avoid = hiding;
            } else if r.at(t, 11) % 100 < aim(m, self.v.mine.ability, self.ctx.evasion) {
                match m.id {
                    x if sleep(x) => {
                        if !matches!(self.notes.immunity, 15 | 72) {
                            p.asleep = true;
                            avoid = true;
                        }
                    }
                    48 | 109 => p.confused = true,
                    78 | 86 | 137 => {
                        if m.id != 86 || !w.foe.types.contains(&4) {
                            p.paralyzed = true
                        }
                    }
                    77 | 92 => {
                        if !w.foe.types.iter().any(|x| matches!(x, 3 | 8)) {
                            p.poison = true
                        }
                    }
                    261 => {
                        if !w.foe.types.contains(&10) {
                            p.poison = true;
                            p.weak = 2
                        }
                    }
                    39 | 43 | 103 | 321 => {
                        p.def_drop[0] = (p.def_drop[0] + if m.id == 103 { 2 } else { 1 }).min(6);
                        if m.id == 321 {
                            p.weak = (p.weak + 1).min(6)
                        }
                    }
                    45 | 204 => p.weak = (p.weak + if m.id == 204 { 2 } else { 1 }).min(6),
                    313 | 319 => p.def_drop[1] = (p.def_drop[1] + 2).min(6),
                    113 | 115 => {
                        p.guard = if m.id == 115 { 1 } else { 2 };
                        p.screen = 5
                    }
                    _ => {
                        let guessed;
                        let m = if m.id == 237 {
                            let mut x = m.clone();
                            x.kind = 1 + (r.at(0, 18) % 16) as u8;
                            if x.kind >= 9 {
                                x.kind += 1
                            }
                            x.power = 30 + (r.at(0, 19) % 41) as u8;
                            guessed = x;
                            &guessed
                        } else {
                            m
                        };
                        let side = usize::from(m.kind > 8);
                        let mut target = w.foe;
                        let mut me = self.v.mine;
                        let (atk, def) = if side == 0 { (1, 2) } else { (4, 5) };
                        me.stats[atk] = stage(me.stats[atk], p.drop[side]);
                        target.stats[def] = stage(target.stats[def], p.def_drop[side]);
                        let mut pow = power(m, p.hp, me.stats[0], self.v.lab);
                        if m.id == 263 && (self.ctx.poisoned || self.ctx.burn || self.ctx.paralyzed)
                        {
                            pow = pow.saturating_mul(2)
                        }
                        if m.id == 138 && !p.asleep {
                            pow = 0;
                        }
                        let mut d = if pow == 0 {
                            0
                        } else {
                            damage(m, pow, me, target, self.chart)
                        };
                        if self.notes.damage[a] > 0
                            && d > 0
                            && !matches!(m.id, 284 | 323 | 315 | 354 | 276)
                            && !(self.ctx.roots || self.ctx.reflect && side == 0)
                            && p.drop[side] == 0
                            && p.def_drop[side] == 0
                        {
                            d = (u32::from(self.notes.damage[a]) * w.foe.stats[0] / 48).max(1)
                        }
                        if self.notes.no_progress[m.kind as usize] >= 2 && self.notes.damage[a] == 0
                        {
                            d = 0
                        }
                        if m.id == 162 {
                            d = (p.enemy / 2).max(1)
                        }
                        if m.id == 283 {
                            d = p.enemy.saturating_sub(p.hp)
                        }
                        if !matches!(m.id, 49 | 69 | 82 | 101 | 162 | 283) {
                            d = d * (85 + r.at(t, 12) % 16) / 85;
                            if r.at(t, 13).is_multiple_of(16) {
                                d *= 2
                            } else if self.ctx.reflect && side == 0 && t < 3 {
                                d = d.div_ceil(2)
                            }
                        }
                        if m.id == 206 {
                            d = d.min(p.enemy.saturating_sub(1))
                        }
                        let dealt = d.min(p.enemy);
                        p.enemy -= dealt;
                        if dealt > 0 {
                            if matches!(m.id, 71 | 72 | 141 | 202 | 138) {
                                if self.notes.immunity == 64 {
                                    p.hp = p.hp.saturating_sub(dealt / 2)
                                } else {
                                    p.hp = (p.hp + dealt / 2).min(me.stats[0])
                                }
                            }
                            if matches!(m.id, 36 | 38 | 66 | 344) {
                                p.hp = p.hp.saturating_sub(dealt / 3)
                            }
                            if self.notes.immunity == 24 && m.contact {
                                p.hp = p.hp.saturating_sub((me.stats[0] / 16).max(1))
                            }
                            if matches!(m.id, 315 | 354 | 276) {
                                p.drop[side] =
                                    (p.drop[side] + if m.id == 276 { 1 } else { 2 }).min(6)
                            }
                            if matches!(m.id, 63 | 307 | 308) {
                                p.recover = true
                            }
                            if first
                                && (m.id == 252
                                    || matches!(m.id, 44 | 157 | 252 | 302 | 310)
                                        && r.at(t, 15) % 10 < 3)
                            {
                                avoid = true;
                            }
                            if first && t == 0 && self.notes.destiny && p.enemy == 0 {
                                p.hp = 0
                            }
                            if p.enemy > 0
                                && (side == 0 && self.notes.counter
                                    || side == 1 && self.notes.mirror)
                                && r.at(t, 16).is_multiple_of(2)
                            {
                                p.hp = p.hp.saturating_sub(2 * dealt)
                            }
                        }
                    }
                }
            }
            if p.hp > 0 && p.enemy > 0 && first && !avoid {
                self.reply(p, w, r, t)
            }
        }
        p.screen = p.screen.saturating_sub(1);
        if self.ctx.roots {
            p.enemy = roots(p.enemy, w.foe.stats[0]);
        }
        if p.enemy > 0 && p.poison {
            p.enemy = p.enemy.saturating_sub((w.foe.stats[0] / 8).max(1))
        }
        if p.enemy > 0 && (self.ctx.poisoned || self.ctx.burn) {
            p.hp = p.hp.saturating_sub((self.v.mine.stats[0] / 8).max(1))
        }
    }
    fn value(&self, p: Position, w: World) -> i32 {
        if p.hp == 0 {
            return -1000;
        }
        let reserve = if self.v.lab {
            0
        } else {
            let pressure = if self.v.long_window { 2 } else { 1 };
            let hp = 2400 * p.hp / self.v.mine.stats[0].max(1);
            let pp =
                p.pp.iter()
                    .enumerate()
                    .map(|(i, &n)| {
                        if effective(&self.v.moves[i]) {
                            u32::from(n).min(6)
                        } else {
                            0
                        }
                    })
                    .sum::<u32>();
            let taxes = if p.recover { 900 } else { 0 }
                + if p.used { 380 } else { 0 }
                + 250 * i32::from(p.drop[0] + p.drop[1]);
            hp as i32 + pressure * (pp as i32 * 28 - taxes)
        };
        if p.enemy == 0 {
            return 12500 + reserve - 50 * i32::from(p.elapsed);
        }
        ((48 - bar(p, w)) as i32 * 115 + reserve / 3 + if p.asleep { 450 } else { 0 }).max(0)
    }
    fn sample(&mut self, idx: usize, root: usize) -> i32 {
        let r = Draw(idx as u64);
        let w = self.worlds[idx % self.worlds.len()];
        let v = self.v;
        let mut p = Position {
            hp: v.hp,
            enemy: (w.foe.stats[0] * v.pixels).div_ceil(48).max(1),
            pp: v.pp.map(|x| x as u8),
            asleep: self.ctx.asleep,
            poison: self.notes.poison,
            paralyzed: self.ctx.foe_paralyzed,
            ..Position::default()
        };
        let mut path = [(0u32, 0u8); HORIZON];
        let mut len = 0;
        let mut node = 0;
        for t in 0..HORIZON {
            let mask = self.options(p);
            if mask == 0 {
                break;
            }
            let a = if t == 0 {
                root
            } else {
                self.select(node, p, bar(p, w), mask)
            };
            path[len] = (node, a as u8);
            len += 1;
            self.apply(&mut p, w, r, t, a);
            self.steps += 1;
            if p.hp == 0 || p.enemy == 0 || t == HORIZON - 1 {
                break;
            }
            let key = (node, a as u8, observation(p, w, v.mine.stats[0]));
            node = *self.links.entry(key).or_insert_with(|| {
                let index = self.nodes.len() as u32;
                self.nodes.push(Node::default());
                index
            });
        }
        let val = self.value(p, w);
        for &(node, a) in &path[..len] {
            let n = &mut self.nodes[node as usize];
            n.visits += 1;
            n.edges[a as usize].add(val)
        }
        val
    }
}
/// Rebuild at every real prompt. Discard all simulated state before input.
pub fn search(
    v: &View,
    notes: &Notes,
    chart: &Chart,
    mut ctx: Context,
    budget: usize,
) -> Option<Search> {
    if notes.blocked || budget == 0 {
        return None;
    }
    for (i, m) in v.moves.iter().enumerate() {
        let key = Name::from_display(&m.name);
        if !legal(m, v.mine.ability, v.lab)
            || !supported(m)
            || v.pp[i] == 0
            || m.id == v.disabled
            || m.id == v.last_forbidden
            || key.is_some_and(|k| notes.sealed.contains(&k))
            || notes.choice_band.is_some() && notes.choice_band != key
        {
            ctx.mask &= !(1 << i)
        }
    }
    let mut prior = [0i32; N];
    let mut worlds = Vec::with_capacity(48);
    for (k, mut foe) in scenarios(v).enumerate() {
        let r = Draw(k as u64 + 100000);
        foe.ability = notes.immunity;
        if let Some(t) = notes.transformed_type {
            foe.types = [t, t]
        }
        for (i, &d) in notes.enemy_def.iter().enumerate() {
            let j = [2, 5][i];
            foe.stats[j] = if d > 0 {
                foe.stats[j] * (2 + d as u32) / 2
            } else {
                stage(foe.stats[j], d.unsigned_abs())
            };
        }
        for (i, m) in v.moves.iter().enumerate() {
            if ctx.mask & (1 << i) != 0 && effective(m) {
                let x = damage(
                    m,
                    power(m, v.hp, v.mine.stats[0], v.lab),
                    v.mine,
                    foe,
                    chart,
                );
                prior[i] +=
                    (x.min(foe.stats[0]) * accuracy(m, v.mine.ability) / foe.stats[0]) as i32;
            }
        }
        let physical = r.at(0, 1).is_multiple_of(2);
        let (a, d) = if physical { (1, 2) } else { (4, 5) };
        let power = [45, 60, 70, 80, 90, 100, 120, 135][(r.at(0, 2) % 8) as usize];
        let raw = (v.level * 2 / 5 + 2) * power * foe.stats[a] / v.mine.stats[d].max(1) / 50 + 2;
        let hit = if notes.incoming > 0 && k % 4 != 0 {
            notes.incoming * 100 / 92
        } else {
            raw * [75, 100, 100, 100, 125, 150, 200, 100][k % 8] / 100
        };
        let s = ctx.speed_stage;
        foe.stats[3] = if s < 0 {
            stage(foe.stats[3], s.unsigned_abs())
        } else {
            foe.stats[3] * (2 + s as u32) / 2
        };
        let fast = ctx.seen_faster.unwrap_or(
            v.mine.stats[3] > foe.stats[3] || v.mine.stats[3] == foe.stats[3] && k % 2 == 0,
        );
        worlds.push(World {
            foe,
            hit: hit.max(1),
            physical,
            faster: fast,
            reply_acc: if notes.explosive {
                95
            } else {
                72 + (r.at(0, 3) % 20)
            },
        });
    }
    let mut tree = Tree {
        v,
        notes,
        chart,
        ctx,
        worlds,
        prior,
        nodes: vec![Node::default()],
        links: HashMap::new(),
        steps: 0,
    };
    let initial = Position {
        hp: v.hp,
        pp: v.pp.map(|x| x as u8),
        asleep: ctx.asleep,
        poison: notes.poison,
        paralyzed: ctx.foe_paralyzed,
        ..Position::default()
    };
    let mask = tree.options(initial);
    let mut candidates: Vec<usize> = (0..N).filter(|i| mask & (1 << i) != 0).collect();
    if candidates.is_empty() {
        return None;
    }
    let mut cursor = 0;
    let rounds = (candidates.len().next_power_of_two().ilog2() as usize).max(1);
    for round in 0..rounds {
        let draws = (budget / rounds / candidates.len()).max(48).div_ceil(48) * 48;
        for x in cursor..cursor + draws {
            for &i in &candidates {
                tree.sample(x, i);
            }
        }
        cursor += draws;
        candidates.sort_by_key(|&i| {
            std::cmp::Reverse((
                tree.nodes[0].edges[i].mean(),
                tree.prior[i],
                std::cmp::Reverse(i),
            ))
        });
        if round + 1 < rounds {
            candidates.truncate(candidates.len().div_ceil(2));
        }
    }
    let report = tree.nodes[0]
        .edges
        .iter()
        .enumerate()
        .filter(|(_, e)| e.n > 0)
        .map(|(i, e)| {
            format!(
                "{}:n={},value={},clear={},ko={}",
                i + 1,
                e.n,
                e.mean(),
                e.won,
                e.dead
            )
        })
        .collect::<Vec<_>>()
        .join(" ");
    Some(Search {
        first: candidates[0],
        second: candidates.get(1).copied(),
        nodes: tree.nodes.len(),
        transitions: tree.steps,
        report,
    })
}
