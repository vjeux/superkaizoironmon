//! Offline curriculum. Not ZX, no emulator and no candidate cartridge input.
//! A synthetic opponent's true spread and four sampled moves live on this side
//! only. Decisions across synthetic trials use the very same public View API.
use crate::{
    Result, digest,
    player::{
        Notes, View,
        race::{Act, DEPLOY, Prices},
    },
    rom::{Chart, Move, Rom, Species},
    scout::Actor,
};
use std::{fs, thread};
struct Dice(u64);
impl Dice {
    fn get(&mut self, n: u32) -> u32 {
        self.0 = self.0.wrapping_add(0x9e3779b97f4a7c15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58476d1ce4e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d049bb133111eb);
        (((z ^ (z >> 31)) as u128 * n as u128) >> 64) as u32
    }
    fn draw<'a, T>(&mut self, a: &'a [T]) -> &'a T {
        &a[self.get(a.len() as u32) as usize]
    }
}
struct Tables {
    species: Vec<Species>,
    moves: Vec<Move>,
    chart: Chart,
    public: Vec<Move>,
    paired: bool,
    yields: [u8; 412],
}
fn spread(g: &mut Dice, s: &Species, l: u32) -> Actor {
    let mut w = [0; 6];
    for x in &mut w {
        *x = 1 + g.get(65536)
    }
    let budget = s.base.iter().map(|&x| u32::from(x)).sum::<u32>() - 70;
    let sum = w.iter().sum::<u32>();
    let stats = std::array::from_fn(|i| {
        let b = 10 + 10 * u32::from(i == 0) + budget * w[i] / sum;
        (2 * b + g.get(32)) * l / 100 + if i == 0 { l + 10 } else { 5 }
    });
    Actor {
        stats,
        level: l,
        types: s.types,
        ability: 0,
    }
}
fn resolve(a: Actor, m: &Move, b: Actor, hp: u32, chart: &Chart, roll: u32) -> u32 {
    let power = match m.id {
        284 | 323 => (150 * hp / a.stats[0]).max(1) as u8,
        24 | 41 | 155 => m.power.saturating_mul(2),
        _ => m.power,
    };
    let low = a.hit_at(m, power, &b, chart);
    if low == 0 {
        return 0;
    }
    match m.id {
        49 => 20,
        82 => 40,
        69 | 101 => a.level,
        _ => low * (85 + roll % 16) / 85 * if roll / 16 == 0 { 2 } else { 1 },
    }
}
// Fixed synthetic difficulty bands. Counterfactuals share the same independent
// dice by opponent and turn: taking an extra turn cannot reroll later enemies.
fn simulate(tab: &Tables, id: u64, weights: Option<Prices>, tree_budget: usize) -> usize {
    let mut g = Dice(id);
    let (l, foes): (u32, &[u32]) = match id % 4 {
        0 => (7 + g.get(3), &[9, 9]),
        1 => (12, &[11, 11, 11]),
        2 => (20, &[15, 17, 18, 18, 18, 21]),
        _ => (36, &[27, 28, 30, 32, 34, 36]),
    };
    let mut species = g.draw(&tab.species);
    while !species.eligible() || species.base.iter().map(|&x| x as u32).sum::<u32>() < 380 {
        species = g.draw(&tab.species)
    }
    let runner = spread(&mut g, species, l);
    let mut mine = runner;
    let mut hp = mine.stats[0];
    let mut potion = if l > 30 { 50 } else { 20 };
    let moves: [Move; 4] = std::array::from_fn(|_| g.draw(&tab.moves).clone());
    let mut pp = moves.each_ref().map(|m| u32::from(m.pp));
    let mut recharge = false;
    for (j, &level) in foes.iter().enumerate() {
        let mut r = Dice(id ^ ((j as u64 + 1) * 0x832a7f992f));
        let s = r.draw(&tab.species);
        let enemy = spread(&mut r, s, level);
        let mut their = enemy.stats[0];
        let options: [&Move; 4] = std::array::from_fn(|_| r.draw(&tab.moves));
        let mut notes = Notes::default();
        let mut seen = [0usize; 4];
        let mut last = None;
        let mut v = View {
            mine,
            hp,
            moves: moves.clone(),
            pp,
            foe: s.clone(),
            level,
            pixels: 48,
            lab: false,
            disabled: 0,
            last_forbidden: 0,
            long_window: foes.len() > 3,
        };
        for turn in 0..16 {
            let mut coin = Dice(id ^ ((j as u64 + 7) * 0x71234c8b1) ^ (turn * 0xc34cf321));
            let p = coin.get(100);
            let their_roll = coin.get(256);
            let ours = coin.get(256);
            let their_hit = coin.get(100);
            let our_hit = coin.get(100);
            let tie = coin.get(2);
            let reply = if (20..35).contains(&p) {
                options[coin.get(4) as usize]
            } else {
                *options
                    .iter()
                    .max_by_key(|m| enemy.hit(m, &mine, &tab.chart, false))
                    .unwrap()
            };
            v.mine = mine;
            v.hp = hp;
            v.pp = pp;
            v.pixels = (48 * their / enemy.stats[0]).max(1);
            let action = if recharge {
                recharge = false;
                None
            } else if tree_budget > 0 {
                use crate::player::tree::{Context, Pool, search_with};
                notes.observe(&v);
                search_with(
                    &v,
                    &notes,
                    &tab.chart,
                    Context {
                        mask: 31,
                        first_turn: j == 0 && turn == 0,
                        heal: potion,
                        ..Context::default()
                    },
                    tree_budget,
                    (tab.paired && weights.is_none()).then_some(Pool {
                        all: &tab.public,
                        seen,
                        last,
                    }),
                )
                .map(|s| {
                    if s.first == 4 {
                        notes.previous = None;
                        Act::Heal
                    } else {
                        notes.remember(&v, s.first);
                        Act::Attack(s.first)
                    }
                })
            } else if let Some(w) = weights.filter(|_| l >= 15) {
                notes.race(&v, &tab.chart, potion, w)
            } else if potion > 0
                && (hp * 100 <= mine.stats[0] * 43 || hp <= notes.incoming * 6 / 5)
                && (potion > notes.incoming || potion >= mine.stats[0] / 2)
            {
                notes.previous = None;
                Some(Act::Heal)
            } else {
                notes.decide(&v, &tab.chart).map(Act::Attack)
            };
            let enemy_damage =
                if p < 20 || their_hit >= u32::from(reply.accuracy) && reply.accuracy != 0 {
                    0
                } else {
                    resolve(enemy, reply, mine, their, &tab.chart, their_roll)
                };
            let mut hit_first = false;
            let mut flinch = false;
            if let Some(Act::Attack(i)) = action {
                let m = &moves[i];
                hit_first = m.priority > reply.priority
                    || m.priority == reply.priority
                        && (mine.stats[3] > enemy.stats[3]
                            || mine.stats[3] == enemy.stats[3] && tie == 1);
                if !hit_first {
                    hp = hp.saturating_sub(enemy_damage);
                    if hp == 0 {
                        return j;
                    }
                }
                pp[i] -= 1;
                notes.saw_our_attack = true;
                if m.accuracy == 0 || our_hit < u32::from(m.accuracy) {
                    let d = resolve(mine, m, enemy, hp, &tab.chart, ours).min(their);
                    their -= d;
                    match m.id {
                        71 | 72 | 141 | 202 => hp = (hp + d / 2).min(mine.stats[0]),
                        36 | 38 | 66 | 344 => hp = hp.saturating_sub(d / 3),
                        315 | 354 => mine.stats[4] = (mine.stats[4] / 2).max(1),
                        276 => {
                            mine.stats[1] = mine.stats[1] * 2 / 3;
                            mine.stats[2] = mine.stats[2] * 2 / 3
                        }
                        id if crate::player::recharges(id) => recharge = d > 0,
                        252 => flinch = hit_first,
                        _ => (),
                    }
                } else {
                    notes.reported_miss = true
                }
            } else if action == Some(Act::Heal) {
                hp = (hp + potion).min(mine.stats[0]);
                potion = 0;
            }
            if (hit_first || !matches!(action, Some(Act::Attack(_)))) && their > 0 && !flinch {
                hp = hp.saturating_sub(enemy_damage)
            }
            if their > 0 && !flinch && p >= 20 {
                if !seen.contains(&reply.id)
                    && let Some(slot) = seen.iter_mut().find(|x| **x == 0)
                {
                    *slot = reply.id;
                }
                last = Some((reply.id, enemy_damage));
            }
            if hp == 0 {
                return j;
            }
            if their == 0 {
                break;
            }
        }
        if their != 0 {
            return j;
        }
    }
    foes.len()
}
#[derive(Clone, Copy, Default)]
struct Score {
    wins: [u32; 4],
    kills: u32,
    better: u32,
    worse: u32,
}
impl Score {
    fn clears(self) -> u32 {
        self.wins.iter().sum()
    }
}
fn evaluate(
    tab: &Tables,
    prices: &[Option<Prices>],
    n: u64,
    offset: u64,
    tree_budget: usize,
) -> Vec<Score> {
    let mut results = vec![Score::default(); prices.len()];
    let workers = thread::available_parallelism()
        .map_or(1, |x| x.get())
        .min(80) as u64;
    thread::scope(|scope| {
        let mut handles = Vec::new();
        for worker in 0..workers {
            handles.push(scope.spawn(move || {
                let mut v = vec![Score::default(); prices.len()];
                for i in (worker..n).step_by(workers as usize) {
                    let id = i + offset;
                    let band = (id % 4) as usize;
                    let length = [2, 3, 6, 6][band];
                    let mut base = false;
                    for (ix, &w) in prices.iter().enumerate() {
                        let n = simulate(
                            tab,
                            id,
                            w,
                            if ix == 1 || tab.paired {
                                tree_budget
                            } else {
                                0
                            },
                        );
                        let ok = n == length;
                        if ix == 0 {
                            base = ok
                        }
                        let s = &mut v[ix];
                        s.kills += n as u32;
                        s.wins[band] += u32::from(ok);
                        s.better += u32::from(ok && !base);
                        s.worse += u32::from(!ok && base);
                    }
                }
                v
            }));
        }
        for handle in handles {
            for (a, b) in results.iter_mut().zip(handle.join().unwrap()) {
                a.kills += b.kills;
                a.better += b.better;
                a.worse += b.worse;
                for (x, y) in a.wins.iter_mut().zip(b.wins) {
                    *x += y
                }
            }
        }
    });
    for (p, r) in prices.iter().zip(&results) {
        println!(
            "{p:?} clears={}/{} by_band={:?} foes={} gains={} regressions={}",
            r.clears(),
            n,
            r.wins,
            r.kills,
            r.better,
            r.worse
        );
    }
    results
}
mod route;
fn tables(stock: &str, paired: bool) -> Result<Tables> {
    let bytes = fs::read(stock)?;
    if digest(&bytes) != "729041b940afe031302d630fdbe57c0c145f3f7b6d9b8eca5e98678d0ca4d059" {
        return Err("training accepts only unrandomized stock US 1.1".into());
    }
    let rom = Rom::open(&bytes)?;
    let mut yields = [0; 412];
    for i in (1..=251).chain(277..=411) {
        yields[i] = rom.exp_yield(i)?;
    }
    if yields[85] != 158 || yields[34] != 195 {
        return Err("unexpected reference EXP table".into());
    }
    let tab = Tables {
        paired,
        yields,
        public: (1..=354)
            .map(|i| rom.attack(i))
            .collect::<Result<Vec<_>>>()?,
        species: (1..=251)
            .chain(277..=411)
            .map(|i| rom.species(i))
            .collect::<Result<_>>()?,
        moves: (1..=354)
            .map(|i| rom.attack(i))
            .collect::<Result<Vec<_>>>()?
            .into_iter()
            .filter(|m| {
                m.usable()
                    && m.power >= 35
                    && !matches!(m.id, 117 | 138 | 173 | 179 | 206 | 251 | 255 | 264 | 353)
                    || matches!(m.id, 49 | 82 | 69 | 101 | 315 | 354 | 63 | 252)
            })
            .collect(),
        chart: rom.chart,
    };
    Ok(tab)
}
pub fn frontier(
    stock: &str,
    bank: &str,
    n: u64,
    budget: usize,
    offset: u64,
    mode: &str,
) -> Result<()> {
    let tab = tables(stock, false)?;
    let bytes = fs::read(stock)?;
    if digest(&bytes) != crate::blind::STOCK {
        return Err("not the stock reference".into());
    }
    let rom = Rom::open(&bytes)?;
    let abilities = (0..=77)
        .map(|i| rom.ability(i))
        .collect::<Result<Vec<_>>>()?;
    route::frontier::run(&tab, &abilities, bank, n, budget, offset, mode)
}
pub fn run(stock: &str, n: u64, tree_budget: usize, offset: u64, mode: &str) -> Result<()> {
    if !(1000..=2_000_000).contains(&n) || !n.is_multiple_of(4) {
        return Err("expected 1000..2000000 synthetic trials, multiple of four".into());
    }
    let paired = mode == "opponents";
    let tab = tables(stock, paired)?;
    if matches!(
        mode,
        "opening"
            | "smart-opening"
            | "smart-shift"
            | "smart-save"
            | "shift-save"
            | "potion-save"
            | "potion-shift-save"
            | "berry-save"
            | "berry-shift-save"
    ) {
        return route::opening(&tab, n, tree_budget, offset, mode);
    }
    if matches!(mode, "insurance-close-smart" | "insurance-close-shift") {
        return route::insurance::run::<2>(&tab, n, tree_budget, offset, mode.ends_with("-shift"));
    }
    if matches!(mode, "insurance-smart" | "insurance-shift") {
        return route::insurance::run::<30>(&tab, n, tree_budget, offset, mode.ends_with("-shift"));
    }
    if matches!(mode, "pp-smart" | "pp-shift") {
        return route::pp::run(&tab, n, tree_budget, offset, mode == "pp-shift");
    }
    if mode == "rage-lesson" {
        return route::lesson(&tab, n, tree_budget, offset);
    }
    if matches!(
        mode,
        "snorlax-smart" | "snorlax-shift" | "shared-smart" | "shared-shift"
    ) {
        return route::head_to_head::run(
            &tab,
            n,
            tree_budget,
            offset,
            mode.ends_with("-shift"),
            mode.starts_with("shared-"),
        );
    }
    if matches!(
        mode,
        "badge-smart" | "badge-shift" | "badge-equal-smart" | "badge-equal-shift"
    ) {
        return route::reflex::crossing::badge::run(
            &tab,
            n,
            tree_budget,
            offset,
            mode.ends_with("-shift"),
            mode.starts_with("badge-equal-"),
        );
    }
    if matches!(
        mode,
        "forest-carry-smart" | "forest-carry-shift" | "forest-sets-smart" | "forest-sets-shift"
    ) {
        return route::reflex::crossing::badge::carry::run(
            &tab,
            n,
            tree_budget,
            offset,
            mode.ends_with("-shift"),
            mode.starts_with("forest-sets-"),
        );
    }
    if matches!(
        mode,
        "catch-smart"
            | "catch-shift"
            | "stop-smart"
            | "stop-shift"
            | "extend-smart"
            | "extend-shift"
    ) {
        return route::reflex::crossing::badge::catch::run(&tab, n, tree_budget, offset, mode);
    }
    if mode == "scout-recovery" {
        return route::reflex::crossing::recovery::run(&tab, n, tree_budget, offset);
    }
    if mode == "crossing-check" {
        return route::reflex::check(&tab, n, tree_budget, offset);
    }
    if matches!(mode, "reflex" | "crossing") {
        return route::reflex::run(&tab, n, tree_budget, offset, mode == "crossing");
    }
    if mode == "pewter-value" {
        return route::continuation::fit(&tab, n, tree_budget, offset);
    }
    if matches!(
        mode,
        "pewter-smart"
            | "pewter-shift"
            | "carry-smart"
            | "carry-shift"
            | "spend-smart"
            | "spend-shift"
    ) {
        return route::gym_probe(&tab, n, tree_budget, offset, mode);
    }
    if mode == "checkpoints" {
        return route::evaluate(&tab, n, tree_budget, offset);
    }
    if tree_budget > 0 {
        let t = std::time::Instant::now();
        println!(
            "paired stress: {} budget={tree_budget}, offset={offset}",
            if paired {
                "tree vs four-move tree"
            } else {
                "previous policy vs tree"
            }
        );
        evaluate(&tab, &[Some(DEPLOY), None], n, offset, tree_budget);
        println!("elapsed={:?}", t.elapsed());
        return Ok(());
    }
    let mut candidates = vec![None];
    for health in [0, 500, 1200] {
        for reserve in [40, 220] {
            for burst in [80, 135] {
                candidates.push(Some(Prices {
                    health,
                    reserve,
                    burst,
                    ..DEPLOY
                }));
            }
        }
    }
    println!("training: equal numbers of two early and two six-foe blocks");
    let train = evaluate(&tab, &candidates, n, 0x37000000, 0);
    let best = (1..candidates.len())
        .max_by_key(|&i| (train[i].clears(), train[i].kills))
        .unwrap();
    println!("held-out: previously unseen independent synthetic challenges");
    evaluate(&tab, &[None, candidates[best]], n * 2, 0xc1000000, 0);
    Ok(())
}
