//! Optional scout, no catch, hurt starter: go to the Center before Rick?
//! All candidates use the identical prefix and the same area mappings. Only
//! a simulated route differs. No reward for dying en route to a free heal.
use super::*;

pub(super) fn detour(t: &Tables, p: &Lead, key: u64, harsh: bool, encounters: u64) -> Option<Lead> {
    let mut q = p.clone();
    let slots = area(t, &mut Dice(key ^ 0xd1709));
    for leg in 0..2 {
        if leg == 1 {
            q.center();
        }
        for idx in 0..encounters {
            let mut g = Dice(key ^ 0x4f218d ^ (leg * 0xc298d31) ^ (idx * 0x57d62e));
            let (group, level) = land(g.get(100));
            let wild = spread(&mut g, slots[group], level);
            let mut mv = Dice(key ^ ((group as u64 + 1) * 0x159342));
            let moves = std::array::from_fn(|_| mv.draw(&t.moves));
            let mut attempt = 0;
            loop {
                if q.hp * 3 < q.actor.stats[0] && q.med {
                    q.med = false;
                    q.hp = (q.hp + 20).min(q.actor.stats[0]);
                } else if g.get(256) < run_chance(q.actor.stats[3], wild.stats[3], attempt) {
                    break;
                } else {
                    attempt += 1;
                }
                reply(t, &mut g, &mut q, wild, moves, harsh);
                if q.hp == 0 {
                    return None;
                }
            }
        }
    }
    Some(q)
}
const BANDS: usize = 2;
const OPTIONS: usize = 4;
const CELLS: usize = BANDS * OPTIONS;
fn one(t: &Tables, key: u64, budget: usize, shift: bool, harsh: bool, stats: &mut [Score; CELLS]) {
    let mut g = Dice(key);
    let s = species(t, &mut g);
    let lvl = 7 + g.get(3);
    let lead = make(t, s, lvl, &mut g, shift);
    if player::crossing::value(player::crossing::features(
        lead.actor,
        &lead.moves,
        &t.chart,
    )) <= 0.
    {
        return;
    }
    let Some(p) = travel(t, lead, key, harsh, true) else {
        return;
    };
    // Catch + deposit includes a Center. The only hurt survivors in this
    // comparison are still on their starter after an optional search.
    if p.hp * 10 >= p.actor.stats[0] * 9 {
        return;
    }
    let band = usize::from(p.hp * 2 >= p.actor.stats[0]);
    let compare = |lead| forest(lead, t, key ^ 0xabc11, budget, true);
    let baseline = compare(p.clone());
    let row = &mut stats[band * OPTIONS..][..OPTIONS];
    row[0].add(baseline, baseline);
    for (encounters, score) in row[1..].iter_mut().enumerate() {
        let post = detour(t, &p, key, harsh, encounters as u64);
        let result = post.map_or_else(ResultRow::default, compare);
        score.add(result, baseline);
    }
}
pub(in crate::school) fn run(t: &Tables, n: u64, budget: usize, offset: u64) -> Result<()> {
    if !(192..=12288).contains(&budget) || offset.checked_add(n * 2).is_none() {
        return Err("invalid recovery probe".into());
    }
    let workers = thread::available_parallelism()
        .map_or(1, |n| n.get())
        .min(144) as u64;
    let time = std::time::Instant::now();
    for shift in [false, true] {
        let mut totals = [[Score::default(); CELLS]; 2];
        thread::scope(|s| {
            let jobs = (0..workers)
                .map(|i| {
                    s.spawn(move || {
                        let mut scores = [[Score::default(); CELLS]; 2];
                        for j in (i..n).step_by(workers as usize) {
                            let key = offset + j + u64::from(shift) * n;
                            for (h, stats) in scores.iter_mut().enumerate() {
                                one(t, key, budget, shift, h != 0, stats);
                            }
                        }
                        scores
                    })
                })
                .collect::<Vec<_>>();
            for job in jobs {
                for (rows, part) in totals.iter_mut().zip(job.join().unwrap()) {
                    for (a, b) in rows.iter_mut().zip(part) {
                        a.merge(b);
                    }
                }
            }
        });
        for (h, stats) in totals.iter().enumerate() {
            for (band, row) in stats.chunks_exact(OPTIONS).enumerate() {
                for (choice, x) in row.iter().enumerate() {
                    assert_eq!(x.total, row[0].total);
                    let delta = f64::from(x.wins) - f64::from(row[0].wins)
                        + 0.15 * (f64::from(x.med) - f64::from(row[0].med));
                    println!(
                        "shift={shift} harsh={h} band={band} route={} n={} Rick={} through={} med={} gains={} losses={} delta={delta:.2}",
                        ["press", "0+0", "1+1", "2+2"][choice],
                        x.total,
                        x.first,
                        x.wins,
                        x.med,
                        x.better,
                        x.worse
                    );
                }
            }
        }
    }
    println!(
        "recovery n={n} per selector, budget={budget} offset={offset} elapsed={:?}",
        time.elapsed()
    );
    Ok(())
}
