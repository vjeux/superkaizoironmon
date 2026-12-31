//! Synthetic move sets based on public move data and announcements only. The
//! selector gets the pre-turn public position, never our pending choice. Once
//! selected, damage is resolved against status at impact time, not selection.
use super::{Actor, Chart, Draw, Move, Position, View, field_damage, power, strikes};
#[derive(Clone, Copy, Default, Debug)]
pub(super) struct Attack {
    pub id: usize,
    pub power: u8,
    pub effectiveness: u16,
    pub hit: u32,
    pub physical: bool,
    pub acc: u32,
    pub priority: i8,
}
impl Attack {
    pub fn amount(self, p: Position) -> u32 {
        if self.id == 263 && (p.poison || p.paralyzed) {
            self.hit * 2
        } else {
            self.hit
        }
    }
    pub fn pick(set: [Self; 4], p: Position, r: Draw, t: usize) -> Self {
        let k = (r.at(t, 24) % 4) as usize;
        if r.at(t, 25) % 100 < 18 {
            return set[k];
        }
        // Bias toward a likely KO or damage, leaving room for utility moves.
        let mut best = 0;
        let mut chosen = set[k];
        for (i, at) in set.into_iter().enumerate() {
            let hit = at.amount(p);
            let roll = 85 + r.at(t, 26 + i as u64) % 16;
            let d = hit * roll / 100;
            let score = if hit == 0 {
                if at.id != 0 && r.at(t, 36 + i as u64) % 100 < 25 {
                    p.hp * 80
                } else {
                    0
                }
            } else {
                d * at.acc.max(60) + if d >= p.hp { p.hp * 100 } else { 0 }
            };
            if score > best {
                best = score;
                chosen = at
            }
        }
        chosen
    }
}
#[derive(Clone, Copy)]
pub struct Pool<'a> {
    pub all: &'a [Move],
    pub seen: [usize; 4],
    pub last: Option<(usize, u32)>,
}
impl Pool<'_> {
    pub(super) fn fill(
        self,
        v: &View,
        foe: Actor,
        chart: &Chart,
        w: Option<u8>,
        r: Draw,
    ) -> [Attack; 4] {
        let mut ids = self.seen;
        for i in 0..4 {
            if ids[i] != 0 {
                continue;
            }
            let pos = (r.at(0, 50 + i as u64) as usize) % self.all.len();
            // Always give the hypothetical opponent access to at least one
            // plausible attack, but never override a revealed move.
            let force = i == 3 && !ids.iter().any(|&id| id != 0 && self.all[id - 1].power > 1);
            for off in 0..self.all.len() {
                let m = &self.all[(pos + off) % self.all.len()];
                if !ids.contains(&m.id)
                    && !matches!(
                        m.id,
                        165 | 144 | 118 | 119 | 214 | 274 | 173 | 138 | 117 | 264 | 255 | 353 | 206
                    )
                    && (!force || m.power >= 40)
                {
                    ids[i] = m.id;
                    break;
                }
            }
        }
        ids.map(|id| {
            let m = &self.all[id - 1];
            let mut defender = v.mine;
            if w.is_some() && matches!(defender.ability, 2 | 70) {
                defender.ability = 0;
            }
            let mut dmg = if m.power == 0 {
                0
            } else {
                field_damage(
                    m,
                    power(m, foe.stats[0], foe.stats[0], v.lab),
                    foe,
                    defender,
                    chart,
                    w,
                ) * 100
                    / 85
            };
            if strikes(id, 0) > 1 {
                dmg = field_damage(m, m.power, foe, defender, chart, w)
                    * if strikes(id, 7) == 2 { 2 } else { 3 }
                    * 100
                    / 85;
            }
            if let Some((seen, loss)) = self.last
                && id == seen
                && loss > 0
                && !matches!(id, 149 | 263 | 284 | 323)
            {
                dmg = (loss * 100 / 92).max(1);
            }
            let acc = match (id, w) {
                (87, Some(2)) => 100,
                (87, Some(70)) => 50,
                _ if m.accuracy == 0 => 100,
                _ => m.accuracy as u32,
            };
            Attack {
                id,
                power: m.power,
                effectiveness: super::smart::multiplier(m, defender, chart),
                hit: dmg,
                acc,
                physical: m.kind <= 8,
                priority: m.priority,
            }
        })
    }
}
#[test]
fn simultaneous_facade() {
    let mut p = Position {
        hp: 22,
        ..Default::default()
    };
    let at = Attack {
        id: 263,
        power: 70,
        effectiveness: 100,
        hit: 13,
        physical: true,
        acc: 100,
        priority: 0,
    };
    let chosen = Attack::pick([at; 4], p, Draw(9), 0);
    assert_eq!(chosen.amount(p), 13);
    p.poison = true;
    assert_eq!(chosen.amount(p), 26);
    p.poison = false;
    p.asleep = true;
    assert_eq!(chosen.amount(p), 13);
    p.asleep = false;
    p.paralyzed = true;
    assert_eq!(chosen.amount(p), 26);
    assert_eq!(Attack { id: 33, ..at }.amount(p), 13);
}
