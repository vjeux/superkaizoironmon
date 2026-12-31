//! Fixed ZX v4.6.0 predictor. No ROM input, writes or network access.
mod data;
mod evolution;
mod moves;
mod pairs;
mod random;
#[cfg(test)]
mod tests;
use data::{legendary, Data, N, SHEDINJA};
use random::Random;
use std::process::ExitCode;

type Stats = [u16; 6]; // HP, Atk, Def, SpA, SpD, Speed
const MIDDLE: usize = 2; // Squirtle, not the second ZX log entry!
const END: u64 = 1 << 48;

fn item(r: &mut Random, pc: bool) -> usize {
    loop {
        let v = r.index(377);
        // Non-bad FireRed items after the Lucky Egg tweak. The PC must not hold a TM.
        if matches!(v,1..=45|63..=71|73..=81|83..=86|93..=98|103..=104|106..=111|133..=138|140..=142|179..=190|192..=196|198..=201|203..=221)
            || (!pc && (289..=338).contains(&v))
        {
            return v;
        }
    }
}
fn wild_items(r: &mut Random, data: &Data) {
    for s in &data.dex[1..] {
        let x = r.fraction();
        if !s.guaranteed && x < 0.5 {
            continue;
        }
        let a = item(r, false);
        if if s.guaranteed {
            x >= 0.9
        } else {
            (0.8..0.95).contains(&x)
        } {
            while item(r, false) == a {}
        }
    }
}
fn roll_stats(r: &mut Random, mut bst: u16, shed: bool) -> Stats {
    loop {
        let mut weights = [0.; 6];
        for w in &mut weights[usize::from(shed)..] {
            *w = r.fraction();
        }
        let total = weights.iter().sum::<f64>();
        let budget = bst - if shed { 51 } else { 70 };
        let mut stats = weights.map(|w| 10 + ((w / total * budget as f64).round() as u16).max(1));
        if shed {
            stats[0] = 1;
        } else {
            stats[0] += 10;
        }
        if stats.iter().all(|&v| v <= 255) {
            return stats;
        }
        // ZX mutates the stats before recursing. Rounding can change their sum.
        bst = stats.iter().sum();
    }
}
fn ability(r: &mut Random, previous: usize) -> usize {
    loop {
        let a = r.index(77) + 1;
        if a == previous || matches!(a, 23 | 25 | 42 | 59 | 71..=77) {
            continue;
        }
        // The duplicate check happens before the variation draw in ZX.
        let other = match a {
            4 => 75,
            13 => 77,
            15 => 72,
            29 => 73,
            37 => 74,
            _ => return a,
        };
        return if r.index(2) == 0 { a } else { other };
    }
}
fn starters(r: &mut Random) -> [usize; 3] {
    let mut picks = [0; 3];
    for i in 0..3 {
        loop {
            let id = r.index(N) + 1;
            if !picks[..i].contains(&id) {
                picks[i] = id;
                break;
            }
        }
    }
    picks
}
struct Roll {
    seed: u64,
    pc: usize,
    held: usize,
    picks: [usize; 3],
    stats: [Stats; N + 1],
    abilities: [[usize; 2]; N + 1],
    checkpoints: [usize; 6],
    random: Random,
}
impl Roll {
    fn generate(data: &Data, seed: u64) -> Option<Self> {
        let mut r = Random::new(seed);
        let pc = item(&mut r, true);
        r.index(221); // Tutorial: first 251 species, excluding female-only and genderless.
        let tweaks = r.calls;
        wild_items(&mut r, data);
        let wild = r.calls;
        data.pools.consume(&mut r)?;
        let evo = r.calls;
        let mut stats = [[0; 6]; N + 1];
        for (id, s) in data.dex.iter().enumerate().skip(1) {
            stats[id] = roll_stats(&mut r, s.bst, id == SHEDINJA);
        }
        let traits = r.calls;
        let mut abilities = [[0; 2]; N + 1];
        for (id, pair) in abilities.iter_mut().enumerate().skip(1) {
            if id == SHEDINJA {
                pair[0] = 25;
                continue;
            }
            pair[0] = ability(&mut r, 0);
            if r.fraction() < 0.5 {
                pair[1] = ability(&mut r, pair[0]);
            }
        }
        let powers = r.calls;
        let picks = starters(&mut r);
        let checkpoints = [tweaks, wild, evo, traits, powers, r.calls];
        let held = item(&mut r, false);
        Some(Self {
            seed,
            pc,
            held,
            picks,
            stats,
            abilities,
            checkpoints,
            random: r,
        })
    }
    fn middle(&self) -> usize {
        self.picks[MIDDLE]
    }
    fn eligible(&self, d: &Data) -> bool {
        let id = self.middle();
        !legendary(id)
            && d.dex[id].bst < 599
            && self.stats[id].iter().sum::<u16>() < 599
            && self.abilities[id]
                .iter()
                .all(|a| !matches!(a, 4 | 25 | 37 | 54 | 74 | 75))
    }
    fn learnset(&self, d: &Data) -> Vec<usize> {
        let mut r = self.random.clone();
        d.moves.balance(&mut r);
        d.moves.learn(&mut r, &d.dex, &self.stats, self.middle())
    }
    fn l5<'a>(&self, d: &Data, set: &'a [usize]) -> &'a [usize] {
        let end = d.dex[self.middle()].levels.partition_point(|&x| x <= 5);
        &set[end - 4..end]
    }
    fn score(&self, d: &Data, set: &[usize]) -> i32 {
        let id = self.middle();
        let [hp, atk, def, spa, spd, spe] = self.stats[id].map(i32::from);
        let mut attacks = [0; 17];
        for &n in self.l5(d, set) {
            let m = &d.moves.info[n];
            // Discount charge, recharge, lock-in, recoil and other risky attacks.
            if !m.reliable
                || matches!(
                    n,
                    13 | 19
                        | 37
                        | 38
                        | 63
                        | 76
                        | 80
                        | 91
                        | 130
                        | 136
                        | 143
                        | 152
                        | 192
                        | 200
                        | 253
                        | 264
                        | 276
                        | 307
                        | 308
                        | 315
                        | 338
                        | 344
                        | 354
                )
            {
                continue;
            }
            let offense = if m.physical { atk } else { spa };
            let stab = d.dex[id].types.contains(&m.kind);
            let compound_eyes = self.abilities[id] == [14, 0];
            let hit = if m.accuracy == 0 {
                100
            } else if compound_eyes {
                (m.accuracy as i32 * 13 / 10).min(100)
            } else {
                m.accuracy as i32
            };
            // The HP-dependent nukes are exceptional at full health, not
            // repeatable 150 BP attacks. Penalize misses and tiny PP pools.
            let nominal = if matches!(n, 284 | 323) {
                85
            } else {
                (m.power as i32).min(120)
            };
            let power = nominal * hit * hit / 10000;
            let value =
                (offense * power / 100 + 3 * (m.pp.min(15) as i32)) * if stab { 3 } else { 2 };
            attacks[m.kind] = attacks[m.kind].max(value);
        }
        attacks.sort_unstable();
        let bonus = |a| match a {
            43 => 100,
            10 | 11 | 26 => 80,
            3 | 18 | 22 | 47 => 50,
            54 | 55 => -100,
            _ => 0,
        };
        let [a, b] = self.abilities[id];
        let safety = if b == 0 {
            bonus(a)
        } else {
            bonus(a).min(bonus(b))
        };
        attacks[16]
            + attacks[15] / 2
            + attacks[14] / 4
            + 2 * spe.min(130)
            + hp.min(105)
            + def.min(spd) * 2
            + safety
    }
    fn print(&self, d: &Data, detail: bool) {
        let id = self.middle();
        let s = &d.dex[id];
        let [a, b] = self.abilities[id];
        let set = self.learnset(d);
        let moves = self
            .l5(d, &set)
            .iter()
            .map(|&n| d.moves.info[n].name)
            .collect::<Vec<_>>()
            .join(",");
        let abilities = if b == 0 {
            d.abilities[a].to_string()
        } else {
            format!("{}/{}", d.abilities[a], d.abilities[b])
        };
        println!(
            "seed={} middle={} #{} base={} stats={:?} abilities={} L5={} score={} eligible={}",
            self.seed,
            s.name,
            id,
            s.bst,
            self.stats[id],
            abilities,
            moves,
            self.score(d, &set),
            self.eligible(d)
        );
        if detail {
            println!(
                "ZX draws (left,right,middle): {:?}; PC item #{}; shared starter item #{}",
                self.picks.map(|i| d.dex[i].name),
                self.pc,
                self.held
            );
            println!("calls after tweaks/wild/evo/stats/abilities/starters: {:?}; after item: {} calls / {} LCG steps",self.checkpoints,self.random.calls,self.random.steps);
            println!(
                "learnset: {}",
                s.levels
                    .iter()
                    .zip(set)
                    .map(|(l, n)| format!("{l}:{}", d.moves.info[n].name))
                    .collect::<Vec<_>>()
                    .join(" ")
            );
        }
    }
}
fn search(d: &Data, start: u64, end: u64, limit: usize) -> (Vec<(i32, u64)>, usize) {
    let mut best = Vec::new();
    let mut failed = 0;
    for seed in start..end {
        let Some(roll) = Roll::generate(d, seed) else {
            failed += 1;
            continue;
        };
        let [hp, a, def, spa, spd, spe] = roll.stats[roll.middle()];
        if !roll.eligible(d)
            || hp < 65
            || def.min(spd) < 50
            || spe < 85
            || a.max(spa) < 105
            || !d.dex[roll.middle()].evolutions.is_empty()
        {
            continue;
        }
        let set = roll.learnset(d);
        let entry = (-roll.score(d, &set), seed);
        let pos = best.partition_point(|x| *x < entry);
        if pos < limit {
            best.insert(pos, entry);
            best.truncate(limit);
        }
    }
    (best, failed)
}
const USAGE: &str = "skim-seed inspect SEED | skim-seed search START COUNT [TOP]";
fn run() -> Result<(), &'static str> {
    let args: Vec<_> = std::env::args().skip(1).collect();
    if args.is_empty() || args == ["--help"] {
        println!("{USAGE}");
        return Ok(());
    }
    let number = |i: usize| args.get(i).and_then(|s| s.parse::<u64>().ok()).ok_or(USAGE);
    let start = number(1)?;
    if start >= END {
        return Err("seed must fit in 48 bits");
    }
    let d = Data::load();
    match (args[0].as_str(), args.len()) {
        ("inspect", 2) => Roll::generate(&d, start)
            .ok_or("no evolution candidate")?
            .print(&d, true),
        ("pairs", 6) => pairs::run(&d, start, number(2)?, number(3)?, number(4)?, &args[5])?,
        ("search", 3..=4) => {
            let count = number(2)?;
            let limit = if args.len() == 4 { number(3)? } else { 10 };
            if count == 0 || count > END - start || !(1..=1000).contains(&limit) {
                return Err("require a nonempty 48-bit range and TOP in 1..=1000");
            }
            let (best, failed) = search(&d, start, start + count, limit as usize);
            eprintln!(
                "scanned={count} evolution_failures={failed} shown={}",
                best.len()
            );
            for (_, seed) in best {
                Roll::generate(&d, seed).unwrap().print(&d, false);
            }
        }
        _ => return Err(USAGE),
    }
    Ok(())
}
fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("{e}");
            ExitCode::FAILURE
        }
    }
}
