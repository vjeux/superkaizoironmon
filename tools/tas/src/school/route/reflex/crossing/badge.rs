//! Does the sign of crossing-v1 agree with survival through Pewter?
//! Only near-cutoff starters can change arms. All other starts would
//! cancel exactly in a paired difference; do not simulate them twice.
use super::*;
pub(in crate::school) mod carry;
pub(in crate::school) mod catch;
const REST: &[&[u32]] = &[&[11, 12], &[11, 11, 11], &[14]];
#[derive(Clone, Copy, Default)]
struct Tally {
    n: u64,
    reach: [u64; 2],
    gym: [u64; 2],
    clear: [u64; 2],
    gained: u64,
    lost: u64,
}
impl Tally {
    fn add(&mut self, old: u8, new: u8) {
        self.n += 1;
        for (i, r) in [old, new].into_iter().enumerate() {
            self.reach[i] += u64::from(r >= 1);
            self.gym[i] += u64::from(r >= 2);
            self.clear[i] += u64::from(r == 3);
        }
        self.gained += u64::from(old < 3 && new == 3);
        self.lost += u64::from(old == 3 && new < 3);
    }
    fn merge(&mut self, v: Self) {
        self.n += v.n;
        self.gained += v.gained;
        self.lost += v.lost;
        for i in 0..2 {
            self.reach[i] += v.reach[i];
            self.gym[i] += v.gym[i];
            self.clear[i] += v.clear[i];
        }
    }
}
fn finish(mut p: Lead, t: &Tables, key: u64, budget: usize) -> u8 {
    p.spend_probe = true;
    p.share_hits = true;
    let f = key ^ 0xabc11;
    if !p.block(t, RICK, f ^ 0x994a, budget, true) {
        return 0;
    }
    if p.hp * 10 < p.actor.stats[0] * 9 {
        p.center();
    }
    if !p.block(t, DOUG, f ^ 0x7087, budget, true) {
        return 0;
    }
    after_two(p, t, key, budget)
}
fn after_two(mut p: Lead, t: &Tables, key: u64, budget: usize) -> u8 {
    p.smart_plan = false;
    // Approximate remaining trainer blocks and XP. Same draws in both
    // arms, independent of how many choices any previous trainer took.
    for (i, levels) in REST.iter().enumerate() {
        p.center();
        if !p.block(t, levels, key ^ ((i as u64 + 1) * 0x1787a3), budget, false) {
            return 1;
        }
        p.grow(1);
    }
    p.center();
    p.setup = false;
    if !p.block(t, RIVAL, key ^ 0xc25f, budget, false) {
        return 1;
    }
    p.grow(1);
    p.center();
    p.gym_value = true;
    if p.block(t, GYM, key ^ 0x5a81, budget, false) {
        3
    } else {
        2
    }
}
fn pair(t: &Tables, key: u64, budget: usize, shift: bool, matched: bool, rows: &mut [Tally; 2]) {
    let mut g = Dice(key);
    let s = species(t, &mut g);
    let l = 7 + g.get(3);
    let p = make(t, s, l, &mut g, shift);
    let gain = player::crossing::value(player::crossing::features(p.actor, &p.moves, &t.chart));
    if gain.abs() > 0.04 {
        return;
    }
    let scout = travel_model(t, p.clone(), key, shift, true, matched)
        .and_then(|q| {
            if q.hp * 10 < q.actor.stats[0] * 9 {
                recovery::detour(t, &q, key, shift, 1)
            } else {
                Some(q)
            }
        })
        .map_or(0, |q| finish(q, t, key, budget));
    let keep = finish(p, t, key, budget);
    if gain > 0. {
        rows[0].add(scout, keep);
    } else {
        rows[1].add(keep, scout);
    }
}
pub(in crate::school) fn run(
    t: &Tables,
    n: u64,
    budget: usize,
    offset: u64,
    shift: bool,
    matched: bool,
) -> Result<()> {
    if !(192..=12288).contains(&budget) || offset.checked_add(n).is_none() {
        return Err("bad comparison window".into());
    }
    let workers = thread::available_parallelism()
        .map_or(1, usize::from)
        .min(16);
    let mut rows = [Tally::default(); 2];
    let start = std::time::Instant::now();
    thread::scope(|s| {
        let jobs = (0..workers)
            .map(|k| {
                s.spawn(move || {
                    let mut totals = [Tally::default(); 2];
                    for i in (k as u64..n).step_by(workers) {
                        pair(t, offset + i, budget, shift, matched, &mut totals);
                    }
                    totals
                })
            })
            .collect::<Vec<_>>();
        for job in jobs {
            for (r, v) in rows.iter_mut().zip(job.join().unwrap()) {
                r.merge(v);
            }
        }
    });
    for (row, variant) in rows.iter().zip(["keep-more", "scout-more"]) {
        assert_eq!(row.clear[0] + row.gained, row.clear[1] + row.lost);
        println!(
            "synthetic offset={offset} samples={n} shift={shift} matched={matched} budget={budget} variant={variant} changed={} first_two={:?} gym={:?} Boulder={:?} gained={} lost={} elapsed={:?}",
            row.n,
            row.reach,
            row.gym,
            row.clear,
            row.gained,
            row.lost,
            start.elapsed()
        );
    }
    Ok(())
}
#[test]
fn lost_on_travel_is_not_omitted() {
    let mut v = Tally::default();
    v.add(3, 0);
    v.add(0, 1);
    v.add(2, 3);
    v.add(1, 2);
    assert_eq!((v.n, v.gained, v.lost), (4, 1, 1));
    assert_eq!(v.reach, [3, 3]);
    assert_eq!(v.gym, [2, 2]);
    assert_eq!(v.clear, [1, 1]);
}
