//! Counterfactual resource decisions in synthetic long blocks. Cases are
//! drawn only from stock lookup tables. Nothing is loaded from past runs.
use super::*;
// Fixed opponent levels, not identities or attacks. The poster guard plus
// five indoor battles. The trial ends after the sixth foe of the boss.
const HIDEOUT: &[&[u32]] = &[
    &[30, 30],
    &[26; 5],
    &[32, 32],
    &[35; 3],
    &[35; 3],
    &[38, 44, 36, 36, 36, 36],
];
#[derive(Copy, Clone, Default)]
struct Run {
    reached: bool,
    clear: bool,
    potion: bool,
    best_pp: u32,
    hp: u32,
}
fn block(mut p: Lead, t: &Tables, key: u64, budget: usize, slot: usize) -> Run {
    let mut row = Run::default();
    for (i, levels) in HIDEOUT.iter().enumerate() {
        if i == HIDEOUT.len() - 1 {
            row.reached = true;
            row.best_pp = p.pp[slot];
            row.hp = p.hp;
        }
        if !p.block(t, levels, key ^ ((i as u64 + 1) * 0xb78ab7), budget, false) {
            return row;
        }
        if matches!(i, 1 | 4) {
            p.grow(1);
        }
    }
    row.clear = true;
    row.potion = p.med;
    row
}
#[derive(Copy, Clone, Default)]
struct Pair {
    n: u64,
    reached: [u64; 2],
    clear: [u64; 2],
    potion: [u64; 2],
    hp: [u64; 2],
    pp: [u64; 2],
    both: u64,
    gain: u64,
    loss: u64,
}
impl Pair {
    fn add(&mut self, v: [Run; 2]) {
        self.n += 1;
        let both = v[0].reached && v[1].reached;
        self.both += u64::from(both);
        for (i, x) in v.iter().enumerate() {
            self.reached[i] += u64::from(x.reached);
            self.clear[i] += u64::from(x.clear);
            self.potion[i] += u64::from(x.potion);
            if both {
                self.hp[i] += u64::from(x.hp);
                self.pp[i] += u64::from(x.best_pp);
            }
        }
        self.gain += u64::from(v[1].clear && !v[0].clear);
        self.loss += u64::from(!v[1].clear && v[0].clear);
    }
    fn merge(&mut self, x: Self) {
        self.n += x.n;
        self.both += x.both;
        self.gain += x.gain;
        self.loss += x.loss;
        for i in 0..2 {
            self.reached[i] += x.reached[i];
            self.clear[i] += x.clear[i];
            self.potion[i] += x.potion[i];
            self.hp[i] += x.hp[i];
            self.pp[i] += x.pp[i];
        }
    }
}
fn pair(t: &Tables, key: u64, budget: usize, shift: bool) -> [Run; 2] {
    let mut g = Dice(key);
    let mut s = g.draw(&t.species);
    while !s.eligible() || bst(s) < 430 {
        s = g.draw(&t.species);
    }
    let mut p = Lead::new(&mut g, t, s, 51);
    p.smart_bench = true;
    p.shift = shift;
    p.spend_probe = true;
    p.med = g.get(2) == 0;
    p.share_hits = true;
    p.gauntlet = true;
    // Pick a balanced four-attack loadout from eight offers using only
    // the runner's public strengths. Same offer tape for both arms.
    for _ in 0..4 {
        let offer = g.draw(&t.moves);
        if p.moves.iter().any(|m| m.id == offer.id) {
            continue;
        }
        if let Some(i) = player::fixed_lesson(p.actor, &p.moves, offer, &t.chart) {
            p.moves[i] = offer.clone();
        }
    }
    p.center();
    let slot = (0..4)
        .max_by_key(|&i| {
            let m = &p.moves[i];
            u32::from(m.power)
                * p.actor.stats[if m.kind <= 8 { 1 } else { 4 }]
                * if p.actor.types.contains(&m.kind) {
                    3
                } else {
                    2
                }
        })
        .unwrap();
    let base = block(p.clone(), t, key, budget, slot);
    p.price_pp = true;
    [base, block(p, t, key, budget, slot)]
}
pub(in crate::school) fn run(
    t: &Tables,
    n: u64,
    budget: usize,
    offset: u64,
    shift: bool,
) -> Result<()> {
    if !(192..=12288).contains(&budget) || offset.checked_add(n).is_none() {
        return Err("invalid PP study".into());
    }
    let start = std::time::Instant::now();
    let mut total = Pair::default();
    let workers = thread::available_parallelism()
        .map_or(1, usize::from)
        .min(16);
    thread::scope(|scope| {
        let jobs = (0..workers)
            .map(|i| {
                scope.spawn(move || {
                    let mut r = Pair::default();
                    for k in (i as u64..n).step_by(workers) {
                        r.add(pair(t, k + offset, budget, shift));
                    }
                    r
                })
            })
            .collect::<Vec<_>>();
        for job in jobs {
            total.merge(job.join().unwrap());
        }
    });
    assert_eq!(total.n, n);
    assert_eq!(total.clear[0] + total.gain, total.clear[1] + total.loss);
    println!(
        "synthetic hideout, baseline then PP tax; n={n} shift={shift} budget={budget} offset={offset} workers={workers} reached={:?} clears={:?} (+{} -{}) potion_on_clear={:?} common_arrivals={} sum_hp={:?} sum_strongest_pp={:?} elapsed={:?}",
        total.reached,
        total.clear,
        total.gain,
        total.loss,
        total.potion,
        total.both,
        total.hp,
        total.pp,
        start.elapsed()
    );
    Ok(())
}
#[test]
fn paired_diagnostics_only_compare_common_arrivals() {
    let mut x = Pair::default();
    let good = Run {
        reached: true,
        clear: true,
        best_pp: 3,
        hp: 88,
        ..Default::default()
    };
    x.add([Run::default(), good]);
    x.add([good, good]);
    assert_eq!(x.gain, 1);
    assert_eq!(x.loss, 0);
    assert_eq!(x.both, 1);
    assert_eq!(x.hp, [88, 88]);
    assert_eq!(x.pp, [3, 3]);
    assert_eq!(x.reached, [1, 2]);
}
