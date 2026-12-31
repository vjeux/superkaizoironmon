//! Blind turn model: compare spending a healing turn with every available
//! attack under the SAME independent hypotheses. No emulator or cartridge.
use super::{Name, Notes, View, accuracy, damage, legal, offensive_at, power, scenarios};
use crate::rom::Chart;
#[derive(Clone, Copy, Debug)]
pub struct Prices {
    pub health: i32,  // continuation value of a full bar at the next foe
    pub reserve: i32, // value of keeping the single-use heal
    pub miss: i32,    // extra penalty for misses creating free turns
    pub burst: i32,   // weight on plausible big replies
}
pub const DEPLOY: Prices = Prices {
    health: 500,
    reserve: 40,
    miss: 80,
    burst: 135,
};
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Act {
    Attack(usize),
    Heal,
}
#[derive(Clone, Copy)]
struct Hit {
    damage: u32,
    accuracy: u32,
    first: bool,
    drain: bool,
    recoil: bool,
    drop: bool,
    charge: bool,
    recharge: bool,
    flinch: bool,
}
struct Hypothesis<'a> {
    hits: &'a [Hit; 4],
    hp: u32,
    reply: u32,
    k: usize,
}
fn utility(
    v: &View,
    notes: &Notes,
    prices: Prices,
    start: usize,
    heal: u32,
    sample: Hypothesis<'_>,
) -> i32 {
    let Hypothesis { hits, hp, reply, k } = sample;
    let mut mine = v.hp;
    let max = v.mine.stats[0];
    let mut foe = hp;
    let mut pp = v.pp;
    let mut delay = false;
    let mut charging = false;
    let mut drop = [false; 2];
    let mut taxed = 0;
    // After the opening play we use a simple public continuation policy:
    // repeat the chosen hit or finish with the best *observed* alternative.
    // The opponent's sampled stats never decide which follow-up is tried.
    let mut slot = if start == 4 {
        v.moves
            .iter()
            .enumerate()
            .filter(|(i, _)| hits[*i].accuracy > 0)
            .max_by_key(|(i, m)| (notes.damage[*i], u32::from(m.power) * hits[*i].accuracy))
            .map_or(0, |(i, _)| i)
    } else {
        start
    };
    let mut n = 0;
    for t in 0..6 {
        n = t + 1;
        let healing = t == 0 && start == 4;
        let mut skip = false;
        let mut dealt = 0;
        let roll = |lane: u32| {
            let mut x = (k as u32 * 1877 + lane * 113 + t * 31 + 1).wrapping_mul(0x9e3779b9);
            x ^= x >> 16;
            x = x.wrapping_mul(0x85ebca6b);
            (x ^ (x >> 13)) % 100
        };
        let incoming = if roll(1) < 19 {
            0
        } else if roll(2) < 7 {
            reply * 2
        } else {
            reply
        };
        if healing {
            mine = (mine + heal).min(max)
        } else if delay {
            delay = false
        } else {
            if pp[slot] == 0
                || (v.moves[slot].id == 252 && t > 0)
                || (drop[usize::from(v.moves[slot].kind > 8)] && t > 0)
            {
                let best = (0..4)
                    .filter(|&i| pp[i] > 0 && hits[i].accuracy > 0 && v.moves[i].id != 252)
                    .max_by_key(|&i| {
                        let m = &v.moves[i];
                        let price = if drop[usize::from(m.kind > 8)] { 2 } else { 1 };
                        (
                            notes.damage[i],
                            u32::from(m.power) * hits[i].accuracy / price,
                        )
                    });
                if let Some(i) = best { slot = i } else { break }
            }
            let h = hits[slot];
            if h.accuracy == 0 {
                break;
            }
            if h.charge && !charging {
                charging = true;
                if !matches!(v.moves[slot].id, 91 | 340) {
                    mine = mine.saturating_sub(incoming)
                }
                if mine == 0 {
                    break;
                }
                continue;
            }
            if !h.first {
                mine = mine.saturating_sub(incoming);
                if mine == 0 {
                    break;
                }
                skip = true;
            }
            charging = false;
            pp[slot] -= 1;
            if roll(3) < h.accuracy {
                let side = usize::from(v.moves[slot].kind > 8);
                let d = if drop[side] && !matches!(v.moves[slot].id, 49 | 82 | 69 | 101) {
                    h.damage / 2
                } else {
                    h.damage
                };
                dealt = d.min(foe);
                foe -= dealt;
                if h.drain {
                    if notes.immunity == 64 {
                        mine = mine.saturating_sub(dealt / 2)
                    } else {
                        mine = (mine + dealt / 2).min(max)
                    }
                }
                if h.recoil {
                    mine = mine.saturating_sub(dealt / 3)
                }
                if h.drop {
                    drop[usize::from(v.moves[slot].kind > 8)] = true;
                    taxed += 45;
                }
                if h.flinch && dealt != 0 {
                    skip = true
                }
                delay = h.recharge;
            } else {
                taxed += prices.miss;
            }
        }
        if mine == 0 {
            break;
        }
        if foe == 0 {
            if notes.destiny && !skip
                || notes.immunity == 24 && v.moves[slot].contact && mine <= max / 16
            {
                return -1200;
            }
            let carry = if v.lab {
                0
            } else {
                prices.health * mine as i32 / max.max(1) as i32
            };
            let debt = if delay && !v.lab { 150 } else { 0 };
            return 1100 + carry - 46 * n as i32 - taxed - debt;
        }
        if !skip {
            mine = mine.saturating_sub(incoming)
        }
        if (notes.counter && v.moves[slot].kind <= 8 || notes.mirror && v.moves[slot].kind > 8)
            && dealt > 0
            && roll(4) < 50
        {
            mine = mine.saturating_sub(dealt * 2)
        }
        if mine == 0 {
            break;
        }
    }
    // Distinguish two losing lines when the measured window is too short.
    -600 + (hp - foe) as i32 * 300 / hp as i32 + if mine > 0 { 400 } else { 0 } - n as i32 * 4
}
/// Shared random numbers here are synthetic quadrature points only. No live
/// randomization, opponent stats, decision, reserves or event timing enter.
pub fn plan(v: &View, notes: &Notes, chart: &Chart, heal: u32, prices: Prices) -> Option<Act> {
    if notes.blocked {
        return None;
    }
    let powers = v
        .moves
        .each_ref()
        .map(|m| power(m, v.hp, v.mine.stats[0], v.lab));
    let mut allowed = 0u8;
    for (i, m) in v.moves.iter().enumerate() {
        let key = Name::from_display(&m.name);
        if v.pp[i] > 0
            && legal(m, v.mine.ability, v.lab)
            && offensive_at(m, powers[i])
            && m.id != v.disabled
            && m.id != v.last_forbidden
            && !(m.id == 252 && notes.previous.is_some())
            && !key.is_some_and(|k| notes.sealed.contains(&k))
            && (notes.choice_band.is_none() || notes.choice_band == key)
        {
            allowed |= 1 << i;
        }
    }
    if allowed == 0 {
        return None;
    }
    let mut scores = [0i32; 5];
    let mut possible = 0u8;
    let heal = heal.min(v.mine.stats[0].saturating_sub(v.hp));
    let mut acted = 0;
    for (k, mut foe) in scenarios(v).enumerate() {
        foe.ability = notes.immunity;
        if let Some(t) = notes.transformed_type {
            foe.types = [t, t]
        }
        for (j, stage) in notes.enemy_def.iter().copied().enumerate() {
            let i = [2, 5][j];
            let f = u32::from(stage.unsigned_abs());
            foe.stats[i] = if stage >= 0 {
                foe.stats[i] * (2 + f) / 2
            } else {
                foe.stats[i] * 2 / (2 + f)
            };
        }
        let max = foe.stats[0];
        let hp = ((max * v.pixels).div_ceil(48)).max(1);
        let hits = std::array::from_fn(|i| {
            let m = &v.moves[i];
            let eligible = allowed & (1 << i) != 0;
            let mut d = if eligible {
                damage(m, powers[i], v.mine, foe, chart)
            } else {
                0
            };
            if d > 0 && notes.damage[i] != 0 && !matches!(m.id, 284 | 323 | 315 | 354 | 276) {
                d = (max * u32::from(notes.damage[i]) / 48).max(1);
            } else if !matches!(m.id, 49 | 82 | 69 | 101) {
                d = d * (85 + ((k as u32 * 11 + 5) % 16)) / 85;
            }
            if notes.no_progress[m.kind as usize] >= 2 && notes.damage[i] == 0 {
                d = 0;
            }
            if d > 0 {
                possible |= 1 << i;
            }
            let first = m.priority > 0
                || m.priority == 0
                    && (v.mine.stats[3] > foe.stats[3]
                        || v.mine.stats[3] == foe.stats[3] && k % 2 == 0);
            Hit {
                damage: d,
                accuracy: if eligible {
                    accuracy(m, v.mine.ability)
                } else {
                    0
                },
                first,
                drain: matches!(m.id, 71 | 72 | 141 | 202),
                recoil: matches!(m.id, 36 | 38 | 66 | 344),
                drop: matches!(m.id, 315 | 354 | 276),
                charge: matches!(m.id, 91 | 340 | 76),
                recharge: matches!(m.id, 63 | 307 | 308),
                flinch: m.id == 252 && first,
            }
        });
        let side = (k >> 1) & 1;
        let attack = foe.stats[[1, 4][side]];
        let defense = v.mine.stats[[2, 5][side]].max(1);
        let power = [40, 55, 65, 75, 85, 95, 110, 125][(k * 5 + k / 8) % 8];
        let base = (2 * v.level / 5 + 2) * attack * power / defense / 50 + 2;
        let reply = if notes.incoming > 0 && k % 4 != 0 {
            notes.incoming
        } else {
            base * (prices.burst as u32) / 100
        };
        for (i, s) in scores.iter_mut().enumerate() {
            if i < 4 && allowed & (1 << i) == 0 || i == 4 && heal == 0 {
                continue;
            }
            *s += utility(
                v,
                notes,
                prices,
                i,
                heal,
                Hypothesis {
                    hits: &hits,
                    hp,
                    reply: reply.max(1),
                    k,
                },
            );
        }
        acted += 1;
    }
    if possible == 0 {
        return None;
    }
    for (i, m) in v.moves.iter().enumerate() {
        let debt = if v.long_window && v.pp[i] <= 3 { 55 } else { 0 }
            + if notes.ineffective & (1 << i) != 0 {
                100
            } else {
                0
            }
            + if m.contact { 18 } else { 0 };
        scores[i] -= acted * debt;
    }
    scores[4] -= acted * prices.reserve;
    let pick = (0..5)
        .filter(|&i| {
            if i == 4 {
                heal > 0
            } else {
                possible & (1 << i) != 0
            }
        })
        .max_by_key(|&i| (scores[i], std::cmp::Reverse(i)))?;
    Some(if pick == 4 {
        Act::Heal
    } else {
        Act::Attack(pick)
    })
}
