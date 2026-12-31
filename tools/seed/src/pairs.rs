//! Seeded-world planning, not battle RNG. Rank a reliable opener and the
//! strongest legal potential second runner together, before knowing Safari slots.
use super::*;
fn quality(d: &Data, r: &Roll, id: usize, start: bool) -> i32 {
    let [hp, atk, def, spa, spd, spe] = r.stats[id].map(i32::from);
    let [a, b] = r.abilities[id];
    let s = &d.dex[id];
    if !s.evolutions.is_empty()
        || s.bst >= 599
        || legendary(id)
        || r.stats[id].iter().sum::<u16>() >= 599
        || [a, b]
            .iter()
            .any(|&v| matches!(v, 4 | 25 | 37 | 54 | 74 | 75))
    {
        return 0;
    }
    if start {
        if spe < 87 || hp < 48 || def.min(spd) < 25 || atk.max(spa) < 107 {
            return 0;
        }
    } else if spe < 105 || spa < 130 || hp < 30 || def.min(spd) < 18 {
        return 0;
    }
    let mut rand = r.random.clone();
    d.moves.balance(&mut rand);
    let list = d.moves.learn(&mut rand, &d.dex, &r.stats, id);
    let mut vals = [0; 17];
    let mut now = [0; 17];
    let mut bp = 0;
    let first = if start { 5 } else { 40 };
    let left = s
        .levels
        .partition_point(|&l| l <= first)
        .saturating_sub(if start { 4 } else { 5 });
    for (&lv, &mid) in s.levels.iter().zip(&list).skip(left) {
        let m = &d.moves.info[mid];
        if lv > if start { 24 } else { 74 }
            || m.kind >= 17
            || !m.reliable && mid != 216
            || matches!(
                mid,
                13 | 19
                    | 26
                    | 36
                    | 37
                    | 38
                    | 63
                    | 66
                    | 76
                    | 80
                    | 91
                    | 130
                    | 136
                    | 143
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
        let mut pow = match mid {
            216 => {
                if start {
                    48
                } else {
                    89
                }
            }
            284 | 323 => 123,
            _ => m.power as i32,
        };
        let acc = if m.accuracy == 0 {
            100
        } else {
            m.accuracy as i32
        };
        if mid == 202 {
            pow += 34
        }
        let mut val = pow * if m.physical { atk } else { spa } / 100;
        if s.types.contains(&m.kind) {
            val = val * 3 / 2
        }
        if (a == 70 || b == 70) && m.kind == 5 || (a == 2 || b == 2) && m.kind == 4 {
            val = val * 3 / 2
        }
        if a == 55 && m.physical {
            val = val * 4 / 5
        }
        if a != 14 || b != 0 {
            val = val * acc * acc / 10000
        }
        val += m.pp.min(20) as i32;
        if lv <= first {
            now[m.kind] = now[m.kind].max(val)
        }
        vals[m.kind] = vals[m.kind].max(val);
        if val >= 80 {
            bp += m.pp.min(15) as i32
        }
    }
    vals.sort_unstable();
    now.sort_unstable();
    if now[16] < 110 || vals[16] < 145 || (start && (now[15] < 55 && vals[15] < 75 || bp < 19)) {
        return 0;
    }
    let bulk = (hp.min(130) + def.min(spd).min(80) * 2 + (def + spd).min(170) / 2) / 2;
    let ability = match a {
        43 | 22 | 11 | 10 | 26 | 47 | 3 | 30 | 14 => 35,
        29 | 73 | 5 | 15 | 18 | 52 => 15,
        _ => 0,
    };
    (if start {
        now[16]
            + now[15] / 2
            + vals[16] / 2
            + vals[15] / 3
            + vals[14] / 5
            + spe.min(124) * 2
            + bulk
            + bp.min(40)
    } else {
        vals[16] * 2
            + vals[15]
            + vals[14] / 2
            + now[16] / 2
            + spe.min(160) * 2
            + bulk
            + bp.min(40) * 2
    }) + ability
}
/// Randomized base stats are irrelevant to most worlds. Track where each
/// starts, but only materialize the middle one until the primary filter passes.
/// A rounded contribution can't exceed 235 if even the numerator's upper
/// bound divided by the denominator's lower bound gives less than 235.
fn opener_stats(d: &Data, seed: u64) -> Option<(usize, Stats)> {
    let mut r = Random::new(seed);
    item(&mut r, true);
    r.index(221);
    wild_items(&mut r, d);
    d.pools.consume(&mut r)?;
    let mut at = std::array::from_fn::<_, { N + 1 }, _>(|_| Random::new(0));
    for (i, s) in d.dex.iter().enumerate().skip(1) {
        at[i] = r.clone();
        if i == SHEDINJA {
            roll_stats(&mut r, s.bst, true);
            continue;
        }
        let w = r.coarse_six();
        let sum = w.iter().sum::<u32>();
        let mx = w.into_iter().max().unwrap();
        if u64::from(mx + 1) * u64::from(s.bst - 70) >= 235 * u64::from(sum) {
            r = at[i].clone();
            roll_stats(&mut r, s.bst, false);
        }
    }
    for i in 1..=N {
        if i != SHEDINJA {
            let a = ability(&mut r, 0);
            if r.fraction() < 0.5 {
                ability(&mut r, a);
            }
        }
    }
    let id = starters(&mut r)[MIDDLE];
    Some((id, roll_stats(&mut at[id], d.dex[id].bst, id == SHEDINJA)))
}
#[test]
fn lazy_matches_reference() {
    let d = Data::load();
    for seed in (0..1024).chain([266107, 293974466, 930000000, END - 1]) {
        let a = Roll::generate(&d, seed).map(|r| (r.middle(), r.stats[r.middle()]));
        assert_eq!(a, opener_stats(&d, seed), "seed {seed}")
    }
}
fn one(d: &Data, seed: u64) -> Option<(i32, u64, usize, i32, i32)> {
    let (first, [hp, _, def, spa, spd, spe]) = opener_stats(d, seed)?;
    if spa < 128
        || spe < 99
        || def.min(spd) < 40
        || hp < 48
        || legendary(first)
        || !d.dex[first].evolutions.is_empty()
    {
        return None;
    }
    let r = Roll::generate(d, seed)?;
    let lead = r.middle();
    let opener = quality(d, &r, lead, true);
    if opener < 705
        || r.stats[lead][3] < 128
        || r.stats[lead][5] < 99
        || r.stats[lead][2].min(r.stats[lead][4]) < 40
    {
        return None;
    }
    let (finisher, mid) = (1..=N)
        .filter(|&i| i != lead)
        .map(|i| (quality(d, &r, i, false), i))
        .max()?;
    if finisher < 845 {
        return None;
    }
    Some((-(opener * 2 + finisher), seed, mid, opener, finisher))
}
pub fn run(
    d: &Data,
    start: u64,
    n: u64,
    jobs: u64,
    limit: u64,
    dir: &str,
) -> Result<(), &'static str> {
    use std::io::Write;
    use std::path::Path;
    let dir = Path::new(dir);
    if n == 0
        || !(1..=176).contains(&jobs)
        || n > (END - start) / jobs
        || !(1..=10000).contains(&limit)
    {
        return Err("invalid pairs shards");
    }
    std::fs::create_dir(dir).map_err(|_| "new output directory required")?;
    let mut all = std::thread::scope(|scope| {
        let handles = (0..jobs)
            .map(|j| {
                scope.spawn(move || {
                    let begin = start + j * n;
                    let mut results = (begin..begin + n)
                        .filter_map(|s| one(d, s))
                        .collect::<Vec<_>>();
                    results.sort_unstable();
                    let mut file =
                        std::fs::File::create_new(dir.join(format!("shard-{j:03}.tsv"))).unwrap();
                    for (v, seed, m, e, l) in &results {
                        writeln!(file, "{}\t{seed}\t{m}\t{e}\t{l}", -v).unwrap()
                    }
                    results
                })
            })
            .collect::<Vec<_>>();
        handles
            .into_iter()
            .flat_map(|h| h.join().unwrap())
            .collect::<Vec<_>>()
    });
    all.sort_unstable();
    println!("{} worlds screened, {} pairs", n * jobs, all.len());
    let mut file = std::fs::File::create_new(dir.join("pairs.tsv")).unwrap();
    for (i, (v, seed, m, e, l)) in all.iter().take(limit as usize).enumerate() {
        writeln!(file, "{}\t{seed}\t{m}\t{e}\t{l}", -v).unwrap();
        if i < 5 {
            println!("seed={seed} opener={e} target={} {l}", d.dex[*m].name)
        }
    }
    Ok(())
}
