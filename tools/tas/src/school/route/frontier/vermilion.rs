//! Should the runner fight Route 11, and if so, before or after Surge?
//! Use the same optional parties even when their position in the route changes.
//! The only shared inputs from actual campaigns are initial runner builds.
use super::*;
// Public party sizes and levels, +50% rounded up. The first four represent
// Eddie, Hugo, Dave, Dillon; then Bernie, Jasper, Braxton, Yasu, Darian, Dirk.
const ELEVEN: [&[u32]; 10] = [
    &[32],
    &[27; 2],
    &[27; 2],
    &[29; 2],
    &[27; 3],
    &[27; 2],
    &[32],
    &[26; 3],
    &[27; 2],
    &[27; 2],
];
// Representative Route 9 crossing: Alicia, Jeremy, Conner, Brice.
const NINE: [&[u32]; 4] = [&[27; 4], &[30; 2], &[30; 3], &[30; 3]];
const ARMS: [(usize, usize); 4] = [(0, 0), (4, 0), (10, 0), (0, 10)];
const MILESTONES: [&str; 4] = ["Surge", "through all optional battles", "Route9", "Tunnel"];
fn detour(p: &mut Lead, t: &Tables, key: u64, budget: usize, count: usize) -> bool {
    p.gauntlet = false;
    for (i, levels) in ELEVEN.iter().take(count).enumerate() {
        // Deliberately generous: a free return to the outdoor Center between
        // optional trainers. It refills HP/PP but cannot replenish an item.
        p.center();
        if !p.block(
            t,
            levels,
            key ^ 0xc9aa000000 ^ (i as u64 * 0x73767),
            budget,
            false,
        ) {
            return false;
        }
    }
    true
}
fn segment(p: &mut Lead, t: &Tables, key: u64, budget: usize, parties: &[&[u32]]) -> bool {
    p.center();
    p.gauntlet = true;
    parties
        .iter()
        .enumerate()
        .all(|(i, levels)| p.block(t, levels, key ^ (i as u64 * 0x73767), budget, false))
}
#[derive(Default, Copy, Clone)]
struct ResultLine {
    gates: [bool; 4],
    extra: u32,
    spent: bool,
}
fn play_route(mut p: Lead, t: &Tables, key: u64, budget: usize, arm: usize) -> ResultLine {
    let mut line = ResultLine::default();
    let (before, after) = ARMS[arm];
    let level = p.actor.level;
    let base = threshold(level);
    p.xp = Some(base + Dice(key ^ 0x545c).get(threshold(level + 1) - base));
    if !detour(&mut p, t, key, budget, before)
        || !segment(&mut p, t, key ^ 0x41000000, budget, SEGMENTS[2].2)
    {
        return line;
    }
    line.gates[0] = true;
    if !detour(&mut p, t, key, budget, after) {
        return line;
    }
    line.gates[1] = true;
    line.extra = p.actor.level - level;
    line.spent = !p.med;
    if !segment(&mut p, t, key ^ 0x52000000, budget, &NINE) {
        return line;
    }
    line.gates[2] = true;
    line.gates[3] = segment(&mut p, t, key ^ 0x63000000, budget, SEGMENTS[3].2);
    line
}
#[derive(Default, Clone, Copy)]
struct Scores {
    gates: [Row; 4],
    total_growth: [u64; 4],
    spent: [u64; 4],
}
impl Scores {
    fn add(&mut self, lines: [ResultLine; 4]) {
        for (i, r) in self.gates.iter_mut().enumerate() {
            r.add(lines.map(|l| l.gates[i]));
        }
        for (a, l) in lines.iter().enumerate() {
            self.total_growth[a] += u64::from(l.extra);
            self.spent[a] += u64::from(l.spent);
        }
    }
    fn merge(&mut self, b: Self) {
        for i in 0..4 {
            self.gates[i].merge(b.gates[i]);
            self.total_growth[i] += b.total_growth[i];
            self.spent[i] += b.spent[i];
        }
    }
    fn check(&self, n: u64) {
        for (i, g) in self.gates.iter().enumerate() {
            assert_eq!(g.n, n);
            for a in 0..4 {
                assert_eq!(g.clears[0] + g.gained[a], g.clears[a] + g.lost[a]);
                if i > 0 {
                    assert!(g.clears[a] <= self.gates[i - 1].clears[a]);
                }
            }
        }
        // The after-Surge route must be byte-for-byte the same through Surge.
        assert_eq!((self.gates[0].gained[3], self.gates[0].lost[3]), (0, 0));
    }
}
pub(super) fn run(
    t: &Tables,
    bank: &[Lead],
    n: u64,
    budget: usize,
    offset: u64,
    shift: bool,
) -> Result<()> {
    if bank.len() != 83 || bank.iter().any(|p| !(38..=40).contains(&p.actor.level)) {
        return Err("unexpected Surge cohort".into());
    }
    let now = std::time::Instant::now();
    let workers = thread::available_parallelism()
        .map_or(1, usize::from)
        .min(12);
    let mut totals = Scores::default();
    thread::scope(|scope| {
        let jobs = (0..workers)
            .map(|i| {
                scope.spawn(move || {
                    let mut row = Scores::default();
                    for id in (i as u64..n).step_by(workers) {
                        let key = (offset + id) ^ 0xbce7e4aa24;
                        let p = Dice(key ^ 0x478aef).draw(bank);
                        row.add(std::array::from_fn(|a| {
                            play_route(p.clone(), t, key, budget, a)
                        }));
                    }
                    row
                })
            })
            .collect::<Vec<_>>();
        for h in jobs {
            totals.merge(h.join().expect("detour worker"));
        }
    });
    totals.check(n);
    println!(
        "synthetic linked routes; n={n} builds={} budget={budget} offset={offset} shift={shift} arms=[none,4-before,10-before,10-after] elapsed={:?}",
        bank.len(),
        now.elapsed()
    );
    for (g, r) in MILESTONES.iter().zip(totals.gates) {
        println!(
            "{g}: clears={:?} gained={:?} lost={:?}",
            r.clears, r.gained, r.lost
        );
    }
    println!(
        "after Surge and all proposed optional battles: sum_levels_gained={:?} potion_spent={:?}",
        totals.total_growth, totals.spent
    );
    Ok(())
}
#[test]
fn route11_charges_every_fight_and_does_not_repeat_any_trainer() {
    assert_eq!(ELEVEN.iter().map(|p| p.len()).sum::<usize>(), 20);
    assert_eq!(NINE.iter().map(|p| p.len()).sum::<usize>(), 12);
    for (before, after) in ARMS {
        assert!(before + after <= ELEVEN.len() && before.min(after) == 0);
    }
    let mut s = Scores::default();
    s.add([
        ResultLine {
            gates: [true; 4],
            ..Default::default()
        },
        ResultLine::default(),
        ResultLine::default(),
        ResultLine {
            gates: [true, false, false, false],
            ..Default::default()
        },
    ]);
    s.check(1);
    assert_eq!(s.gates[1].lost, [0, 1, 1, 1]);
}
