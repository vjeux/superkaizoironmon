//! Offline paired checkpoint tests. No cartridge draws, real attempts, states
//! or RNG. The public decision gets the runner but never the synthetic enemies.
use super::{Dice, Tables, resolve, spread};
use crate::{
    Result,
    player::{self, Notes, View, tree::Context},
    rom::{Move, Species},
    scout::Actor,
};
use std::thread;
pub(super) mod continuation;
pub(super) mod frontier;
pub(super) mod head_to_head;
pub(super) mod insurance;
pub(super) mod pp;
pub(super) mod reflex;

// Frozen attack policy from Git blob 73abea66a60e06ab4bb32dc4c1ec1bb497a1c968.
// Keep it independent from the live implementation, including its old bugs.
#[allow(dead_code)]
mod snorlax_493f4fd;
const RICK: &[u32] = &[9, 9];
const DOUG: &[u32] = &[11, 11, 11];
const RIVAL: &[u32] = &[14, 14];
const GYM: &[u32] = &[15, 17, 18, 18, 18, 18, 18, 21];
#[derive(Clone)]
struct Lead {
    actor: Actor,
    moves: [Move; 4],
    pp: [u32; 4],
    hp: u32,
    med: bool,
    heal_size: u32,
    runner_bst: u16,
    xp: Option<u32>,
    setup: bool,
    smart_bench: bool,
    smart_plan: bool,
    shift: bool,
    fresh_heal: bool,
    // Synthetic comparisons of the value of carrying HP past a KO.
    forest_probe: bool,
    forest_sets: bool,
    first_forecast: Option<bool>,
    forest_trace: Option<Vec<usize>>,
    // A synthetic stress condition: each foe has one Oran Berry. Both
    // variants heal; only the challenger uses the announced recovery.
    berry_observation: Option<bool>,
    past_camper: bool,
    gym_value: bool,
    spend_probe: bool,
    snorlax: bool,
    share_hits: bool,
    gauntlet: bool,
    // Offline forced matchup, not available to action selection.
    guard_opponent: Option<usize>,
    price_pp: bool,
}
impl Lead {
    fn new(g: &mut Dice, t: &Tables, s: &Species, level: u32) -> Self {
        let actor = spread(g, s, level);
        let moves = std::array::from_fn(|_| g.draw(&t.moves).clone());
        let pp = moves.each_ref().map(|m| u32::from(m.pp));
        Self {
            actor,
            moves,
            pp,
            hp: actor.stats[0],
            med: true,
            heal_size: 20,
            runner_bst: 0,
            xp: None,
            setup: false,
            smart_bench: false,
            smart_plan: false,
            shift: false,
            fresh_heal: false,
            forest_probe: false,
            forest_sets: false,
            first_forecast: None,
            forest_trace: None,
            berry_observation: None,
            past_camper: false,
            gym_value: false,
            spend_probe: false,
            snorlax: false,
            share_hits: false,
            gauntlet: false,
            guard_opponent: None,
            price_pp: false,
        }
    }
    fn grow(&mut self, n: u32) {
        let l = self.actor.level;
        let old = self.actor.stats[0];
        for (i, x) in self.actor.stats.iter_mut().enumerate() {
            let base = if i == 0 { 10 } else { 5 };
            *x = base + ((*x - base) * (l + n) + l / 2) / l;
        }
        self.hp += self.actor.stats[0] - old;
        self.actor.level += n;
    }
    fn center(&mut self) {
        self.hp = self.actor.stats[0];
        self.pp = self.moves.each_ref().map(|m| u32::from(m.pp))
    }
    fn block(&mut self, t: &Tables, levels: &[u32], id: u64, budget: usize, save: bool) -> bool {
        self.block_from(t, levels, id, budget, save, 0)
    }
    fn block_from(
        &mut self,
        t: &Tables,
        levels: &[u32],
        id: u64,
        budget: usize,
        save: bool,
        start: usize,
    ) -> bool {
        let mut recharge = false;
        let mut side = self.actor;
        let mut stages = player::setup::Stages::default();
        for (j, &level) in levels.iter().enumerate().skip(start) {
            if levels == GYM && j == 2 {
                self.past_camper = true;
                side = self.actor;
                recharge = false;
            }
            let key = id ^ ((j as u64 + 1) * 0x1526267dec);
            let mut g = Dice(key);
            let ordinary = g.draw(&t.species);
            let wall = self.guard_opponent == Some(j);
            let species = if wall {
                t.species
                    .iter()
                    .find(|s| s.name == "SHEDINJA")
                    .expect("stock Shedinja")
            } else {
                ordinary
            };
            let mut other = spread(&mut g, species, level);
            if wall {
                other.stats[0] = 1;
                other.ability = 25;
            }
            let mut hp = other.stats[0];
            let mut berry = self.berry_observation;
            let moves: [&Move; 4] = std::array::from_fn(|_| g.draw(&t.moves));
            let mut notes = Notes::default();
            let mut archive = snorlax_493f4fd::Notes::default();
            let mut observed = None;
            let mut seen = [0usize; 4];
            let mut last = None;
            let mut v = View {
                mine: side,
                hp: self.hp,
                moves: self.moves.clone(),
                pp: self.pp,
                foe: species.clone(),
                level,
                pixels: 48,
                disabled: 0,
                last_forbidden: 0,
                lab: levels == [8],
                long_window: levels == GYM || self.gauntlet,
            };
            for turn in 0..16 {
                let previous_seen = seen;
                let previous_last = last;
                let mut coin = Dice(key ^ ((turn + 1) * 0x1718223b43));
                let foe = if self.smart_bench && !self.shift {
                    moves[player::tree::smart::fixture_index(
                        moves,
                        other,
                        side,
                        [self.hp, hp],
                        &t.chart,
                        key ^ 0xcadfa0,
                        turn as usize,
                    )]
                } else if coin.get(100) < 19 {
                    moves[coin.get(4) as usize]
                } else {
                    *moves
                        .iter()
                        .max_by_key(|m| other.hit(m, &side, &t.chart, false))
                        .unwrap()
                };
                let reply_roll = coin.get(256);
                let our_roll = coin.get(256);
                let their_hit = coin.get(100);
                let our_hit = coin.get(100);
                let tie = coin.get(2);
                let idle = coin.get(100) < 20;
                let loss = if idle || foe.accuracy != 0 && their_hit >= u32::from(foe.accuracy) {
                    0
                } else {
                    resolve(other, foe, side, hp, &t.chart, reply_roll)
                };
                if recharge {
                    recharge = false;
                    self.hp = self.hp.saturating_sub(loss);
                    if self.hp == 0 {
                        return false;
                    }
                    continue;
                }
                v.hp = self.hp;
                v.mine = side;
                v.pp = self.pp;
                v.pixels = (48 * hp / other.stats[0]).max(1);
                notes.observe(&v);
                let med = self.med
                    && (!self.spend_probe || self.hp < side.stats[0])
                    && (!save
                        || levels == GYM
                        || self.hp * 4 <= side.stats[0]
                        || self.fresh_heal && turn == 0 && self.hp * 3 <= side.stats[0]);
                let ctx = Context {
                    stages,
                    share_hits: self.share_hits,
                    pp_reserve: self.price_pp,
                    smart: self.smart_plan,
                    can_setup: self.setup && levels != GYM,
                    reserves: (levels.len() - 1 - j) as u8,
                    forest_sets: self.forest_sets
                        && self.smart_plan
                        && (levels == RICK || levels == DOUG),
                    forest_carry: self.forest_probe
                        && self.smart_plan
                        && (levels == RICK || levels == DOUG),
                    gym_tail: if self.gym_value && levels == GYM && (!self.spend_probe || med) {
                        (GYM.len() - 1 - j) as u8
                    } else {
                        0
                    },
                    mask: if med { 31 } else { 15 },
                    heal: if med { self.heal_size } else { 0 },
                    runner_bst: self.runner_bst,
                    seen_faster: observed,
                    first_turn: turn == 0 && (j == 0 || levels == GYM && j == 2),
                    ..Default::default()
                };
                // Only already revealed actions, never the held-out set, current
                // selection, hidden stats or fixture random stream, enter search.
                let pool = self.smart_plan.then_some(player::tree::Pool {
                    all: &t.public,
                    seen,
                    last,
                });
                let plan = if self.snorlax {
                    head_to_head::choose(&mut archive, &v, &t.chart, self.med)
                } else {
                    player::tree::search_with(&v, &notes, &t.chart, ctx, budget, pool).map(|p| {
                        if self.forest_trace.is_some() && levels == RICK && j == 0 && turn == 0 {
                            self.first_forecast = p.favored_move;
                        }
                        p.first
                    })
                };
                let Some(pick) = plan else {
                    return false;
                };
                if let Some(trace) = &mut self.forest_trace {
                    trace.push(pick);
                }
                if !idle {
                    // This update can only reach a future prompt against the
                    // same foe, i.e. one surviving and executing this turn.
                    if !seen.contains(&foe.id)
                        && let Some(slot) = seen.iter_mut().find(|x| **x == 0)
                    {
                        *slot = foe.id;
                    }
                    if loss > 0 {
                        last = Some((
                            foe.id,
                            if reply_roll / 16 == 0 && !matches!(foe.id, 49 | 69 | 82 | 101) {
                                loss.div_ceil(2)
                            } else {
                                loss
                            },
                        ));
                    }
                }
                if pick == 4 {
                    self.hp = (self.hp + self.heal_size)
                        .min(side.stats[0])
                        .saturating_sub(loss);
                    self.med = false;
                    notes.previous = None;
                    if self.hp == 0 {
                        return false;
                    }
                    continue;
                }
                let i = pick;
                let m = &self.moves[i];
                let first = m.priority > foe.priority
                    || m.priority == foe.priority
                        && (side.stats[3] > other.stats[3]
                            || side.stats[3] == other.stats[3] && tie == 1);
                if !first {
                    self.hp = self.hp.saturating_sub(loss);
                    if self.hp == 0 {
                        return false;
                    }
                }
                let prior_order = observed;
                if !idle && m.priority == foe.priority {
                    observed = Some(first)
                }
                self.pp[i] -= 1;
                notes.remember(&v, i);
                notes.saw_our_attack = true;
                if let Some(boost) = stages.apply(m.id) {
                    assert!(self.setup);
                    if first && loss > 0 {
                        let def = if foe.kind <= 8 { 1 } else { 4 };
                        let actual = (loss * 1000 / boost.scale(stages, def, 1000)).max(1);
                        self.hp = self.hp.saturating_sub(actual);
                        last = Some((
                            foe.id,
                            if reply_roll / 16 == 0 && !matches!(foe.id, 49 | 69 | 82 | 101) {
                                actual.div_ceil(2)
                            } else {
                                actual
                            },
                        ));
                    }
                    if self.hp == 0 {
                        return false;
                    }
                    if stages.0[2] != boost.0[2] {
                        observed = None;
                    }
                    for index in 0..5 {
                        side.stats[index + 1] = boost.scale(stages, index, side.stats[index + 1]);
                    }
                    stages = boost;
                    notes.enemy_changed();
                    continue;
                }
                let success = m.accuracy == 0 || our_hit < u32::from(m.accuracy);
                notes.reported_miss = !success;
                if self.snorlax {
                    archive.saw_our_attack = true;
                    archive.reported_miss = !success;
                }
                if success {
                    let d = resolve(side, m, other, self.hp, &t.chart, our_roll).min(hp);
                    if wall && d == 0 {
                        // A blocked would-be hit produces the public message.
                        // Ordinary immunities (e.g. Normal vs Ghost) reveal nothing.
                        let plain = Actor {
                            ability: 0,
                            ..other
                        };
                        if resolve(side, m, plain, self.hp, &t.chart, our_roll) > 0 {
                            notes.record("FOE SHEDINJA AVOIDED DAMAGE WITH WONDER GUARD!");
                        }
                    }
                    hp -= d;
                    match m.id {
                        71 | 72 | 141 | 202 => self.hp = (self.hp + d / 2).min(side.stats[0]),
                        36 | 38 | 66 | 344 => self.hp = self.hp.saturating_sub(d / 3),
                        315 | 354 => side.stats[4] = (side.stats[4] / 2).max(1),
                        276 => {
                            side.stats[1] = side.stats[1] * 2 / 3;
                            side.stats[2] = side.stats[2] * 2 / 3
                        }
                        id if player::recharges(id) => recharge = d > 0,
                        _ => {}
                    }
                }
                if first && success && m.id == 252 {
                    seen = previous_seen;
                    last = previous_last;
                    observed = prior_order;
                }
                if hp > 0 && first && !(success && m.id == 252) {
                    self.hp = self.hp.saturating_sub(loss)
                }
                if self.hp == 0 {
                    return false;
                }
                if hp == 0 {
                    break;
                }
                if hp * 2 <= other.stats[0]
                    && let Some(use_text) = berry.take()
                {
                    hp = (hp + 10).min(other.stats[0]);
                    if use_text {
                        notes.record("FOE TARGET'S ORAN BERRY RESTORED HEALTH!");
                    }
                }
            }
            if hp > 0 {
                return false;
            }
            // The historic stress screens retain their original schedule.
            let gain = if let Some(xp) = &mut self.xp {
                frontier::gain(xp, self.actor.level, t.yields[species.id], level)
            } else if levels == RICK {
                if j == 0 { 2 } else { 1 }
            } else if levels == DOUG || levels == GYM && j % 2 == 1 {
                1
            } else {
                0
            };
            if gain > 0 {
                self.grow(gain);
                side = self.actor;
                for i in 0..5 {
                    side.stats[i + 1] = stages.scale(Default::default(), i, side.stats[i + 1]);
                }
            }
        }
        true
    }
}
#[derive(Copy, Clone, Default, Debug)]
struct ResultRow {
    survived: bool,
    med: bool,
    first: bool,
}
#[derive(Copy, Clone, Default)]
struct Score {
    total: u32,
    first: u32,
    wins: u32,
    med: u32,
    better: u32,
    worse: u32,
}
impl Score {
    fn add(&mut self, r: ResultRow, b: ResultRow) {
        self.total += 1;
        self.first += u32::from(r.first);
        self.wins += u32::from(r.survived);
        self.med += u32::from(r.survived && r.med);
        self.better += u32::from(r.survived && !b.survived);
        self.worse += u32::from(!r.survived && b.survived)
    }
    fn merge(&mut self, b: Self) {
        self.total += b.total;
        self.first += b.first;
        self.wins += b.wins;
        self.med += b.med;
        self.better += b.better;
        self.worse += b.worse
    }
}
fn forest(mut p: Lead, t: &Tables, key: u64, budget: usize, save: bool) -> ResultRow {
    if !p.block(t, RICK, key ^ 0x994a, budget, save) {
        return ResultRow::default();
    }
    if p.hp * 10 < p.actor.stats[0] * 9 {
        p.center()
    }
    let survived = p.block(t, DOUG, key ^ 0x7087, budget, save);
    ResultRow {
        first: true,
        survived,
        med: p.med,
    }
}
fn pewter(
    mut p: Lead,
    t: &Tables,
    key: u64,
    budget: usize,
    gain: Option<u32>,
    save: bool,
) -> ResultRow {
    if let Some(n) = gain {
        if !p.block(t, RIVAL, key ^ 0xc25f, budget, save) {
            return ResultRow::default();
        }
        p.grow(n);
        p.center()
    }
    let survived = p.block(t, GYM, key ^ 0x5a81, budget, false);
    ResultRow {
        first: true,
        survived,
        med: p.med,
    }
}
fn bst(s: &Species) -> u32 {
    s.base.iter().map(|&x| u32::from(x)).sum()
}
fn sample(t: &Tables, id: u64, budget: usize, tot: &mut [Score; 15]) {
    let mut g = Dice(id);
    let mut s = g.draw(&t.species);
    while !s.eligible() {
        s = g.draw(&t.species)
    }
    let lvl = 7 + g.get(3);
    let starter = Lead::new(&mut g, t, s, lvl);
    let base = forest(starter.clone(), t, id, budget, false);
    tot[0].add(base, base);
    let saving = forest(starter.clone(), t, id, budget, true);
    tot[1].add(saving, base);
    let mut w = Dice(id ^ 0xa1ee9f7);
    let mut wild = w.draw(&t.species);
    while !wild.eligible() || bst(wild) < 470 {
        wild = w.draw(&t.species)
    }
    let newlvl = 8 + w.get(3);
    let capture_roll = w.get(100);
    let caught = capture_roll < 55;
    let exposure = w.get(100);
    let alt = if exposure < if starter.actor.stats[3] < 13 { 18 } else { 6 } {
        ResultRow::default()
    } else if caught {
        forest(Lead::new(&mut w, t, wild, newlvl), t, id, budget, false)
    } else {
        base
    };
    tot[2].add(alt, base);
    let me = starter.actor;
    let score = player::checkpoint_strength(me, &starter.moves, &t.chart);
    for (i, limit) in [20000, 45000, 90000, 180000].into_iter().enumerate() {
        tot[3 + i].add(if score < limit { alt } else { base }, base);
    }
    let hostile = if exposure < if me.stats[3] < 13 { 45 } else { 25 } {
        ResultRow::default()
    } else if capture_roll < 30 {
        alt
    } else {
        base
    };
    tot[11].add(if score < 20000 { hostile } else { base }, base);
    tot[12].add(if score < 45000 { hostile } else { base }, base);
    let weak = me.stats[3] >= 10
        && (me.stats[0] < 19
            || me.stats[1].max(me.stats[4]) < 10
            || !starter.moves.iter().any(|m| {
                player::legal(m, me.ability, false)
                    && m.power >= 55
                    && player::accuracy(m, me.ability) >= 75
            }));
    tot[13].add(if weak { alt } else { base }, base);
    tot[14].add(if weak { hostile } else { base }, base);
    let mut g = Dice(id ^ 0xb5112);
    let mut s = g.draw(&t.species);
    while !s.eligible() || bst(s) < 440 {
        s = g.draw(&t.species)
    }
    let mut runner = Lead::new(&mut g, t, s, 18);
    runner.med = g.get(2) == 1;
    let skip = pewter(runner.clone(), t, id, budget, None, false);
    tot[7].add(skip, skip);
    for (i, (gain, save)) in [(1, false), (2, false), (1, true)].into_iter().enumerate() {
        let q = pewter(runner.clone(), t, id, budget, Some(gain), save);
        tot[8 + i].add(q, skip);
    }
}
pub(super) fn opening(t: &Tables, n: u64, budget: usize, offset: u64, mode: &str) -> Result<()> {
    let smart = mode != "opening";
    if !(96..=16384).contains(&budget) {
        return Err("invalid opening budget".into());
    }
    let workers = thread::available_parallelism()
        .map_or(1, |n| n.get())
        .min(80) as u64;
    let mut totals = [Score::default(); 4];
    let start = std::time::Instant::now();
    thread::scope(|scope| {
        let mut jobs = vec![];
        for k in 0..workers {
            jobs.push(scope.spawn(move || {
                let mut tally = [Score::default(); 4];
                for j in (k..n).step_by(workers as usize) {
                    let key = offset + j;
                    let mut g = Dice(key);
                    let mut s = g.draw(&t.species);
                    while !s.eligible() {
                        s = g.draw(&t.species)
                    }
                    let skill = *g.draw(&[14, 74, 97, 111, 133, 294, 339, 347, 349]);
                    for band in 0..2 {
                        let lvl = if band == 0 { 5 } else { 7 + g.get(3) };
                        let mut runner = Lead::new(&mut g, t, s, lvl);
                        runner.moves[3] = t.public[skill - 1].clone();
                        runner.pp[3] = u32::from(runner.moves[3].pp);
                        runner.med = band == 1;
                        let eval = |mut p: Lead| {
                            if band == 0 {
                                let survived = p.block(t, &[8], key ^ 0xaf43, budget, false);
                                ResultRow {
                                    survived,
                                    med: false,
                                    first: survived,
                                }
                            } else {
                                forest(p, t, key ^ 0xa751, budget, mode.ends_with("-save"))
                            }
                        };
                        let potion = mode.starts_with("potion-");
                        let berry = mode.starts_with("berry-");
                        runner.setup = smart;
                        runner.smart_bench = smart;
                        runner.smart_plan = potion || (berry && band == 1);
                        runner.berry_observation = berry.then_some(false);
                        runner.shift = matches!(
                            mode,
                            "smart-shift" | "shift-save" | "potion-shift-save" | "berry-shift-save"
                        );
                        let base = eval(runner.clone());
                        runner.setup = true;
                        runner.smart_plan = smart && (!berry || band == 1);
                        runner.berry_observation = berry.then_some(true);
                        runner.fresh_heal = potion;
                        let setup = eval(runner);
                        tally[band * 2].add(base, base);
                        tally[band * 2 + 1].add(setup, base);
                    }
                }
                tally
            }));
        }
        for job in jobs {
            for (a, b) in totals.iter_mut().zip(job.join().unwrap()) {
                a.merge(b)
            }
        }
    });
    println!(
        "Paired lab + Forest: 3 attacks and one public boost; n={n} each, budget={budget}, offset={offset}, elapsed={:?}",
        start.elapsed()
    );
    let names = if mode.starts_with("berry-") {
        ["lab net", "lab clean", "Forest net", "Forest clean"]
    } else if mode.starts_with("potion-") {
        [
            "lab control",
            "lab control (repeat)",
            "Forest reserve",
            "Forest fresh target",
        ]
    } else if smart {
        [
            "lab pressure",
            "lab Smart",
            "Forest pressure",
            "Forest Smart",
        ]
    } else {
        ["lab attacks", "lab setup", "Forest attacks", "Forest setup"]
    };
    println!("model={mode}");
    for (name, s) in names.into_iter().zip(totals) {
        assert_eq!(u64::from(s.total), n);
        println!(
            "{name} first={} through={} with-potion={} gains={} losses={}",
            s.first, s.wins, s.med, s.better, s.worse
        )
    }
    Ok(())
}
/// Compare predictors on the locked Pewter window, not isolated first hits.
/// Keep the runner, medicine, opponent selection rule and indexed dice fixed.
/// No leader setup. Pressure and Smart may both use earlier observed replies.
pub(super) fn gym_probe(t: &Tables, n: u64, budget: usize, offset: u64, mode: &str) -> Result<()> {
    let shift = mode.ends_with("-shift");
    let spend = mode.starts_with("spend-");
    let carry = spend || mode.starts_with("carry-");
    if !(192..=12288).contains(&budget) || offset.checked_add(n).is_none() {
        return Err("bad Pewter probe range".into());
    }
    let workers = thread::available_parallelism()
        .map_or(1, |n| n.get())
        .min(76) as u64;
    let mut totals = [Score::default(); 4];
    let now = std::time::Instant::now();
    thread::scope(|s| {
        let jobs = (0..workers)
            .map(|i| {
                s.spawn(move || {
                    let mut scores = [Score::default(); 4];
                    for at in (i..n).step_by(workers as usize) {
                        let key = offset + at;
                        let mut g = Dice(key);
                        let mut species = g.draw(&t.species);
                        while !species.eligible() || bst(species) < 420 {
                            species = g.draw(&t.species);
                        }
                        let level = 18 + g.get(3);
                        let mut runner = Lead::new(&mut g, t, species, level);
                        runner.med = spend || g.get(2) == 1;
                        runner.spend_probe = spend;
                        runner.smart_bench = true;
                        runner.shift = shift;
                        let idx = 2 * usize::from(runner.med);
                        let eval = |mut p: Lead| {
                            // A fresh send-out at the boundary but *not* a heal.
                            let survived = p.block(t, GYM, key ^ 0xa2c9fb, budget, false);
                            ResultRow {
                                survived,
                                med: p.med,
                                first: p.past_camper,
                            }
                        };
                        let old = eval(runner.clone());
                        runner.smart_plan = !carry;
                        runner.gym_value = carry;
                        let new = eval(runner);
                        scores[idx].add(old, old);
                        scores[idx + 1].add(new, old);
                    }
                    scores
                })
            })
            .collect::<Vec<_>>();
        for job in jobs {
            for (dst, src) in totals.iter_mut().zip(job.join().unwrap()) {
                dst.merge(src);
            }
        }
    });
    assert_eq!(totals[0].total + totals[2].total, n as u32);
    println!(
        "Pewter planner probe n={n} budget={budget} offset={offset} mode={mode} shift={shift} carry={carry} elapsed={:?}",
        now.elapsed()
    );
    for (i, s) in totals.into_iter().enumerate() {
        println!(
            "potion={} challenger={} trials={} camper={} gym={} with-potion={} gains={} losses={}",
            i / 2,
            i % 2,
            s.total,
            s.first,
            s.wins,
            s.med,
            s.better,
            s.worse
        );
    }
    Ok(())
}
pub(super) fn lesson(t: &Tables, n: u64, budget: usize, offset: u64) -> Result<()> {
    if !(192..=12288).contains(&budget) || offset.checked_add(n).is_none() {
        return Err("bad lesson dimensions".into());
    }
    let workers = thread::available_parallelism()
        .map_or(1, |v| v.get())
        .min(48) as u64;
    let mut totals = [Score::default(); 8];
    let start = std::time::Instant::now();
    thread::scope(|scope| {
        let jobs = (0..workers)
            .map(|idx| {
                scope.spawn(move || {
                    let mut group = [Score::default(); 8];
                    for i in (idx..n).step_by(workers as usize) {
                        let key = offset + i;
                        let mut g = Dice(key);
                        let mut s = g.draw(&t.species);
                        while !s.eligible() {
                            s = g.draw(&t.species);
                        }
                        let lvl = 7 + g.get(3);
                        let mut p = Lead::new(&mut g, t, s, lvl);
                        p.smart_bench = true;
                        p.smart_plan = true;
                        p.setup = true;
                        let rage = &t.public[81];
                        assert_eq!(rage.id, 82);
                        for m in &mut p.moves {
                            while m.id == 82 {
                                *m = g.draw(&t.moves).clone();
                            }
                        }
                        let offer = p.moves[0].clone();
                        for (band, new) in [rage, &offer].into_iter().enumerate() {
                            if band == 1 {
                                p.moves[0] = rage.clone();
                            }
                            p.center();
                            let old = player::learn(p.actor, &p.moves, new, &t.chart);
                            let candidate = player::fixed_lesson(p.actor, &p.moves, new, &t.chart);
                            for shift in 0..=1 {
                                let eval = |slot: Option<usize>| {
                                    let mut lead = p.clone();
                                    if let Some(j) = slot {
                                        lead.moves[j] = new.clone();
                                        lead.center();
                                    }
                                    lead.shift = shift != 0;
                                    forest(lead, t, key ^ 0x93feb3, budget, true)
                                };
                                let baseline = eval(old);
                                let test = if old == candidate {
                                    baseline
                                } else {
                                    eval(candidate)
                                };
                                let at = band * 4 + shift * 2;
                                group[at].add(baseline, baseline);
                                group[at + 1].add(test, baseline);
                            }
                        }
                    }
                    group
                })
            })
            .collect::<Vec<_>>();
        for job in jobs {
            for (a, b) in totals.iter_mut().zip(job.join().unwrap()) {
                a.merge(b);
            }
        }
    });
    for (i, x) in totals.into_iter().enumerate() {
        assert_eq!(u64::from(x.total), n);
        println!(
            "mode={} shift={} new={} first={} through={} left={} gains={} losses={}",
            ["offer", "retain"][i / 4],
            i / 2 % 2,
            i % 2,
            x.first,
            x.wins,
            x.med,
            x.better,
            x.worse
        );
    }
    println!(
        "n={n} budget={budget} offset={offset} elapsed={:?}",
        start.elapsed()
    );
    Ok(())
}
pub(super) fn evaluate(tab: &Tables, n: u64, budget: usize, offset: u64) -> Result<()> {
    if !(96..=16384).contains(&budget) {
        return Err("invalid policy budget".into());
    }
    let w = thread::available_parallelism()
        .map_or(1, |v| v.get())
        .min(80) as u64;
    let mut scores = [Score::default(); 15];
    let t = std::time::Instant::now();
    thread::scope(|scope| {
        let mut jobs = vec![];
        for k in 0..w {
            jobs.push(scope.spawn(move || {
                let mut tot = [Score::default(); 15];
                for i in (k..n).step_by(w as usize) {
                    sample(tab, offset + i, budget, &mut tot)
                }
                tot
            }));
        }
        for j in jobs {
            for (a, b) in scores.iter_mut().zip(j.join().unwrap()) {
                a.merge(b)
            }
        }
    });
    println!(
        "Synthetic checkpoint pairs, n={n}, budget={budget}, offset={offset}, elapsed={:?}",
        t.elapsed()
    );
    for (name, s) in [
        "Forest keep",
        "Forest reserve Potion",
        "Forest scout",
        "Scout <20k",
        "Scout <45k",
        "Scout <90k",
        "Scout <180k",
        "Pewter skip",
        "Rival +1",
        "Rival +2",
        "Rival +1 reserve Potion",
        "Harsh scout <20k",
        "Harsh scout <45k",
        "Approx old scout",
        "Harsh approx old scout",
    ]
    .into_iter()
    .zip(scores)
    {
        assert_eq!(u64::from(s.total), n);
        println!(
            "{name}: first={} through={} with-med={} gains={} losses={}",
            s.first, s.wins, s.med, s.better, s.worse
        );
    }
    Ok(())
}
