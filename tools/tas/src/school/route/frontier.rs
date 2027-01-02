//! Practice real *entry builds* against new synthetic parties. No input tape,
//! opponent identity, next move, cartridge state or game RNG crosses this API.
use super::*;
const BANK: &str = "d81705a16c0b3e259d75c67faff3804c32f15a7e2e6442c2e130be63ba4a9765";
// Representative public level sequences. Reinitialize stages between trainers,
// never restore HP/PP between them. Include the guard on the Hideout exit.
const SEGMENTS: [(usize, &str, &[&[u32]]); 6] = [
    (1, "Pewter", &[&[15, 17], &[18, 18, 18, 18, 18, 21]]),
    (6, "Misty", &[&[24, 24], &[29], &[27, 27, 27, 27, 27, 32]]),
    (
        9,
        "Surge",
        &[&[32, 32], &[32, 32], &[35], &[32, 27, 27, 27, 27, 36]],
    ),
    (
        11,
        "Tunnel",
        &[
            &[35, 35],
            &[38],
            &[33, 33],
            &[38],
            &[29; 5],
            &[32; 3],
            &[32; 3],
            &[33; 2],
            &[30; 3],
        ],
    ),
    (
        13,
        "Erika",
        &[
            &[35, 35],
            &[32; 4],
            &[36; 2],
            &[36; 2],
            &[33; 5],
            &[35; 2],
            &[36],
            &[44, 36, 44, 36, 36, 36],
        ],
    ),
    (
        14,
        "Hideout",
        &[
            &[30; 2],
            &[32; 2],
            &[35; 3],
            &[35; 3],
            &[38, 36, 36, 36, 36, 44],
            &[33; 2],
        ],
    ),
];
fn runner(t: &Tables, abilities: &[String], line: &str) -> Result<(usize, Option<Lead>)> {
    let fields: Vec<_> = line.split('\t').collect();
    if fields.len() != 15 {
        return Err("wrong number of entry fields".into());
    }
    let code: usize = fields[0].parse()?;
    let gate = SEGMENTS
        .iter()
        .position(|v| v.0 == code)
        .ok_or("unknown gate")?;
    if fields[6] != "00" {
        return Ok((gate, None));
    } // no initial-status support in this harness
    let s = t
        .species
        .iter()
        .find(|s| s.name == fields[1])
        .ok_or_else(|| format!("unknown species {}", fields[1]))?;
    let level = fields[2].parse::<u32>()?;
    let mut p = Lead::new(&mut Dice(1), t, s, level);
    let (hp, max) = fields[3].split_once('/').ok_or("HP")?;
    p.hp = hp.parse()?;
    p.actor.ability = abilities
        .iter()
        .position(|a| a == fields[4])
        .ok_or_else(|| format!("unknown ability {}", fields[4]))? as u8;
    p.actor.stats = fields[5]
        .split(',')
        .map(str::parse)
        .collect::<std::result::Result<Vec<_>, _>>()?
        .try_into()
        .map_err(|_| "bad stats")?;
    if p.hp == 0
        || p.hp > p.actor.stats[0]
        || max.parse::<u32>()? != p.actor.stats[0]
        || p.actor.stats.contains(&0)
        || !(1..=100).contains(&level)
    {
        return Err("inconsistent displayed spread".into());
    }
    for i in 0..4 {
        let name = fields[7 + i * 2];
        let pp = fields[8 + i * 2].parse::<u32>()?;
        let m = t
            .public
            .iter()
            .find(|m| m.name == name)
            .ok_or_else(|| format!("unknown move {name:?} at PP {pp}"))?;
        p.moves[i] = m.clone();
        p.pp[i] = pp;
    }
    p.gauntlet = true;
    p.spend_probe = true;
    p.share_hits = true;
    p.smart_bench = true;
    p.price_pp = code == 14;
    p.runner_bst = bst(s) as u16;
    Ok((gate, Some(p)))
}
#[derive(Default, Clone, Copy)]
struct Row {
    n: u64,
    clears: [u64; 4],
    gained: [u64; 4],
    lost: [u64; 4],
}
impl Row {
    fn add(&mut self, wins: [bool; 4]) {
        self.n += 1;
        for (i, &won) in wins.iter().enumerate() {
            self.clears[i] += u64::from(won);
            self.gained[i] += u64::from(won && !wins[0]);
            self.lost[i] += u64::from(!won && wins[0]);
        }
    }
    fn merge(&mut self, row: Self) {
        self.n += row.n;
        for i in 0..4 {
            self.clears[i] += row.clears[i];
            self.gained[i] += row.gained[i];
            self.lost[i] += row.lost[i];
        }
    }
}
fn play(mut p: Lead, t: &Tables, gate: usize, key: u64, budget: usize, arm: usize) -> bool {
    p.med = true;
    match arm {
        0 => (),
        1 => p.heal_size = 50,
        2 => p.grow(2),
        3 => {
            p.heal_size = 50;
            p.grow(2);
        }
        _ => unreachable!(),
    }
    for (j, levels) in SEGMENTS[gate].2.iter().enumerate() {
        if !p.block(t, levels, key ^ ((j as u64 + 1) * 0x709d8d7), budget, false) {
            return false;
        }
        // Fixed sensitivity schedule; no actual damage, rolls, or future lessons.
        if j % 3 == 1 {
            p.grow(1);
        }
    }
    true
}
pub(in crate::school) fn run(
    t: &Tables,
    abilities: &[String],
    file: &str,
    n: u64,
    budget: usize,
    offset: u64,
    shift: bool,
) -> Result<()> {
    if n == 0
        || n > 2_000_000
        || offset.checked_add(n).is_none()
        || !(192..=12288).contains(&budget)
    {
        return Err("bad frontier budget".into());
    }
    let data = std::fs::read_to_string(file)?;
    if crate::digest(data.as_bytes()) != BANK {
        return Err("not the frozen public entry bank".into());
    }
    let mut bank: [Vec<Lead>; 6] = std::array::from_fn(|_| Vec::new());
    let mut unsupported = 0;
    for l in data.lines() {
        let (i, p) = runner(t, abilities, l)?;
        if let Some(mut q) = p {
            q.shift = shift;
            bank[i].push(q);
        } else {
            unsupported += 1;
        }
    }
    if bank.each_ref().map(Vec::len) != [7166, 367, 83, 30, 6, 1] || unsupported != 12 {
        return Err("entry reconciliation".into());
    }
    let now = std::time::Instant::now();
    let workers = thread::available_parallelism()
        .map_or(1, usize::from)
        .min(12);
    let mut scores = [Row::default(); 6];
    thread::scope(|scope| {
        let bank = &bank;
        let jobs = (0..workers)
            .map(|i| {
                scope.spawn(move || {
                    let mut scores = [Row::default(); 6];
                    for id in (i as u64..n).step_by(workers) {
                        for (gate, pool) in bank.iter().enumerate() {
                            let key = (offset + id) ^ ((gate as u64 + 1) * 0x55df5e1403);
                            let runner = Dice(key ^ 0xaf3c55).draw(pool);
                            scores[gate].add(std::array::from_fn(|a| {
                                play(runner.clone(), t, gate, key, budget, a)
                            }));
                        }
                    }
                    scores
                })
            })
            .collect::<Vec<_>>();
        for job in jobs {
            for (dst, src) in scores.iter_mut().zip(job.join().expect("frontier worker")) {
                dst.merge(src);
            }
        }
    });
    println!(
        "synthetic segment opportunities, not ROM attempts. shift={shift} n/gate={n} budget={budget} offset={offset} unsupported_initial_status={unsupported} elapsed={:?} arms=[20hp,50hp,+2levels,both]",
        now.elapsed()
    );
    for (i, row) in scores.iter().enumerate() {
        assert_eq!(row.n, n);
        for j in 1..4 {
            assert_eq!(row.clears[0] + row.gained[j], row.clears[j] + row.lost[j]);
        }
        println!(
            "{} builds={} clear={:?} gained={:?} lost={:?}",
            SEGMENTS[i].1,
            bank[i].len(),
            row.clears,
            row.gained,
            row.lost
        );
    }
    Ok(())
}
#[test]
fn retain_discordant_cases_and_failures() {
    let mut r = Row::default();
    r.add([true, false, true, false]);
    let mut b = Row::default();
    b.add([false, true, true, false]);
    b.add([false; 4]);
    r.merge(b);
    assert_eq!(r.n, 3);
    assert_eq!(r.clears, [1, 1, 2, 0]);
    assert_eq!(r.gained, [0, 1, 1, 0]);
    assert_eq!(r.lost, [0, 1, 0, 1]);
}
