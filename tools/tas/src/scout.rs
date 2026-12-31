//! Rank routes, not species. These scores are heuristics; the emulator decides a fight.
use crate::{
    Result,
    rom::{Chart, Foe, GYMS, LAB, LEAGUE, Move, Rom, Species},
};
use std::collections::{BTreeMap, BTreeSet};

fn stat(s: &Species, i: usize, l: u32, iv: u32) -> u32 {
    if i == 0 && s.id == 303 {
        return 1;
    }
    (2 * u32::from(s.base[i]) + iv) * l / 100 + if i == 0 { l + 10 } else { 5 }
}
#[derive(Clone, Copy)]
pub struct Actor {
    pub stats: [u32; 6],
    pub types: [u8; 2],
    pub ability: u8,
    pub level: u32,
}
impl Actor {
    pub fn new(s: &Species, l: u32, iv: u32, ability: u8) -> Self {
        Self {
            stats: std::array::from_fn(|i| stat(s, i, l, iv)),
            types: s.types,
            ability,
            level: l,
        }
    }
    /// Rough full-HP estimate, neutral natures, without badge boosts/EVs/stages or berries.
    pub fn hit(&self, m: &Move, target: &Self, chart: &Chart, crit: bool) -> u32 {
        self.scaled(m, m.power, target, chart, crit, if crit { 100 } else { 85 })
    }
    pub fn hit_at(&self, m: &Move, power: u8, target: &Self, chart: &Chart) -> u32 {
        self.scaled(m, power, target, chart, false, 85)
    }
    pub fn full_hit(&self, m: &Move, target: &Self, chart: &Chart) -> u32 {
        self.scaled(m, m.power, target, chart, false, 100)
    }
    fn scaled(
        &self,
        m: &Move,
        power: u8,
        target: &Self,
        chart: &Chart,
        crit: bool,
        scale: u32,
    ) -> u32 {
        let t = m.kind;
        let a = target.ability;
        if matches!((a, t), (10, 13) | (11, 11) | (18, 10) | (26, 4))
            || a == 43 && matches!(m.id, 173 | 253 | 304)
        {
            return 0;
        }
        let mult = |i: usize| u32::from(chart[t as usize][target.types[i] as usize]);
        let eff = mult(0)
            * if target.types[0] == target.types[1] {
                10
            } else {
                mult(1)
            };
        if eff == 0 || a == 25 && eff <= 100 {
            return 0;
        }
        let (atk, def) = if t <= 8 { (1, 2) } else { (4, 5) };
        let mut attack = self.stats[atk];
        if t <= 8 {
            match self.ability {
                37 | 74 => attack *= 2,
                55 => attack = attack * 3 / 2,
                _ => (),
            }
        }
        if a == 47 && matches!(t, 10 | 15) {
            attack /= 2
        }
        let mut d =
            (2 * self.level / 5 + 2) * u32::from(power) * attack / target.stats[def].max(1) / 50
                + 2;
        if crit && !matches!(a, 4 | 75) {
            d *= 2
        }
        if ![self.ability, a].iter().any(|&x| x == 13 || x == 77) {
            let weather = if matches!(a, 2 | 70) { a } else { self.ability };
            match (weather, t) {
                (70, 10) | (2, 11) => d = d * 3 / 2,
                (70, 11) | (2, 10) => d /= 2,
                _ => (),
            }
        }
        if self.types.contains(&t) {
            d = d * 3 / 2
        }
        (d * eff / 100 * scale / 100).max(1)
    }
}
#[derive(Debug, Clone, Copy, Default)]
struct Cost {
    pp: u8,
    risk: u32,
    turns: u32,
}
fn matchup(me: Actor, m: &Move, f: &Foe, chart: &Chart) -> Option<Cost> {
    let enemy = Actor::new(&f.species, f.level, f.iv, f.species.abilities[0]);
    let normal = me.hit(m, &enemy, chart, false);
    if normal == 0 {
        return None;
    }
    let crit = me.hit(m, &enemy, chart, true);
    let hp = enemy.stats[0];
    let turns = hp.div_ceil(crit);
    if turns > 10 {
        return None;
    }
    let fast = m.priority > 0 || m.priority == 0 && me.stats[3] > enemy.stats[3];
    let exposed = turns - u32::from(fast);
    let mut danger = 100;
    let mut max = 0;
    for reply in &f.moves {
        if reply.usable() {
            max = max.max(enemy.hit(reply, &me, chart, true))
        }
        if matches!(reply.id, 194)
            || (reply.id == 195 && me.ability != 43)
            || ((reply.id == 68 && m.kind <= 8 || reply.id == 243 && m.kind > 8) && turns > 1)
        {
            danger += 250
        }
    }
    let miss = if m.accuracy == 0 {
        0
    } else {
        100 - u32::from(m.accuracy)
    };
    let risk = exposed * (danger + max * 100 / me.stats[0].max(1))
        + hp.div_ceil(normal) * 10
        + miss / 3
        + if m.contact && matches!(enemy.ability, 9 | 24 | 27 | 38 | 49 | 56) {
            12
        } else {
            0
        };
    Some(Cost {
        turns,
        risk,
        pp: turns as u8 * if enemy.ability == 46 { 2 } else { 1 },
    })
}
#[derive(Debug, Clone)]
struct Plan {
    risk: u32,
    turns: u32,
    choice: Vec<usize>,
    left: [u8; 4],
    set: Vec<usize>,
}
fn sets(n: usize) -> Vec<Vec<usize>> {
    fn add(start: usize, n: usize, buf: &mut Vec<usize>, out: &mut Vec<Vec<usize>>) {
        if buf.len() == n.min(4) {
            out.push(buf.clone());
            return;
        }
        for i in start..n {
            buf.push(i);
            add(i + 1, n, buf, out);
            buf.pop();
        }
    }
    let mut out = vec![];
    add(0, n, &mut vec![], &mut out);
    out
}
fn solve(moves: &[Move], rows: &[Vec<Option<Cost>>]) -> Option<Plan> {
    // Bound each loadout by the best action per enemy before accounting for PP.
    let mut candidates: Vec<_> = sets(moves.len())
        .into_iter()
        .filter_map(|s| {
            let lb = rows
                .iter()
                .map(|r| s.iter().filter_map(|&m| r[m].map(|c| c.risk)).min())
                .sum::<Option<u32>>()?;
            Some((lb, s))
        })
        .collect();
    candidates.sort();
    let mut best: Option<Plan> = None;
    for (lb, set) in candidates.into_iter().take(16) {
        if best.as_ref().is_some_and(|p| p.risk <= lb) {
            break;
        }
        let mut pp = [0; 4];
        for (i, &k) in set.iter().enumerate() {
            pp[i] = moves[k].pp
        }
        if pp.iter().map(|&x| x as usize).sum::<usize>() < rows.len() {
            continue;
        }
        let mut states = BTreeMap::from([(pp, (0u32, 0u32, 0u64))]);
        for r in rows {
            let mut next = BTreeMap::new();
            for (left, (risk, turns, code)) in states {
                for (j, &idx) in set.iter().enumerate() {
                    let Some(c) = r[idx] else { continue };
                    if c.pp > left[j] {
                        continue;
                    }
                    let mut l = left;
                    l[j] -= c.pp;
                    let candidate = (risk + c.risk, turns + c.turns, (code << 2) | j as u64);
                    let e = next.entry(l).or_insert(candidate);
                    *e = (*e).min(candidate);
                }
            }
            states = next;
            if states.is_empty() {
                break;
            }
            if states.len() > 400 {
                let mut v: Vec<_> = states.into_iter().collect();
                v.sort_unstable_by_key(|(pp, c)| (*c, *pp));
                states = v.into_iter().take(400).collect()
            }
        }
        if let Some((left, (risk, turns, code))) = states.into_iter().min_by_key(|(_, c)| *c)
            && best.as_ref().is_none_or(|p| risk < p.risk)
        {
            let choice = (0..rows.len())
                .rev()
                .map(|i| set[((code >> (2 * i)) & 3) as usize])
                .collect();
            best = Some(Plan {
                risk,
                turns,
                choice,
                left,
                set,
            });
        }
    }
    best
}
fn evaluate(me: Actor, moves: &[Move], opponents: &[Foe], chart: &Chart) -> Option<Plan> {
    let rows: Vec<Vec<_>> = opponents
        .iter()
        .map(|f| moves.iter().map(|m| matchup(me, m, f, chart)).collect())
        .collect();
    solve(moves, &rows)
}
fn names(moves: &[Move], idx: &[usize]) -> String {
    idx.iter()
        .map(|&k| {
            let m = &moves[k];
            if let Some(tm) = m.tm {
                format!("{}[TM{tm}]", m.name)
            } else {
                m.name.clone()
            }
        })
        .collect::<Vec<_>>()
        .join("/")
}
pub fn scout(path: &str, lead: u32, goal: u32, verbose: bool) -> Result<()> {
    if !(1..=100).contains(&lead) || !(1..=100).contains(&goal) {
        return Err("invalid level".into());
    }
    let b = std::fs::read(path)?;
    let r = Rom::open(&b)?;
    let start = r.middle()?;
    println!(
        "{path} middle {} {:?} {:?}",
        start.name, start.base, start.abilities
    );
    if !start.eligible() || start.choices().is_empty() || start.evolves {
        return Err("ineligible or evolving starter".into());
    }
    let gifts = GYMS
        .iter()
        .map(|&i| r.team(i))
        .collect::<Result<Vec<_>>>()?;
    let mut early = vec![];
    for (i, l) in [5, 17, 27, 35, 43].into_iter().enumerate() {
        let enemies = if i == 0 {
            r.team(LAB)?
        } else {
            gifts[i - 1].clone()
        };
        let moves: Vec<_> = r
            .pool(start.id, 5, l, 0)?
            .into_iter()
            .filter(Move::usable)
            .collect();
        let res = start
            .choices()
            .into_iter()
            .filter_map(|a| evaluate(Actor::new(&start, l, 24, a), &moves, &enemies, &r.chart))
            .min_by_key(|p| p.risk);
        if verbose {
            println!(
                "L{l}: {} against {}",
                names(&moves, &(0..moves.len()).collect::<Vec<_>>()),
                enemies
                    .iter()
                    .map(|f| f.species.name.as_str())
                    .collect::<Vec<_>>()
                    .join(", ")
            )
        }
        early.push(res.map(|p| (p.turns, p.risk)));
    }
    println!("lab..Erika (best-case turns, risk) {early:?}");
    let league: Vec<_> = LEAGUE
        .iter()
        .map(|&id| r.team(id))
        .collect::<Result<Vec<_>>>()?
        .into_iter()
        .flatten()
        .collect();
    let mut ranked = vec![];
    let mut tried = BTreeSet::new();
    for slot in r.safari(lead)? {
        if slot.level > goal || !tried.insert((slot.id, slot.level)) || slot.id == start.id {
            continue;
        }
        let mon = r.species(slot.id)?;
        if !mon.eligible() || mon.evolves {
            continue;
        }
        let moves: Vec<_> = r
            .pool(slot.id, slot.level, goal, 8)?
            .into_iter()
            .filter(Move::usable)
            .collect();
        for a in mon.choices() {
            if let Some(p) = evaluate(Actor::new(&mon, goal, 24, a), &moves, &league, &r.chart) {
                ranked.push((p, slot.clone(), mon.clone(), a, moves.clone()))
            }
        }
    }
    ranked.sort_by_key(|(p, s, _, _, _)| (p.risk, p.turns, std::cmp::Reverse(s.level)));
    println!(
        "{} Safari species/level/ability plans at L{goal}",
        ranked.len()
    );
    let mut shown = BTreeSet::new();
    for (p, s, m, a, moves) in ranked {
        if !shown.insert(m.id) {
            continue;
        }
        println!(
            "{}#{} L{} area=1.{} slot={} catch={} {} {:?} turns={} risk={} {} left={:?}",
            m.name,
            m.id,
            s.level,
            s.map,
            s.slot,
            m.catch,
            r.ability(a)?,
            m.base,
            p.turns,
            p.risk,
            names(&moves, &p.set),
            p.left
        );
        if verbose && shown.len() == 1 {
            for (i, foe) in league.iter().enumerate() {
                let mv = &moves[p.choice[i]];
                let c = matchup(Actor::new(&m, goal, 24, a), mv, foe, &r.chart).unwrap();
                println!(
                    "{} {} L{} item={} {} vs {} x{} risk={}",
                    foe.trainer,
                    foe.species.name,
                    foe.level,
                    foe.item,
                    r.ability(foe.species.abilities[0])?,
                    mv.name,
                    c.turns,
                    c.risk
                )
            }
        }
        if shown.len() >= 3 {
            break;
        }
    }
    Ok(())
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn save_pp_for_immune() {
        let moves = vec![
            Move {
                pp: 1,
                ..Move::default()
            };
            2
        ];
        let c = Some(Cost {
            pp: 1,
            turns: 1,
            risk: 1,
        });
        let d = Some(Cost {
            pp: 1,
            turns: 1,
            risk: 4,
        });
        assert_eq!(
            solve(&moves, &[vec![c, d], vec![c, None]]).unwrap().choice,
            [1, 0]
        );
        assert!(solve(&moves, &[vec![c, None], vec![c, None]]).is_none())
    }
    #[test]
    fn no_illegal_shortcuts() {
        for id in [15, 19, 57, 70, 120, 127, 148, 153, 249, 291] {
            assert!(
                !Move {
                    id,
                    power: 120,
                    pp: 10,
                    ..Move::default()
                }
                .usable()
            )
        }
        for id in [144, 150, 248, 401, 410] {
            assert!(
                !Species {
                    id,
                    ..Species::default()
                }
                .eligible()
            )
        }
    }
}
