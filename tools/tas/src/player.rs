//! Pure strategy. This module receives a player view and fixed Gen III
//! mechanics. It has no link to a game instance, world, game file or seed.
use crate::{
    rom::{Chart, Move, Species},
    scout::Actor,
};
#[derive(Clone)]
pub struct View {
    pub mine: Actor,
    pub hp: u32,
    pub moves: [Move; 4],
    pub pp: [u32; 4],
    pub foe: Species,
    pub level: u32,
    pub pixels: u32,
    pub lab: bool,
    pub disabled: usize,
    pub last_forbidden: usize,
    pub long_window: bool,
}
#[derive(Clone, Default)]
pub struct Notes {
    pub previous: Option<(usize, u32, usize, u32, u32)>,
    pub ineffective: Vec<usize>,
    pub damage: [u32; 4],
    pub incoming: u32,
}
fn legal(m: &Move, ab: u8, lab: bool) -> bool {
    m.id != 0
        && !matches!(
            m.id,
            15 | 19
                | 57
                | 70
                | 127
                | 148
                | 249
                | 291
                | 120
                | 153
                | 165
                | 102
                | 144
                | 118
                | 214
                | 274
                | 271
                | 119
                | 166
                | 235
                | 156
                | 105
                | 135
                | 208
                | 215
                | 234
                | 236
                | 273
                | 220
                | 147
                | 73
        )
        && (lab || !(matches!(ab, 37 | 74) && m.kind <= 8))
}
fn offensive(m: &Move) -> bool {
    m.usable()
        || matches!(
            m.id,
            216 | 218
                | 49
                | 69
                | 82
                | 101
                | 315
                | 354
                | 338
                | 307
                | 308
                | 63
                | 91
                | 76
                | 340
                | 252
                | 175
                | 179
        )
}
fn power(m: &Move, hp: u32, max: u32, lab: bool) -> u8 {
    match m.id {
        216 => {
            if lab {
                28
            } else {
                56
            }
        }
        218 => {
            if lab {
                74
            } else {
                28
            }
        }
        284 | 323 => (150 * hp / max.max(1)).clamp(1, 150) as u8,
        24 | 41 | 155 | 3 | 4 | 31 | 42 | 131 | 140 | 154 | 198 | 292 | 331 | 333 | 350 => {
            m.power.saturating_mul(2)
        }
        67 => 50,
        175 | 179 => match hp * 48 / max.max(1) {
            0..=1 => 200,
            2..=4 => 150,
            5..=9 => 100,
            10..=16 => 80,
            17..=32 => 40,
            _ => 20,
        },
        _ => m.power,
    }
}
fn accuracy(m: &Move, ab: u8) -> u32 {
    let h = if m.accuracy == 0 {
        100
    } else {
        m.accuracy as u32
    };
    match ab {
        14 => (h * 13 / 10).min(100),
        55 if m.kind <= 8 && m.accuracy != 0 => h * 4 / 5,
        _ => h,
    }
}
/// Coverage over all ordinary public type matchups, excluding knowledge of
/// this game's encounters. Penalize losing the only reliable or high-PP hit.
fn loadout(moves: &[Move; 4], me: Actor, chart: &Chart) -> u64 {
    let mut total = 0;
    let mut budget = 0;
    for ty in (0..18).filter(|&t| t != 9) {
        let mut top = 0;
        let mut second = 0;
        for m in moves {
            if !legal(m, me.ability, false) || !offensive(m) {
                continue;
            }
            let off = me.stats[if m.kind <= 8 { 1 } else { 4 }];
            let p = match m.id {
                49 | 82 | 69 | 101 => 60,
                284 | 323 => 114,
                216 => 78,
                218 => 22,
                63 | 307 | 308 | 91 | 340 | 76 => 66,
                315 | 354 => 94,
                _ => power(m, 100, 100, false) as u32,
            };
            let stab = if me.types.contains(&m.kind) { 3 } else { 2 };
            let eff = chart[m.kind as usize][ty] as u64;
            let acc = u64::from(accuracy(m, me.ability));
            let v = u64::from(off) * u64::from(p) * stab * eff * acc * acc / 10000;
            if v > top {
                second = top;
                top = v
            } else if v > second {
                second = v
            }
            if ty == 0 {
                budget += m.pp.min(20) as u64;
            }
        }
        total += top + second / 4;
    }
    total * (35 + budget.min(40)) / 60
}
pub fn learn(me: Actor, set: &[Move; 4], new: &Move, chart: &Chart) -> Option<usize> {
    if !legal(new, me.ability, false) || !offensive(new) {
        return None;
    }
    let before = loadout(set, me, chart);
    let mut best = before;
    let mut result = None;
    for i in 0..4 {
        let mut next = set.clone();
        next[i] = new.clone();
        let x = loadout(&next, me, chart);
        if x > best {
            best = x;
            result = Some(i)
        }
    }
    result
}
fn damage(m: &Move, me: Actor, foe: Actor, chart: &Chart) -> u32 {
    let base = me.hit(m, &foe, chart, false);
    if base == 0 {
        return 0;
    }
    match m.id {
        49 => 20,
        82 => 40,
        69 | 101 => me.level,
        _ => base,
    }
}
/// A hypothesis about the opponent, never the actual stat spread. The same
/// fixed grid is used for all attempts. Only species, level and visible health
/// constrain it; a hit observed on the HP bar updates our next estimate.
fn scenarios(v: &View) -> [Actor; 48] {
    let bst = v.foe.base.iter().map(|&x| u32::from(x)).sum::<u32>();
    std::array::from_fn(|k| {
        let mut x = (k as u32 + 1) * 317;
        let w: [u32; 6] = std::array::from_fn(|_| {
            x = x.wrapping_mul(1664525).wrapping_add(1013904223);
            (x >> 16) + 1
        });
        let sum = w.iter().sum::<u32>();
        let stats = std::array::from_fn(|i| {
            let b = 10 + u32::from(i == 0) * 10 + (bst - 70) * w[i] / sum;
            (b * 2 + 12) * v.level / 100 + if i == 0 { v.level + 10 } else { 5 }
        });
        Actor {
            stats,
            types: v.foe.types,
            level: v.level,
            ability: 0,
        }
    })
}
impl Notes {
    pub fn decide(&mut self, v: &View, chart: &Chart) -> Option<usize> {
        if let Some((species, level, slot, bar, hp)) = self.previous
            && (species, level) == (v.foe.id, v.level)
            && v.pixels <= bar
        {
            self.incoming = self.incoming.max(hp.saturating_sub(v.hp));
            let loss = bar - v.pixels;
            if loss > 0 {
                self.damage[slot] = loss
            } else if v.moves[slot].accuracy >= 95 || v.moves[slot].accuracy == 0 {
                self.ineffective.push(slot)
            }
        } else {
            *self = Self::default()
        }
        let mut moves = v.moves.clone();
        for m in &mut moves {
            m.power = power(m, v.hp, v.mine.stats[0], v.lab)
        }
        let possible = scenarios(v);
        let mut scores = [0i64; 4];
        let mut available = [false; 4];
        let mut fallback = None;
        for (i, m) in moves.iter().enumerate() {
            if v.pp[i] == 0
                || m.id == v.disabled
                || m.id == v.last_forbidden
                || !legal(m, v.mine.ability, v.lab)
            {
                continue;
            }
            if matches!(
                m.id,
                1 | 10
                    | 33
                    | 45
                    | 43
                    | 39
                    | 86
                    | 95
                    | 108
                    | 109
                    | 142
                    | 28
                    | 77
                    | 78
                    | 79
                    | 92
                    | 261
                    | 97
                    | 96
                    | 14
                    | 74
                    | 106
                    | 150
                    | 116
                    | 100
                    | 113
                    | 115
                    | 227
                    | 269
                    | 207
                    | 52
                    | 103
                    | 104
                    | 81
                    | 260
                    | 270
                    | 48
                    | 50
                    | 110
                    | 112
            ) && v.lab
            {
                fallback = Some(i)
            }
            if !offensive(m) || m.id == 252 && self.previous.is_some() {
                continue;
            }
            available[i] = true;
        }
        for e in possible {
            let max = e.stats[0];
            let hp = (max * v.pixels).div_ceil(48).max(1);
            let d: [u32; 4] = std::array::from_fn(|i| {
                if self.damage[i] != 0 && !matches!(moves[i].id, 284 | 323) {
                    (max * self.damage[i] / 48).max(1)
                } else {
                    damage(&moves[i], v.mine, e, chart)
                }
            });
            for (i, m) in moves.iter().enumerate() {
                if !available[i] {
                    continue;
                }
                let risk = if self.incoming >= v.hp {
                    4
                } else if v.hp * 3 < v.mine.stats[0] {
                    2
                } else {
                    1
                };
                let faster = m.priority > 0 || m.priority == 0 && v.mine.stats[3] > e.stats[3];
                let hit = accuracy(m, v.mine.ability) as i64;
                let ko = d[i] >= hp;
                let next = (0..4)
                    .filter(|&j| available[j] && (i != j || v.pp[i] > 1))
                    .map(|j| {
                        let future = if matches!(m.id, 315 | 354) && moves[j].kind > 8 {
                            d[j] / 2
                        } else {
                            d[j]
                        };
                        let left = hp.saturating_sub(d[i]).max(1);
                        i64::from(accuracy(&moves[j], v.mine.ability))
                            * (future.min(left) * 100 / left) as i64
                    })
                    .max()
                    .unwrap_or(0);
                let pct = (100 * d[i].min(hp) / hp) as i64;
                let mut utility = hit * (pct * 4 + if ko { 330 * risk } else { 0 })
                    + if ko { 0 } else { next * hit / 100 };
                if faster && ko {
                    utility += hit * 145 * risk
                }
                if m.id == 252 && d[i] > 0 {
                    utility += 13000
                }
                if matches!(m.id, 71 | 72 | 141 | 202) && v.hp < v.mine.stats[0] {
                    utility += 7000
                }
                if d[i] == 0 {
                    utility -= 100000
                }
                if matches!(m.id, 63 | 76 | 307 | 308 | 91 | 340) {
                    utility -= 12000
                }
                if matches!(m.id, 36 | 38 | 66 | 344) {
                    utility -= 7000
                }
                if matches!(m.id, 315 | 354 | 276) && !v.lab {
                    utility -= 12500
                }
                if self.ineffective.contains(&i) {
                    utility -= 38000
                }
                if v.long_window && v.pp[i] <= 3 {
                    utility -= 4500
                }
                if !m.contact {
                    utility += 950
                }
                scores[i] += utility + v.pp[i].min(18) as i64 * 120;
            }
        }
        let pick = (0..4)
            .filter(|&i| available[i])
            .max_by_key(|&i| (scores[i], std::cmp::Reverse(i)))
            .or(fallback)
            .or_else(|| {
                // Don't abandon the lab just because our damage model has no
                // line. Try a usable attack (including charge/lock moves), or
                // a non-healing status option to get through Disable/Torment.
                (0..4)
                    .filter(|&i| {
                        let m = &moves[i];
                        v.lab
                            && v.pp[i] > 0
                            && legal(m, v.mine.ability, true)
                            && !matches!(m.id, 256 | 275 | 287 | 289 | 312 | 138)
                            && m.id != v.disabled
                            && m.id != v.last_forbidden
                    })
                    .max_by_key(|&i| (moves[i].power, accuracy(&moves[i], v.mine.ability), v.pp[i]))
            })?;
        self.previous = Some((v.foe.id, v.level, pick, v.pixels, v.hp));
        Some(pick)
    }
}
