//! Paired hypothetical scouting policies. The crossing decision is identical
//! in all arms. No real game or replay occurs here. Every failure counts.
use super::*;

#[derive(Clone, Copy, Default)]
struct Row {
    score: Tally,
    alive: [u64; 2],
    caught: [u64; 2],
}
#[derive(Clone, Copy, Default)]
struct ResultLine {
    caught: bool,
    alive: bool,
    score: u8,
}
impl Row {
    fn add(&mut self, a: ResultLine, b: ResultLine) {
        self.score.add(a.score, b.score);
        for (i, x) in [a, b].into_iter().enumerate() {
            self.alive[i] += u64::from(x.alive);
            self.caught[i] += u64::from(x.caught);
        }
    }
    fn merge(&mut self, b: Self) {
        self.score.merge(b.score);
        for i in 0..2 {
            self.alive[i] += b.alive[i];
            self.caught[i] += b.caught[i];
        }
    }
}
#[derive(Clone, Copy)]
enum Study {
    Catch,
    Stop,
    Extend,
}
fn sample(
    t: &Tables,
    key: u64,
    budget: usize,
    shift: bool,
    study: Study,
    rows: &mut [Row; 2],
) -> bool {
    let mut g = Dice(key);
    let s = species(t, &mut g);
    let l = 7 + g.get(3);
    let p = make(t, s, l, &mut g, shift);
    if player::crossing::value(player::crossing::features(p.actor, &p.moves, &t.chart)) <= 0. {
        return false;
    }
    let travel = |option: &mut Probe| {
        travel_probe(t, p.clone(), key, shift, true, true, option).and_then(|q| {
            if q.hp * 10 < q.actor.stats[0] * 9 {
                recovery::detour(t, &q, key, shift, 1)
            } else {
                Some(q)
            }
        })
    };
    let evaluate = |q: Option<Lead>, caught: bool| ResultLine {
        caught,
        alive: q.is_some(),
        score: q.map_or(0, |q| finish(q, t, key, budget)),
    };
    let mut base = Probe::default();
    let q = travel(&mut base);
    // A comparison can safely skip identical whole trajectories. Eligibility
    // is decided on the common prefix, not by whether capture succeeds.
    // The longer-search rows are disjoint strata decided before the next
    // encounter. Don't condition the comparison on a later catch or death.
    if matches!(study, Study::Extend) {
        if let Some(seen) = base.cap {
            assert!(!base.caught);
            let mut extra = Probe {
                extra: true,
                ..Default::default()
            };
            let late = travel(&mut extra);
            assert_eq!(base.cap, extra.cap);
            rows[usize::from(seen)].add(evaluate(q, false), evaluate(late, extra.caught));
        }
        return true;
    }
    let stopping = matches!(study, Study::Stop);
    let exposed = |probe: Probe| {
        if stopping {
            probe.stops
        } else {
            probe.can_change
        }
    };
    let change = exposed(base);
    if change.iter().any(|&x| x) {
        let old = evaluate(q, base.caught);
        for (i, row) in rows.iter_mut().enumerate() {
            if change[i] {
                let mut option = Probe {
                    earlier: !stopping && i == 0,
                    more_balls: !stopping && i == 1,
                    stop_at_eighty: stopping && i == 0,
                    retreat_hurt: stopping && i == 1,
                    ..Default::default()
                };
                let q = travel(&mut option);
                assert!(exposed(option)[i]);
                row.add(old, evaluate(q, option.caught));
            }
        }
    }
    true
}
pub(in crate::school) fn run(
    t: &Tables,
    n: u64,
    budget: usize,
    offset: u64,
    mode: &str,
) -> Result<()> {
    let shift = mode.ends_with("-shift");
    let study = match mode {
        "catch-smart" | "catch-shift" => Study::Catch,
        "stop-smart" | "stop-shift" => Study::Stop,
        "extend-smart" | "extend-shift" => Study::Extend,
        _ => return Err("unknown scouting study".into()),
    };
    if !(192..=12288).contains(&budget) || offset.checked_add(n).is_none() || n == 0 {
        return Err("invalid paired run".into());
    }
    let workers = thread::available_parallelism()
        .map_or(1, usize::from)
        .min(12);
    let mut rows = [Row::default(); 2];
    let mut scouts = 0;
    let start = std::time::Instant::now();
    thread::scope(|scope| {
        let jobs = (0..workers)
            .map(|i| {
                scope.spawn(move || {
                    let mut local = [Row::default(); 2];
                    let mut k = 0;
                    for id in (i as u64..n).step_by(workers) {
                        k += u64::from(sample(t, offset + id, budget, shift, study, &mut local));
                    }
                    (k, local)
                })
            })
            .collect::<Vec<_>>();
        for job in jobs {
            let (k, local) = job.join().unwrap();
            scouts += k;
            for (x, y) in rows.iter_mut().zip(local) {
                x.merge(y);
            }
        }
    });
    let variants = match study {
        Study::Catch => ["level6-bst515", "eight-balls"],
        Study::Stop => ["eighty-steps", "retreat-below-75"],
        Study::Extend => {
            assert!(rows[0].score.n + rows[1].score.n <= scouts);
            ["320-no-prior-sighting", "320-prior-sighting"]
        }
    };
    for (variant, row) in variants.into_iter().zip(rows) {
        let r = row.score;
        assert!(r.n <= scouts);
        assert_eq!(r.clear[0] + r.gained, r.clear[1] + r.lost);
        println!(
            "synthetic n={n} offset={offset} budget={budget} shift={shift} scouts={scouts} variant={variant} exposed={} caught={:?} survived_travel={:?} first_two={:?} gym={:?} Boulder={:?} gained={} lost={} time={:?}",
            r.n,
            row.caught,
            row.alive,
            r.reach,
            r.gym,
            r.clear,
            r.gained,
            r.lost,
            start.elapsed()
        );
    }
    Ok(())
}
