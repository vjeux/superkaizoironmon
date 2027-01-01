//! Matched historical/current attack plans, *not* a tournament of seeds.
//! Compile the exact pure player module at 493f4fd with the same unmodified
//! Actor, Species and Chart. The bridge receives no hidden scenario fields.
use super::{snorlax_493f4fd as old, *};

pub(super) fn choose(
    history: &mut old::Notes,
    v: &View,
    chart: &crate::rom::Chart,
    potion: bool,
) -> Option<usize> {
    // Same single-Potion version of 493f4fd medicine::medicine. The test
    // world has no status or other bag entries. No Potion in the lab.
    let expected = history
        .previous
        .filter(|(who, l, _, _, _)| usize::from(*who) == v.foe.id && u32::from(*l) == v.level)
        .map_or(0, |x| {
            u32::from(x.4).saturating_sub(v.hp).max(history.incoming)
        });
    if potion
        && !v.lab
        && crate::medicine::choose(&[13], v.mine.stats[0], v.hp, 0, expected, v.pixels).is_some()
    {
        history.previous = None;
        return Some(4);
    }
    let b = old::View {
        mine: v.mine,
        hp: v.hp,
        moves: v.moves.clone(),
        pp: v.pp,
        foe: v.foe.clone(),
        level: v.level,
        pixels: v.pixels,
        lab: v.lab,
        disabled: v.disabled,
        last_forbidden: v.last_forbidden,
        long_window: v.long_window,
    };
    history.decide(&b, chart)
}
fn pair(t: &Tables, key: u64, shift: bool, budget: usize, results: &mut [Score; 6], shared: bool) {
    for band in 0..3 {
        let mut g = Dice(key ^ ((band as u64 + 1) * 0x9714ab));
        let mut s = g.draw(&t.species);
        while !s.eligible() || band == 2 && bst(s) < 420 {
            s = g.draw(&t.species);
        }
        let lvl = match band {
            0 => 5,
            1 => 7 + g.get(3),
            _ => 18 + g.get(3),
        };
        let mut lead = Lead::new(&mut g, t, s, lvl);
        lead.shift = shift;
        lead.smart_bench = true;
        lead.smart_plan = band == 1;
        lead.setup = band != 2;
        lead.med = band != 0;
        lead.spend_probe = true;
        lead.gym_value = band == 2;
        // Set the same stop, fixed parties and dice for both policies. No
        // survivor selection or dropping poor starts from the denominator.
        let eval = |mut p: Lead| match band {
            0 => {
                let ok = p.block(t, &[8], key ^ 0x62318, budget.min(6144), false);
                ResultRow {
                    survived: ok,
                    first: ok,
                    med: false,
                }
            }
            1 => forest(p, t, key ^ 0x522a3, budget, true),
            _ => {
                let ok = p.block(t, GYM, key ^ 0x8bb22, budget, false);
                ResultRow {
                    survived: ok,
                    med: p.med,
                    first: p.past_camper,
                }
            }
        };
        lead.snorlax = !shared;
        let base = eval(lead.clone());
        lead.snorlax = false;
        lead.share_hits = shared;
        let tree = eval(lead);
        results[band * 2].add(base, base);
        results[band * 2 + 1].add(tree, base);
    }
}
pub(in crate::school) fn run(
    t: &Tables,
    n: u64,
    budget: usize,
    offset: u64,
    shift: bool,
    shared: bool,
) -> Result<()> {
    if !(192..=12288).contains(&budget) || offset.checked_add(n).is_none() {
        return Err("bad comparison dimensions".into());
    }
    let workers = thread::available_parallelism()
        .map_or(1, |x| x.get())
        .min(if shared { 24 } else { 76 }) as u64;
    let now = std::time::Instant::now();
    let mut totals = [Score::default(); 6];
    thread::scope(|scope| {
        let jobs = (0..workers)
            .map(|k| {
                scope.spawn(move || {
                    let mut part = [Score::default(); 6];
                    for i in (k..n).step_by(workers as usize) {
                        pair(t, offset + i, shift, budget, &mut part, shared);
                    }
                    part
                })
            })
            .collect::<Vec<_>>();
        for job in jobs {
            for (a, b) in totals.iter_mut().zip(job.join().unwrap()) {
                a.merge(b);
            }
        }
    });
    let names = if shared {
        ["independent", "shared-hit"]
    } else {
        ["493f4fd", "current"]
    };
    println!(
        "{} vs {}, n={n} per band, budget={budget}, offset={offset} shift={shift}, elapsed={:?}",
        names[0],
        names[1],
        now.elapsed()
    );
    for (i, r) in totals.iter().enumerate() {
        assert_eq!(u64::from(r.total), n);
        println!(
            "{} {} first={} through={} with-potion={} gains={} losses={}",
            ["lab", "forest", "gym"][i / 2],
            names[i % 2],
            r.first,
            r.wins,
            r.med,
            r.better,
            r.worse
        );
    }
    Ok(())
}
