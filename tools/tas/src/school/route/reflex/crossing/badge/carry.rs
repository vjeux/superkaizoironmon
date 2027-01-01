//! Compare either HP carry or an expanded opponent move-set distribution.
//! Never change both knobs together. The control forecast defines the bands.
//! These worlds start at the keep/scout menu, not at a selected lucky KO.
//! Both arms get the same travel outcome, starter, opposing teams and dice.
use super::*;

#[derive(Default)]
struct Study {
    badge: Tally,
    bands: [Tally; 3],
    reached: u64,
    changed: u64,
    first: [u64; 2],
    potion: [u64; 2],
}
impl Study {
    fn merge(&mut self, s: Self) {
        self.badge.merge(s.badge);
        for (r, other) in self.bands.iter_mut().zip(s.bands) {
            r.merge(other);
        }
        self.reached += s.reached;
        self.changed += s.changed;
        for i in 0..2 {
            self.first[i] += s.first[i];
            self.potion[i] += s.potion[i];
        }
    }
}
fn opening(mut p: Lead, t: &Tables, key: u64, budget: usize, probe: bool) -> (Lead, u8) {
    p.forest_trace = Some(Vec::new());
    p.forest_probe = probe;
    p.spend_probe = true;
    p.share_hits = true;
    let f = key ^ 0xabc11;
    if !p.block(t, RICK, f ^ 0x994a, budget, true) {
        return (p, 0);
    }
    if p.hp * 10 < p.actor.stats[0] * 9 {
        p.center();
    }
    let won = p.block(t, DOUG, f ^ 0x7087, budget, true);
    (p, if won { 2 } else { 1 })
}
fn pair(t: &Tables, key: u64, budget: usize, shift: bool, sets: bool, out: &mut Study) {
    let mut g = Dice(key);
    let s = species(t, &mut g);
    let l = 7 + g.get(3);
    let p = make(t, s, l, &mut g, shift);
    let gain = player::crossing::value(player::crossing::features(p.actor, &p.moves, &t.chart));
    let start = if gain > 0. {
        travel_model(t, p, key, shift, true, true).and_then(|q| {
            if q.hp * 10 < q.actor.stats[0] * 9 {
                recovery::detour(t, &q, key, shift, 1)
            } else {
                Some(q)
            }
        })
    } else {
        Some(p)
    };
    let Some(p) = start else {
        out.badge.add(0, 0);
        return;
    };
    out.reached += 1;
    let (mut a, x) = opening(p.clone(), t, key, budget, false);
    let band = match a.first_forecast {
        None => 0,
        Some(false) => 1,
        Some(true) => 2,
    };
    let mut challenger = p;
    challenger.forest_sets = sets;
    let (mut b, y) = opening(challenger, t, key, budget, !sets);
    let changed = a.forest_trace != b.forest_trace;
    out.changed += u64::from(changed);
    let mut outcome = [0; 2];
    for (i, (q, wins)) in [(&mut a, x), (&mut b, y)].into_iter().enumerate() {
        out.first[i] += u64::from(wins > 0);
        if wins < 2 {
            continue;
        }
        out.potion[i] += u64::from(q.med);
        // Clear all experiment state before the third trainer. Carry only
        // consequences of public actions. An exact same suffix can be shared.
        q.forest_probe = false;
        q.forest_sets = false;
        q.first_forecast = None;
        q.forest_trace = None;
        outcome[i] = if i == 1 && !changed {
            outcome[0]
        } else {
            after_two(q.clone(), t, key, budget)
        };
    }
    if !changed {
        assert_eq!((x, a.hp, a.pp, a.med), (y, b.hp, b.pp, b.med));
    }
    out.badge.add(outcome[0], outcome[1]);
    out.bands[band].add(outcome[0], outcome[1]);
}
pub(in crate::school) fn run(
    t: &Tables,
    n: u64,
    budget: usize,
    offset: u64,
    shift: bool,
    sets: bool,
) -> Result<()> {
    if !(192..=12288).contains(&budget) || offset.checked_add(n).is_none() {
        return Err("invalid paired range".into());
    }
    let workers = thread::available_parallelism()
        .map_or(1, usize::from)
        .min(16);
    let time = std::time::Instant::now();
    let mut study = Study::default();
    thread::scope(|scope| {
        let jobs = (0..workers)
            .map(|i| {
                scope.spawn(move || {
                    let mut s = Study::default();
                    for id in (i as u64..n).step_by(workers) {
                        pair(t, offset + id, budget, shift, sets, &mut s);
                    }
                    s
                })
            })
            .collect::<Vec<_>>();
        for j in jobs {
            study.merge(j.join().unwrap());
        }
    });
    let r = study.badge;
    let mut subtotal = Tally::default();
    for (label, b) in ["fewer-than-two", "below-80", "at-least-80"]
        .into_iter()
        .zip(study.bands)
    {
        println!(
            "sets={sets} control-band={label} n={} two={:?} gym={:?} Boulder={:?} gained={} lost={}",
            b.n, b.reach, b.gym, b.clear, b.gained, b.lost
        );
        subtotal.merge(b);
    }
    assert_eq!(subtotal.n, study.reached);
    assert_eq!(
        (
            subtotal.reach,
            subtotal.gym,
            subtotal.clear,
            subtotal.gained,
            subtotal.lost
        ),
        (r.reach, r.gym, r.clear, r.gained, r.lost)
    );
    assert_eq!(r.n, n);
    assert_eq!(r.clear[0] + r.gained, r.clear[1] + r.lost);
    assert!(r.gained + r.lost <= study.changed && study.changed <= study.reached);
    println!(
        "synthetic offset={offset} samples={n} budget={budget} shift={shift} arrived={} changed={} first={:?} first_two={:?} two_with_potion={:?} gym={:?} Boulder={:?} gained={} lost={} time={:?}",
        study.reached,
        study.changed,
        study.first,
        r.reach,
        study.potion,
        r.gym,
        r.clear,
        r.gained,
        r.lost,
        time.elapsed()
    );
    Ok(())
}
