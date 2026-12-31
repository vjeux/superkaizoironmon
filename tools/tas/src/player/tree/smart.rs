//! Public FRLG trainer decision rules on hypothetical sets, not on an emulator.
//! Implements TryToFaint, ordinary attack exclusions, random tie selection,
//! type immunities and selected CheckViability effects (not the whole VM).
//! No pending player choice, live trainer, game RNG or hidden data in this API.
use super::opponent::Attack;
use super::{Actor, Chart, Move};
use super::{Draw, Position, setup::Stages};
pub(super) fn multiplier(m: &Move, defender: Actor, chart: &Chart) -> u16 {
    let row = &chart[m.kind as usize];
    let [a, b] = defender.types;
    u16::from(row[a as usize])
        * if a == b {
            10
        } else {
            u16::from(row[b as usize])
        }
}
// The evaluator gets its own independent fixture set. It returns only an index
// to the synthetic battle driver, never to the planner.
pub(crate) fn fixture_index(
    set: [&Move; 4],
    attacker: Actor,
    defender: Actor,
    hp: [u32; 2],
    chart: &Chart,
    seed: u64,
    turn: usize,
) -> usize {
    let moves = set.map(|m| Attack {
        id: m.id,
        power: m.power,
        hit: attacker.hit_at(m, m.power, &defender, chart) * 100 / 85,
        physical: m.kind <= 8,
        effectiveness: multiplier(m, defender, chart),
        acc: m.accuracy.into(),
        priority: m.priority,
    });
    select(
        moves,
        Turn {
            current: Position {
                hp: hp[0],
                enemy: hp[1],
                ..Default::default()
            },
            max: attacker.stats[0],
            target_max: defender.stats[0],
            target_faster: defender.stats[3] > attacker.stats[3],
            first: turn == 0,
            ..Default::default()
        },
        Draw(seed),
        turn,
    )
}

#[derive(Clone, Copy, Default)]
pub(super) struct Turn {
    pub current: Position,
    pub max: u32,
    pub target_max: u32,
    pub target_faster: bool,
    pub first: bool,
    pub target_status: bool,
    pub stages: Stages,
}
fn ranked(a: Attack) -> bool {
    a.power > 1
        && !matches!(
            a.id,
            120 | 153
                | 138
                | 13
                | 143
                | 63
                | 307
                | 308
                | 130
                | 76
                | 255
                | 264
                | 276
                | 284
                | 323
                | 315
                | 354
        )
}
fn viability(a: Attack, turn: Turn, coin: u8, coin2: u8) -> i16 {
    let p = turn.current;
    let health = 100 * p.enemy / turn.max.max(1);
    let target = 100 * p.hp / turn.target_max.max(1);
    let resisted = a.effectiveness < 100;
    let quicker = turn.target_faster;
    match a.id {
        252 => {
            if turn.first {
                2
            } else {
                -8
            }
        }
        71 | 72 | 141 | 202 if resisted && coin >= 50 => -3,
        2 | 75 | 152 | 163 | 177 | 238 | 299 | 314 | 342 | 348
            if !resisted && (a.effectiveness > 100 || coin >= 128) && coin2 >= 128 =>
        {
            1
        }
        63 | 307 | 308 | 276 if resisted || if quicker { health >= 60 } else { health > 40 } => -1,
        315 | 354 if resisted || health <= if quicker { 80 } else { 60 } => -1,
        284 | 323 if resisted || target <= if quicker { 70 } else { 50 } => -1,
        13 | 76 | 130 | 143 => {
            if resisted {
                -2
            } else if health <= 38 {
                -1
            } else {
                0
            }
        }
        162 if target <= 50 => -1,
        263 if turn.target_status => 1,
        196 | 317 | 341 if !quicker => -3,
        196 | 317 | 341 if coin >= 70 => 2,
        138 if !turn.target_status => -8,
        173 | 214 if !p.asleep => -8,
        255 | 256 => -10,
        77 | 86 | 92 | 261 | 137 | 78 | 47 | 79 | 95 | 142 | 320 if turn.target_status => -10,
        105 | 135 | 208 | 234 | 235 | 236 if health == 100 => -8,
        _ => 0,
    }
}
fn scores(set: [Attack; 4], turn: Turn, r: Draw, t: usize) -> [i16; 4] {
    // One independent score roll per slot; use it both for KO and ranking.
    // The attack roll that eventually lands will come from another lane.
    let sample: [u32; 4] = std::array::from_fn(|i| {
        let a = set[i];
        if a.power <= 1 {
            return 0;
        }
        let d = if a.physical { 1 } else { 4 };
        let base = a.hit * 1000 / turn.current.stages.scale(turn.stages, d, 1000);
        (base * (100 - r.at(t, 70 + i as u64) % 16) / 100).max(1)
    });
    let top = (0..4)
        .filter(|&i| ranked(set[i]))
        .map(|i| sample[i])
        .max()
        .unwrap_or(0);
    std::array::from_fn(|i| {
        let a = set[i];
        if a.id == 0 {
            return 0;
        }
        let mut score = 100
            + viability(
                a,
                turn,
                r.at(t, 75 + i as u64) as u8,
                r.at(t, 79 + i as u64) as u8,
            );
        if a.hit == 0 && a.power > 0 && a.effectiveness == 0 {
            score -= 10;
        }
        if a.power > 1 && sample[i] >= turn.current.hp {
            if !matches!(a.id, 120 | 153) {
                score += 4;
                if matches!(a.id, 98 | 183 | 245) {
                    score += 2;
                }
            }
        } else if ranked(a) && sample[i] < top {
            score -= 1;
        }
        score
    })
}
pub(super) fn select(set: [Attack; 4], turn: Turn, r: Draw, t: usize) -> usize {
    let score = scores(set, turn, r, t);
    let best = *score.iter().max().unwrap();
    let count = score.iter().filter(|&&x| x == best).count();
    (0..4)
        .filter(|&i| score[i] == best)
        .nth(r.at(t, 84) as usize % count)
        .unwrap()
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn prefer_finishing_priority_and_drop_walled_hits() {
        let hit = Attack {
            id: 33,
            power: 40,
            hit: 30,
            effectiveness: 100,
            ..Default::default()
        };
        let set = [
            hit,
            Attack { id: 98, ..hit },
            Attack { hit: 8, ..hit },
            Attack {
                hit: 0,
                effectiveness: 0,
                ..hit
            },
        ];
        let mut turn = Turn {
            current: Position {
                hp: 20,
                enemy: 30,
                ..Default::default()
            },
            max: 30,
            target_max: 40,
            ..Default::default()
        };
        assert_eq!(scores(set, turn, Draw(21), 0), [104, 106, 99, 89]);
        turn.current.hp = 40;
        assert!(scores(set, turn, Draw(21), 0)[1] <= 100);
        let mut mask = 0;
        for j in 0..256 {
            mask |= 1 << select([hit; 4], turn, Draw(j), 0);
        }
        assert_eq!(mask, 15);
        assert_eq!(
            scores(
                [Attack {
                    id: 82,
                    power: 1,
                    hit: 40,
                    ..hit
                }; 4],
                turn,
                Draw(21),
                0
            ),
            [100; 4]
        );
    }
}
