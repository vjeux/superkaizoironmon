//! Price a real route option before the first badge. These are synthetic
//! opponents and turn rolls, never copies of a previously played encounter.
use super::*;
const RIVAL_BANK: &str = "0d3e26957be61ea9100119f8817ccd435412554a6acdc8135e69a55bc9ac2546";
#[derive(Clone, Copy, Default, Debug, Eq, PartialEq)]
struct Score {
    n: u64,
    direct: u64,
    rival_won: u64,
    lost_on_detour: u64,
    spent: u64,
    levels: u64,
    paid: u64,
    gained: u64,
    lost: u64,
    stripped: u64,
}
impl Score {
    fn record(&mut self, direct: bool, detour: Option<(bool, u32, bool, bool)>) {
        self.n += 1;
        self.direct += u64::from(direct);
        let Some((used, levels, paid, stripped)) = detour else {
            self.lost_on_detour += u64::from(direct);
            self.lost += u64::from(direct);
            return;
        };
        self.rival_won += 1;
        self.spent += u64::from(used);
        self.levels += u64::from(levels);
        self.paid += u64::from(paid);
        self.stripped += u64::from(stripped);
        self.gained += u64::from(!direct && paid);
        self.lost += u64::from(direct && !paid);
    }
    fn merge(&mut self, b: Self) {
        self.n += b.n;
        self.direct += b.direct;
        self.rival_won += b.rival_won;
        self.lost_on_detour += b.lost_on_detour;
        self.spent += b.spent;
        self.levels += b.levels;
        self.paid += b.paid;
        self.gained += b.gained;
        self.lost += b.lost;
        self.stripped += b.stripped;
    }
}
fn pewter(mut p: Lead, t: &Tables, key: u64, budget: usize) -> bool {
    p.center();
    p.gauntlet = true;
    SEGMENTS[0]
        .2
        .iter()
        .enumerate()
        .all(|(j, levels)| p.block(t, levels, key ^ ((j as u64 + 1) * 0x709d8d7), budget, false))
}
fn trial(mut start: Lead, t: &Tables, key: u64, budget: usize, heal: u32, score: &mut Score) {
    start.gauntlet = false;
    start.med = heal > 0;
    start.heal_size = heal;
    let level = start.actor.level;
    let base = threshold(level);
    start.xp = Some(base + Dice(key ^ 0x879ab13).get(threshold(level + 1) - base));
    let direct = pewter(start.clone(), t, key, budget);
    let mut after = start.clone();
    if !after.block(t, RIVAL, key ^ 0x6ef4c5a1, budget, false) {
        score.record(direct, None);
        return;
    }
    let used = start.med && !after.med;
    let growth = after.actor.level - level;
    // Diagnostic only. Keep any consumed item spent, but strip the whole
    // rival reward including the partial level. Don't simulate another rival.
    let stripped = if used {
        start.med = false;
        pewter(start, t, key, budget)
    } else {
        direct
    };
    let paid = pewter(after, t, key, budget);
    score.record(direct, Some((used, growth, paid, stripped)));
}
pub(super) fn run(
    t: &Tables,
    abilities: &[String],
    data: &str,
    n: u64,
    budget: usize,
    offset: u64,
    shift: bool,
) -> Result<()> {
    if crate::digest(data.as_bytes()) != RIVAL_BANK {
        return Err("not the frozen Route 22 bank".into());
    }
    let mut bank = vec![];
    let mut unsupported = 0;
    let mut injured = 0;
    for line in data.lines() {
        // Use the same four-move public menu parser, but not the Pewter bank.
        let own = line
            .strip_prefix("15\t")
            .ok_or("not an optional rival entry")?;
        let (_, p) = runner(t, abilities, &format!("1\t{own}"))?;
        let Some(mut p) = p else {
            unsupported += 1;
            continue;
        };
        if p.actor.level >= 100 {
            return Err("unexpected rival level".into());
        }
        // Some approaches already cost HP. The paid arm keeps the actual
        // first-menu HP; the direct arm never takes the detour and enters
        // the gym after a Center. Do not select only pristine arrivals.
        injured += usize::from(p.hp != p.actor.stats[0]);
        p.shift = shift;
        bank.push(p);
    }
    if bank.is_empty() || bank.len() + unsupported != data.lines().count() {
        return Err("unreconciled rival bank".into());
    }
    let workers = thread::available_parallelism()
        .map_or(1, usize::from)
        .min(12);
    let now = std::time::Instant::now();
    let mut result = [[Score::default(); 3]; 3];
    thread::scope(|scope| {
        let bank = &bank;
        let jobs = (0..workers)
            .map(|i| {
                scope.spawn(move || {
                    let mut out = [[Score::default(); 3]; 3];
                    for id in (i as u64..n).step_by(workers) {
                        let key = (offset + id) ^ 0xff5a8843e21;
                        let p = Dice(key ^ 0xaf3c55).draw(bank);
                        let col = match p.actor.level {
                            0..=16 => 0,
                            17 => 1,
                            _ => 2,
                        };
                        for (row, heal) in out.iter_mut().zip([0, 20, 50]) {
                            trial(p.clone(), t, key, budget, heal, &mut row[col]);
                        }
                    }
                    out
                })
            })
            .collect::<Vec<_>>();
        for h in jobs {
            for (dst, src) in result
                .iter_mut()
                .flatten()
                .zip(h.join().expect("rival worker").into_iter().flatten())
            {
                dst.merge(src);
            }
        }
    });
    println!(
        "synthetic paid rival, not real games: shift={shift} draws={n} budget={budget} offset={offset} builds={} unsupported_status={unsupported} injured={injured} elapsed={:?}",
        bank.len(),
        now.elapsed()
    );
    for (r, heal) in result.iter().zip([0, 20, 50]) {
        let mut sum = Score::default();
        for (&s, l) in r.iter().zip(["<=16", "17", ">=18"]) {
            assert_eq!(s.direct + s.gained, s.paid + s.lost);
            assert!(s.paid <= s.rival_won && s.lost_on_detour <= s.lost);
            sum.merge(s);
            println!("heal={heal} level={l} {s:?}");
        }
        assert_eq!(sum.n, n);
        println!("heal={heal} all {sum:?}");
    }
    Ok(())
}
#[test]
fn detour_faints_stay_in_the_denominator() {
    let mut r = Score::default();
    r.record(true, None);
    r.record(false, None);
    let mut s = Score::default();
    s.record(false, Some((true, 1, true, false)));
    s.record(true, Some((false, 0, false, true)));
    r.merge(s);
    assert_eq!(
        r,
        Score {
            n: 4,
            direct: 2,
            rival_won: 2,
            lost_on_detour: 1,
            spent: 1,
            levels: 1,
            paid: 1,
            gained: 1,
            lost: 2,
            stripped: 1
        }
    );
}
