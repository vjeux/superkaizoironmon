//! Fit the marginal value of current HP and carrying one Potion into the
//! *next* encounter. Not a model of the opponent already on screen. Synthetic
//! continuations are paired within every start; no live games or prior tapes.
use super::{Dice, GYM, Lead, Tables, bst, thread};
use crate::Result;

const BANDS: usize = 5;
const LEFT: usize = 7;
const CELLS: usize = LEFT * 2 * BANDS;

fn prepare(t: &Tables, key: u64) -> Lead {
    let mut g = Dice(key);
    let mut s = g.draw(&t.species);
    while !s.eligible() || bst(s) < 420 {
        s = g.draw(&t.species);
    }
    let level = 18 + g.get(3);
    let mut lead = Lead::new(&mut g, t, s, level);
    lead.smart_bench = true;
    lead.shift = g.get(2) != 0;
    lead
}
fn sample(t: &Tables, key: u64, budget: usize, tally: &mut [u32; CELLS]) {
    let mut lead = prepare(t, key);
    for start in 1..GYM.len() {
        // Identical level schedule to block_from, including the camper.
        if start % 2 == 0 {
            lead.grow(1);
        }
        let left = GYM.len() - start;
        for med in 0..=1 {
            for band in 0..BANDS {
                let mut p = lead.clone();
                p.hp = (p.actor.stats[0] * band as u32 / 4).max(1);
                p.med = med != 0;
                let won = p.block_from(t, GYM, key ^ 0xbce59b, budget, false, start);
                tally[((left - 1) * 2 + med) * BANDS + band] += u32::from(won);
            }
        }
    }
}
pub(in crate::school) fn fit(t: &Tables, n: u64, budget: usize, offset: u64) -> Result<()> {
    if !(192..=12288).contains(&budget) || offset.checked_add(n).is_none() {
        return Err("invalid gym continuation range".into());
    }
    let workers = thread::available_parallelism()
        .map_or(1, |v| v.get())
        .min(144) as u64;
    let start = std::time::Instant::now();
    let mut totals = [0u32; CELLS];
    thread::scope(|scope| {
        let jobs = (0..workers)
            .map(|i| {
                scope.spawn(move || {
                    let mut tally = [0u32; CELLS];
                    for at in (i..n).step_by(workers as usize) {
                        sample(t, offset + at, budget, &mut tally);
                    }
                    tally
                })
            })
            .collect::<Vec<_>>();
        for job in jobs {
            for (a, b) in totals.iter_mut().zip(job.join().unwrap()) {
                *a += b;
            }
        }
    });
    println!(
        "Pewter continuation n={n} pairs per cell budget={budget} offset={offset} workers={workers} elapsed={:?}",
        start.elapsed()
    );
    println!("health: 1 HP, 25%, 50%, 75%, 100%; each row without then with one Potion");
    for (j, block) in totals.chunks_exact(2 * BANDS).enumerate() {
        let norm = *block.iter().max().unwrap();
        if norm == 0 {
            return Err("no synthetic clears, insufficient support".into());
        }
        let relative = block
            .iter()
            .map(|&x| ((u64::from(x) * 10000 + u64::from(norm) / 2) / u64::from(norm)) as u32)
            .collect::<Vec<_>>();
        println!("left={} counts={block:?} relative={relative:?}", j + 1);
    }
    Ok(())
}
