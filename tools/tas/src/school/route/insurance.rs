//! Matched opportunity-cost test. Only simulate different final move sets;
//! applicants with exactly equal sets have exactly zero paired difference.
//! Never tell a learner whether the ordinary or forced match will be played.
use super::*;
use player::insurance::choose;
const LEVELS: &[u32] = &[30, 33, 32, 33, 35, 36];
#[derive(Default, Copy, Clone)]
struct Scorecard {
    n: u64,
    changed: u64,
    gain: [u64; 2],
    loss: [u64; 2],
    clear: [[u64; 2]; 2],
}
impl Scorecard {
    fn merge(&mut self, b: Self) {
        self.n += b.n;
        self.changed += b.changed;
        for i in 0..2 {
            self.gain[i] += b.gain[i];
            self.loss[i] += b.loss[i];
            for j in 0..2 {
                self.clear[i][j] += b.clear[i][j];
            }
        }
    }
}
fn play<const PER_MILLE: u64>(
    t: &Tables,
    key: u64,
    shift: bool,
    budget: usize,
    tot: &mut Scorecard,
) {
    let mut g = Dice(key);
    let mut s = g.draw(&t.species);
    while !s.eligible() || bst(s) < 430 {
        s = g.draw(&t.species);
    }
    let level = 40 + g.get(9);
    let mut p = Lead::new(&mut g, t, s, level);
    p.smart_bench = true;
    p.shift = shift;
    p.spend_probe = true;
    p.share_hits = true;
    p.gauntlet = true;
    p.med = g.get(2) == 0;
    let mut arms = [p.clone(), p];
    for _ in 0..4 {
        let m = g.draw(&t.moves);
        for (i, arm) in arms.iter_mut().enumerate() {
            if arm.moves.iter().any(|other| other.id == m.id) {
                continue;
            }
            let learner = if i == 0 {
                player::fixed_lesson
            } else {
                choose::<PER_MILLE>
            };
            if let Some(slot) = learner(arm.actor, &arm.moves, m, &t.chart) {
                arm.moves[slot] = m.clone();
            }
        }
    }
    tot.n += 1;
    if arms[0].moves.each_ref().map(|m| m.id) == arms[1].moves.each_ref().map(|m| m.id) {
        return;
    }
    tot.changed += 1;
    let which = g.get(LEVELS.len() as u32) as usize;
    for case in 0..2 {
        let wins = arms.each_ref().map(|base| {
            let mut q = base.clone();
            q.center();
            q.guard_opponent = (case == 1).then_some(which);
            q.block(t, LEVELS, key ^ 0x1005ab, budget, false)
        });
        for (i, w) in wins.iter().enumerate() {
            tot.clear[case][i] += u64::from(*w);
        }
        tot.gain[case] += u64::from(wins == [false, true]);
        tot.loss[case] += u64::from(wins == [true, false]);
    }
}
fn check_menu<const PER_MILLE: u64>(t: &Tables) -> Result<()> {
    let me = Actor {
        stats: [121, 36, 41, 95, 85, 123],
        types: [13, 13],
        ability: 27,
        level: 36,
    };
    let set = [93, 58, 247, 85].map(|id| t.public[id - 1].clone());
    let new = &t.public[302 - 1];
    if set[2].name != "SHADOW BALL"
        || new.name != "NEEDLE ARM"
        || player::fixed_lesson(me, &set, new, &t.chart) != Some(2)
    {
        return Err("stock lesson did not reproduce the public replacement".into());
    }
    let scores = [None, Some(0), Some(1), Some(2), Some(3)].map(|slot| {
        let mut q = set.each_ref();
        if let Some(i) = slot {
            q[i] = new;
        }
        player::loadout(q, me, &t.chart)
    });
    println!(
        "L36 public lesson illustration (decline, replace 1..4): {scores:?}, baseline replace3, candidate slot={:?}",
        choose::<PER_MILLE>(me, &set, new, &t.chart).map(|i| i + 1)
    );
    if choose::<PER_MILLE>(me, &set, new, &t.chart) != Some(0) {
        return Err("expected direct coverage to survive the near tie".into());
    }
    Ok(())
}
pub(in crate::school) fn run<const PER_MILLE: u64>(
    t: &Tables,
    n: u64,
    budget: usize,
    offset: u64,
    shift: bool,
) -> Result<()> {
    if !(192..=12288).contains(&budget) || offset.checked_add(n).is_none() {
        return Err("invalid insurance window".into());
    }
    check_menu::<PER_MILLE>(t)?;
    let start = std::time::Instant::now();
    let threads = thread::available_parallelism()
        .map_or(1, usize::from)
        .min(16);
    let mut totals = Scorecard::default();
    thread::scope(|scope| {
        let jobs = (0..threads)
            .map(|i| {
                scope.spawn(move || {
                    let mut x = Scorecard::default();
                    for k in (i as u64..n).step_by(threads) {
                        play::<PER_MILLE>(t, k + offset, shift, budget, &mut x);
                    }
                    x
                })
            })
            .collect::<Vec<_>>();
        for job in jobs {
            totals.merge(job.join().unwrap());
        }
    });
    assert_eq!(totals.n, n);
    println!(
        "synthetic lessons n={n} offset={offset} budget={budget} shift={shift} different_sets={} elapsed={:?}",
        totals.changed,
        start.elapsed()
    );
    for (i, name) in ["ordinary", "one-guard"].iter().enumerate() {
        let [a, b] = totals.clear[i];
        let gain = totals.gain[i];
        let loss = totals.loss[i];
        assert_eq!(a + gain, b + loss);
        assert!(a.max(b) <= totals.changed);
        println!("{name} among changed sets: clear {a} -> {b} gained={gain} lost={loss}");
    }
    Ok(())
}
