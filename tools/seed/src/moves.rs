//! Fixed-profile level-up moves. The type balancing pass consumes random
//! numbers even though the actual picks are not type-themed.
use crate::data::{type_id, Species, TYPES};
use crate::random::Random;
use crate::Stats;
#[derive(Default, Debug)]
pub struct Move {
    pub name: &'static str,
    pub kind: usize,
    pub power: f64,
    pub accuracy: u16,
    pub pp: u16,
    pub physical: bool,
    pub reliable: bool,
}
pub struct MovePool {
    pub info: Vec<Move>,
    valid: Vec<usize>,
    physical: Vec<usize>,
    special: Vec<usize>,
    types: [Vec<usize>; 17],
    averages: [f64; 17],
}
impl MovePool {
    pub fn load() -> Self {
        let mut p = Self {
            info: vec![Move::default()],
            valid: vec![],
            physical: vec![],
            special: vec![],
            types: Default::default(),
            averages: [0.; 17],
        };
        for row in include_str!("moves.txt").lines() {
            let [num, name, ty, power, acc, pp]: [&str; 6] = row
                .split_whitespace()
                .collect::<Vec<_>>()
                .try_into()
                .unwrap();
            let id = num.parse::<usize>().unwrap();
            assert_eq!(p.info.len(), id);
            let kind = if ty == "MYSTERY" { 17 } else { type_id(ty) };
            let hits = match id {
                3 | 4 | 31 | 42 | 131 | 140 | 154 | 198 | 292 | 331 | 333 | 350 => 3.,
                24 | 41 | 155 => 2.,
                167 => 2.71,
                _ => 1.,
            };
            let power = power.parse::<f64>().unwrap() * hits;
            let accuracy = acc.parse().unwrap();
            let physical = matches!(
                ty,
                "NORMAL"
                    | "FIGHTING"
                    | "FLYING"
                    | "GROUND"
                    | "ROCK"
                    | "BUG"
                    | "POISON"
                    | "STEEL"
                    | "GHOST"
            );
            let reliable = !matches!(
                id,
                12 | 32
                    | 49
                    | 82
                    | 90
                    | 99
                    | 120
                    | 132
                    | 138
                    | 153
                    | 173
                    | 205
                    | 206
                    | 248
                    | 252
                    | 255
                    | 264
                    | 301
                    | 329
                    | 353
            ) && (power >= 100.
                || (power >= 50. && (accuracy >= 90 || accuracy == 0)));
            p.info.push(Move {
                name,
                kind,
                power,
                accuracy,
                physical,
                reliable,
                pp: pp.parse().unwrap(),
            });
            if matches!(id, 15 | 19 | 57 | 70 | 127 | 148 | 165 | 249 | 291) {
                continue;
            }
            p.valid.push(id);
            if kind < TYPES.len() {
                p.types[kind].push(id);
            }
            if reliable {
                if physical {
                    p.physical.push(id)
                } else {
                    p.special.push(id)
                }
            }
        }
        for (i, t) in p.types.iter().enumerate() {
            p.averages[i] =
                t.iter().map(|&id| p.info[id].power as u32).sum::<u32>() as f64 / t.len() as f64;
        }
        p
    }
    pub fn balance(&self, r: &mut Random) {
        let mean = self.averages.iter().sum::<f64>() / 17.;
        let mut candidates = Vec::new();
        for (i, &initial) in self.averages.iter().enumerate() {
            let mut avg = initial;
            if (0.75 * mean..=1.25 * mean).contains(&avg) {
                continue;
            }
            let mut pool = self.types[i].clone();
            let mut seen = [false; 355];
            for low in [true, false] {
                for _ in 0..10000 {
                    if if low {
                        avg >= mean * 0.75
                    } else {
                        avg <= mean * 1.25
                    } {
                        break;
                    }
                    candidates.clear();
                    candidates.extend(pool.iter().copied().filter(|&id| {
                        if low {
                            self.info[id].power > avg
                        } else {
                            self.info[id].power < avg
                        }
                    }));
                    if candidates.is_empty() {
                        break;
                    }
                    if candidates.iter().all(|&id| seen[id]) {
                        seen.fill(false);
                    } else {
                        candidates.retain(|&id| !seen[id]);
                    }
                    let id = candidates[r.index(candidates.len())];
                    avg = (avg * pool.len() as f64 + self.info[id].power) / (pool.len() + 1) as f64;
                    pool.push(id);
                    seen[id] = true;
                }
            }
        }
    }
    pub fn learn(
        &self,
        r: &mut Random,
        dex: &[Species],
        stats: &[Stats],
        target: usize,
    ) -> Vec<usize> {
        let mut set = Vec::new();
        for id in 1..=target {
            let levels = &dex[id].levels;
            let forced = levels.iter().take_while(|&&lv| lv == 1).count() - 1;
            let mut attack = 0;
            set.clear();
            for pos in 0..levels.len() {
                let mut choices = &self.valid;
                if pos == forced {
                    let [_, atk, _, spa, _, _] = stats[id];
                    choices = if r.fraction() < (atk as f64 / (atk + spa) as f64) {
                        &self.physical
                    } else {
                        &self.special
                    };
                }
                // Both category pools have more members than the number of
                // prior level-one moves, so the fallback is unreachable.
                let selected = loop {
                    let pick = choices[r.index(choices.len())];
                    if !set.contains(&pick) {
                        break pick;
                    }
                };
                if pos == forced {
                    attack = selected;
                }
                set.push(selected);
            }
            r.shuffle(&mut set);
            if id == target {
                let idx = set.iter().position(|&n| n == attack).unwrap();
                set.swap(forced, idx);
            }
        }
        set
    }
}
