//! Model-based search. A node is an abstract resource state, not a save.
//! Search all four actions at each turn, keep non-dominated HP / PP balances,
//! and commit only the first action. Moving HP affects the next Water Spout;
//! scarce PP, contact status, priority, bag thresholds and counters couple turns.
use crate::{
    Result,
    mind::{self, Context, Info},
    rom::{Move, Rom},
    scout::Actor,
};
use std::collections::HashMap;
#[derive(Clone)]
pub struct Match {
    pub trainer: usize,
    pub enemy: Info,
    pub moves: Vec<Move>,
    pub held: usize,
    pub xp: u32,
    pub odds: [f64; 4],
    pub bags: [u16; 4],
    pub me: Actor,
    pub turn: u32,
}
pub struct Resources {
    pub player: Info,
    pub moves: [Move; 4],
    pub left: [u32; 4],
    pub friendship: u32,
    pub weather: u32,
}
#[derive(Clone, Debug)]
pub struct Plan {
    pub hp: u32,
    pub pp: [u32; 4],
    pub risk: i64,
    pub path: Vec<(usize, usize, u32)>,
    pub reached: usize,
    pub heals: [u16; 4],
}
#[derive(Clone)]
struct Node {
    plan: Plan,
    hp: u32,
    held: usize,
}
pub fn legal(m: &Move, ab: u8) -> bool {
    (m.usable() || m.id == 216)
        && !matches!(
            m.id,
            36 | 38 | 66 | 80 | 99 | 206 | 251 | 255 | 265 | 276 | 311 | 344 | 354
        )
        && !(matches!(ab, 37 | 74) && m.kind <= 8)
}
fn heals(item: usize) -> u32 {
    match item {
        13 | 44 => 20,
        19 | 20 => 999,
        21 => 200,
        22 | 26 => 50,
        27 => 60,
        28 => 80,
        29 => 100,
        139 => 10,
        142 => 30,
        _ => 0,
    }
}
fn hit_rate(m: &Move, me: Info, foe: Info, weather: u32) -> u32 {
    if m.accuracy == 0 || m.id == 87 && weather & 7 != 0 {
        return 100;
    }
    let mut hit = if m.id == 87 && weather & 96 != 0 {
        50
    } else {
        m.accuracy as u32
    };
    let stage = (me.stages[6] + 12 - foe.stages[7]).clamp(0, 12);
    hit = if stage >= 6 {
        hit * (3 + stage - 6) / 3
    } else {
        hit * 3 / (9 - stage)
    };
    if me.mon.ability == 14 {
        hit = hit * 13 / 10
    }
    if me.mon.ability == 55 && m.kind <= 8 {
        hit = hit * 4 / 5
    }
    if foe.mon.ability == 8 && weather & 24 != 0 {
        hit = hit * 4 / 5
    }
    hit.clamp(1, 100)
}
fn power(m: &Move, hp: u32, max: u32, friend: u32) -> u8 {
    match m.id {
        216 => (friend * 2 / 5).max(1) as u8,
        284 | 323 => (150 * hp / max.max(1)).clamp(1, 150) as u8,
        24 | 41 | 155 | 3 | 4 | 31 | 42 | 131 | 140 | 154 | 198 | 292 | 331 | 333 | 350 => {
            m.power.saturating_mul(2)
        }
        67 => 50,
        _ => m.power,
    }
}
fn attack(r: &Rom, who: Actor, hp: u32, m: &Move, foe: Actor, foe_hp: u32, friend: u32) -> u32 {
    match m.id {
        69 | 101 => {
            if (m.id == 69 && foe.types.contains(&7)) || (m.id == 101 && foe.types.contains(&0)) {
                0
            } else {
                who.level
            }
        }
        82 => {
            if foe.types.contains(&7) {
                0
            } else {
                40
            }
        }
        49 => {
            if foe.types.contains(&7) {
                0
            } else {
                20
            }
        }
        162 => foe_hp / 2,
        12 | 32 | 90 | 329 => {
            if who.level >= foe.level && foe.ability != 5 {
                foe_hp
            } else {
                0
            }
        }
        _ => {
            let p = power(m, hp, who.stats[0], friend);
            if p <= 1 {
                return 0;
            }
            if p == m.power {
                return who.full_hit(m, &foe, &r.chart);
            }
            let mut adjusted = m.clone();
            adjusted.power = p;
            who.full_hit(&adjusted, &foe, &r.chart)
        }
    }
}
fn penalty(m: &Move, me: Actor) -> u32 {
    let ab = me.ability;
    match m.id {
        47 | 79 | 95 | 142 | 147 | 320 if !matches!(ab, 15 | 72) => 65,
        86 | 137 if ab != 7 => 53,
        92 | 261 if !matches!(ab, 17 | 41) => 41,
        48 | 109 | 186 | 207 | 260 if ab != 20 => 32,
        28 | 81 | 103 | 104 | 108 | 134 | 148 | 184 | 189 | 196 | 230 | 317 | 341 => 17,
        194 | 195 => 65,
        50 | 227 | 259 | 269 | 271 => 22,
        14 | 74 | 97 | 294 | 347 | 349 => 18,
        _ => 0,
    }
}
impl Match {
    pub fn predict(
        &mut self,
        r: &Rom,
        p: Info,
        weather: u32,
        pp: [u32; 4],
        samples: u32,
    ) -> Result<()> {
        let c = Context {
            side: [p, self.enemy],
            moves: &self.moves,
            pp,
            ai: mind::flags(r, self.trainer),
            turn: self.turn,
            weather,
        };
        self.odds = mind::forecast(r, &c, samples)?;
        Ok(())
    }
}
pub fn lineup(r: &Rom, ids: &[usize], me: Actor) -> Result<Vec<Match>> {
    let mut out = vec![];
    for &id in ids {
        let team = mind::squad(r, id)?;
        let count = team.len();
        for (i, (f, e)) in team.into_iter().enumerate() {
            let mut enemy = Info::fresh(e);
            enemy.reserves = (count - i - 1) as u32;
            enemy.hold = u32::from(r.bytes[0x3db098 + 44 * f.item + 18]);
            out.push(Match {
                me,
                trainer: id,
                enemy,
                held: f.item,
                xp: mind::exp(r, &f),
                moves: f.moves,
                odds: [0.; 4],
                bags: mind::bag(r, id),
                turn: i as u32,
            });
        }
    }
    Ok(out)
}
fn can_use(res: &Resources, i: usize, turn: usize) -> bool {
    let m = &res.moves[i];
    let p = res.player;
    legal(m, p.mon.ability)
        && (turn != 0
            || (p.disabled[0] != m.id
                && (p.disabled[1] == 0 || p.disabled[1] == m.id)
                && (p.status[1] & 0x80000000 == 0 || p.last != m.id)))
}
fn bag_use(n: &Node, f: &Match) -> Option<(usize, u32)> {
    let max = f.enemy.mon.stats[0];
    let count = f.bags.iter().filter(|&&x| x != 0).count();
    for (i, &item) in n.plan.heals.iter().enumerate() {
        if i > 0 && f.enemy.reserves as usize + i > count {
            continue;
        }
        let add = heals(item as usize);
        if add != 0 && (n.hp < max / 4 || max - n.hp > add) {
            return Some((i, add));
        }
    }
    None
}
// Compute exposure for every rival response, not only the strongest printed
// move. Successful KOs cancel slower replies; misses and speed ties do not.
fn extend(r: &Rom, s: &Resources, f: &Match, n: &Node, slot: usize, ix: usize) -> Option<Node> {
    let m = &s.moves[slot];
    let me = f.me;
    let e = f.enemy.mon;
    let max = me.stats[0];
    let hp = n.plan.hp;
    if n.plan.pp[slot] == 0 || !can_use(s, slot, n.plan.path.len()) {
        return None;
    }
    let healing = bag_use(n, f);
    let before = if let Some((_, amount)) = healing {
        (n.hp + amount).min(e.stats[0])
    } else {
        n.hp
    };
    let full = attack(r, me, hp, m, e, before, s.friendship);
    if full == 0 {
        return None;
    }
    let d = (full * 85 / 100).max(1);
    let chance = hit_rate(
        m,
        if ix == 0 { s.player } else { Info::fresh(me) },
        f.enemy,
        if ix == 0 { s.weather } else { 0 },
    );
    let kills = (85..=100).filter(|&x| full * x / 100 >= before).count() as f64 / 16.;
    let hit = chance as f64 / 100.;
    let mut lost = 0.;
    let mut risk = 0.;
    let mut death = 0.;
    let mut before_hit = 0.;
    if healing.is_none() {
        for (j, reply) in f.moves.iter().enumerate() {
            let prior = f.odds[j];
            if prior < 0.00001 {
                continue;
            }
            let first = match (reply.priority, e.stats[3]).cmp(&(m.priority, me.stats[3])) {
                std::cmp::Ordering::Greater => 1.,
                std::cmp::Ordering::Less => 0.,
                _ => 0.5,
            };
            let exposed = 1. - (1. - first) * kills * hit;
            let mut damage = attack(r, e, n.hp, reply, me, hp, 70);
            if reply.id == 68 && m.kind <= 8 || reply.id == 243 && m.kind > 8 {
                damage = 2 * d.min(before)
            }
            if reply.id == 279 {
                damage *= 2
            }
            let acc = if matches!(reply.id, 12 | 32 | 90 | 329) {
                (30 + e.level.saturating_sub(me.level)).min(100)
            } else {
                hit_rate(reply, f.enemy, Info::fresh(me), s.weather)
            };
            let q = prior * acc as f64 / 100.;
            let hitp = q * exposed;
            let mean = damage as f64 * 0.925;
            lost += hitp * mean;
            before_hit += q * first * mean;
            let crit = if matches!(me.ability, 4 | 75) {
                0.
            } else {
                0.0625
            };
            let fatal = |power: u32| -> f64 {
                if power < hp {
                    0.
                } else if power * 85 / 100 >= hp {
                    1.
                } else {
                    (101 - (100 * hp).div_ceil(power)) as f64 / 16.
                }
            };
            death += hitp * ((1. - crit) * fatal(damage) + crit * fatal(damage * 2));
            risk += hitp * penalty(reply, me) as f64 * 12.;
            if reply.id == 194 && first > 0. {
                death += q * first * kills * hit;
            }
        }
    }
    let hp_at_use = hp.saturating_sub(before_hit.round() as u32).max(1);
    let hit_now = if matches!(m.id, 284 | 323) {
        (attack(r, me, hp_at_use, m, e, before, s.friendship) * 85 / 100).max(1)
    } else {
        d
    };
    let mut next = n.clone();
    let state = &mut next.plan;
    state.pp[slot] = state.pp[slot].saturating_sub(if e.ability == 46 { 2 } else { 1 });
    if let Some((index, _)) = healing {
        state.heals[index] = 0;
    }
    next.hp = before.saturating_sub(hit_now);
    if next.hp > 0 && next.hp * 2 <= e.stats[0] {
        let add = heals(n.held);
        next.hp = (next.hp + add).min(e.stats[0]);
        if add > 0 {
            next.held = 0
        }
    }
    if m.contact {
        match e.ability {
            24 => lost += (max / 16).max(1) as f64,
            9 | 27 | 38 | 49 | 56 => risk += 190.,
            _ => (),
        }
    }
    if matches!(m.id, 71 | 72 | 141 | 202) {
        let regain = hit_now.min(before).div_euclid(2).max(1) as f64;
        lost += if e.ability == 64 { regain } else { -regain }
    }
    if ix == 0 && s.player.status[0] & 0x98 != 0 {
        lost += (max / 8) as f64
    }
    if f.enemy.status[1] & (1 << 25) != 0 && next.hp == 0 && me.stats[3] >= e.stats[3] {
        death += 1.
    }
    let remaining = (i64::from(hp) - lost.round() as i64).min(i64::from(max));
    state.hp = remaining.max(1) as u32;
    state.risk +=
        ((death * 6000.) + risk + lost * 900. / (hp.max(1) as f64) + 20. + (1. - hit) * 230.)
            as i64
            + if remaining <= 0 { 4000 } else { 0 };
    state.path.push((ix, slot, hit_now));
    if next.hp == 0 {
        state.reached = ix + 1;
    }
    Some(next)
}
fn key(p: &Plan) -> i64 {
    p.risk + 80 * p.path.len() as i64 - 2 * i64::from(p.hp) - i64::from(p.pp.iter().sum::<u32>())
}
fn prune(nodes: Vec<Node>, cap: usize) -> Vec<Node> {
    let mut kept = HashMap::new();
    for n in nodes {
        let p = &n.plan;
        let k = (p.pp, p.heals, n.hp, n.held, p.hp / 8);
        let entry = kept.entry(k).or_insert_with(|| n.clone());
        if key(p) < key(&entry.plan) {
            *entry = n
        }
    }
    let mut v: Vec<_> = kept.into_values().collect();
    v.sort_unstable_by(|a, b| {
        key(&a.plan)
            .cmp(&key(&b.plan))
            .then(a.hp.cmp(&b.hp))
            .then(a.plan.path.cmp(&b.plan.path))
    });
    v.truncate(cap);
    v
}
pub fn solve(r: &Rom, res: &Resources, fights: &[Match], width: usize) -> Option<Plan> {
    let p = Plan {
        hp: res.player.hp,
        pp: res.left,
        risk: 0,
        path: vec![],
        reached: 0,
        heals: [0; 4],
    };
    let mut beam = vec![Node {
        plan: p,
        hp: 0,
        held: 0,
    }];
    for (ix, f) in fights.iter().enumerate() {
        let previous = beam[0].plan.clone();
        let mut done = vec![];
        let mut partial = None;
        for n in &mut beam {
            n.hp = f.enemy.hp;
            n.held = f.held;
            if ix == 0 || f.trainer != fights[ix - 1].trainer {
                n.plan.heals = f.bags
            }
            if ix > 0 {
                n.plan.hp = n
                    .plan
                    .hp
                    .saturating_add(f.me.stats[0].saturating_sub(fights[ix - 1].me.stats[0]))
                    .min(f.me.stats[0]);
            }
        }
        for step in 0..8 {
            let mut todo = vec![];
            for n in &beam {
                for slot in 0..4 {
                    if let Some(child) = extend(r, res, f, n, slot, ix) {
                        if child.hp == 0 {
                            done.push(child)
                        } else {
                            todo.push(child)
                        }
                    }
                }
            }
            if todo.is_empty() {
                break;
            }
            beam = prune(todo, width);
            if step == 0 {
                partial = Some(beam[0].plan.clone());
            }
            if done.len() >= width && step >= 1 {
                break;
            }
        }
        if done.is_empty() {
            return if previous.path.is_empty() {
                partial
            } else {
                Some(previous)
            };
        }
        beam = prune(done, width);
    }
    beam.into_iter().next().map(|n| n.plan)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn threshold() {
        let a = Actor {
            stats: [100; 6],
            ability: 0,
            types: [0; 2],
            level: 20,
        };
        let mut f = Match {
            trainer: 1,
            enemy: Info::fresh(a),
            moves: vec![],
            held: 0,
            xp: 0,
            odds: [0.; 4],
            bags: [19, 0, 0, 0],
            me: a,
            turn: 0,
        };
        let mut n = Node {
            hp: 25,
            held: 0,
            plan: Plan {
                hp: 1,
                pp: [1; 4],
                risk: 0,
                path: vec![],
                reached: 0,
                heals: f.bags,
            },
        };
        assert_eq!(bag_use(&n, &f), None);
        n.hp = 24;
        assert_eq!(bag_use(&n, &f), Some((0, 999)));
        f.bags = [22, 0, 0, 0];
        n.plan.heals = f.bags;
        n.hp = 49;
        assert_eq!(bag_use(&n, &f), Some((0, 50)));
    }
}
