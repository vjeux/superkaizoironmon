//! Belief search. Only public observations and stock mechanics cross this API.
//! The tree is keyed by action/observation history, never by a sampled world.
//! Root sequential halving shares synthetic draws across candidates. Deeper
//! nodes use UCB with a public heuristic prior. No save/load or emulation.
use super::setup::Stages;
use super::{Name, Notes, View, accuracy, damage, power};
use crate::{
    rom::{Chart, Move},
    scout::Actor,
};
mod calibration;
mod crash;
mod delayed;
pub(crate) use delayed::{Clock, Delayed};
mod gym;
mod hiding;
#[cfg(test)]
mod jolteon;
mod opponent;
mod perish;
pub(crate) use perish::Countdown;
mod reserve;
pub(crate) mod smart;
use super::setup;
use opponent::Attack;
pub use opponent::Pool;
use std::collections::HashMap;
const BAG: usize = 4;
const CURE: usize = 5;
const N: usize = 6;
const HORIZON: usize = 9;
#[derive(Clone, Copy, Default, Debug)]
struct Edge {
    sum: i64,
    n: u32,
    won: u32,
    dead: u32,
}
impl Edge {
    fn add(&mut self, v: i32, p: Position) {
        self.sum += i64::from(v);
        self.n += 1;
        // Resource scoring must not redefine the combat outcome. In a
        // locked block even a narrow KO can have poor continuation value.
        self.won += u32::from(p.hp > 0 && p.enemy == 0);
        self.dead += u32::from(p.hp == 0)
    }
    fn mean(self) -> i32 {
        (self.sum / i64::from(self.n.max(1))) as i32
    }
}
#[derive(Clone, Copy, Default)]
struct Node {
    edges: [Edge; N],
    visits: u32,
}
#[derive(Clone, Copy, Debug)]
pub struct Replica {
    pub source_base: [u8; 6],
    pub stats: [u32; 5],
    pub types: [u8; 2],
    pub ability: u8,
}
impl Replica {
    fn apply(self, foe: &mut Actor) {
        // Retain the original hypothetical HP and the observed foe level.
        foe.stats[1..].copy_from_slice(&self.stats);
        foe.types = self.types;
        foe.ability = self.ability;
    }
}
#[test]
fn transform_copies_stats_but_neither_hp_nor_level() {
    let form = Replica {
        source_base: [85; 6],
        stats: [149, 41, 110, 46, 36],
        types: [11, 11],
        ability: 18,
    };
    let mut foe = Actor {
        stats: [116, 77, 77, 77, 77, 77],
        types: [0; 2],
        ability: 0,
        level: 36,
    };
    form.apply(&mut foe);
    assert_eq!(foe.stats, [116, 149, 41, 110, 46, 36]);
    assert_eq!(foe.level, 36);
    assert_eq!(foe.types, [11; 2]);
    assert_eq!(foe.ability, 18);
}
#[derive(Clone, Copy, Debug, Default)]
pub struct Context {
    #[cfg(test)]
    pub omit_crash: bool,
    #[cfg(test)]
    pub test_bag_price: Option<i32>,
    pub replica: Option<Replica>,
    pub heal: u32,
    pub stages: Stages,
    pub reserves: u8,
    /// Offline ablation only. Live settings remain frozen pending validation.
    pub forest_carry: bool,
    pub forest_sets: bool,
    // Exact number of subsequent forced opponents in the fixed Pewter
    // block. Zero selects the baseline (also used outside that block).
    pub gym_tail: u8,
    pub post_ko_residual: bool,
    pub storm_ticks: [u8; 2],
    pub delayed: Option<Delayed>,
    pub perish: Countdown,
    /// Use a prior clean bar delta to constrain hypothetical same-class bulk.
    pub share_hits: bool,
    pub pp_reserve: bool,
    pub runner_bst: u16,
    pub repeat_id: Option<usize>,
    /// Public move and observed direct HP loss, never an opposing stat.
    pub priority_hit: Option<(usize, u32)>,
    pub can_setup: bool,
    pub ohko_risk: bool,
    pub last_physical: Option<bool>,
    pub repeat_accuracy: Option<u32>,
    pub full_restore: bool,
    pub immobilized: bool,
    pub asleep: bool,
    pub reflect: bool,
    pub roots: bool,
    pub weather: Option<u8>,
    pub recharge: bool,
    pub solar_release: bool,
    pub evasion: i8,
    pub speed_stage: i8,
    pub accuracy_drop: u8,
    pub psywave: bool,
    pub poisoned: bool,
    pub first_turn: bool,
    pub mask: u8,
    pub burn: bool,
    pub paralyzed: bool,
    pub foe_paralyzed: bool,
    pub foe_frozen: bool,
    pub foe_confused: bool,
    pub own_confused: bool,
    pub smart: bool,
    pub seen_faster: Option<bool>,
}
#[derive(Debug)]
pub struct Search {
    /// Offline stratification only; not the party or badge probability.
    pub favored_move: Option<bool>,
    pub first: usize,
    pub second: Option<usize>,
    pub nodes: usize,
    pub transitions: usize,
    pub report: String,
}
#[derive(Clone, Copy, Default)]
struct Position {
    hp: u32,
    enemy: u32,
    pp: [u8; 4],
    used: bool,
    cured: bool,
    asleep: bool,
    paralyzed: bool,
    frozen: bool,
    weak: u8,
    smoke: u8,
    slower: u8,
    drop: [u8; 2],
    def_drop: [u8; 2],
    poison: bool,
    confused: bool,
    own_confused: bool,
    charged: u8,
    recover: bool,
    guard: u8,
    screen: u8,
    elapsed: u8,
    stages: Stages,
}
#[derive(Clone, Copy)]
struct World {
    foe: Actor,
    hit: u32,
    physical: bool,
    faster: bool,
    reply_acc: u32,
    moves: Option<[Attack; 4]>,
    selected: Attack,
}
#[derive(Clone, Copy)]
struct Draw(u64);
impl Draw {
    fn at(self, t: usize, lane: u64) -> u32 {
        let mut z = (self.0 + 1).wrapping_mul(0x9e3779b97f4a7c15)
            ^ ((t as u64 + 1) * 0x23a7d133)
            ^ (lane * 0xa33589d5);
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58476d1ce4e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d049bb133111eb);
        ((z ^ (z >> 31)) >> 32) as u32
    }
}
// A stress mixture, not a prediction of the hidden AI action. Use only
// repeatable priority hits the player has observed on this opponent.
// Draw the same lane for every root action. Never look at our picked slot.
fn priority_reply(evidence: Option<(usize, u32)>, hp: u32, roll: u32) -> Option<Attack> {
    let (id, loss) = evidence?;
    if !matches!(id, 98 | 183 | 245)
        || loss == 0
        || !roll.is_multiple_of(if hp <= loss { 2 } else { 4 })
    {
        return None;
    }
    Some(Attack {
        id,
        hit: (loss * 100).div_ceil(92),
        priority: 1,
        physical: true,
        acc: 100,
        ..Default::default()
    })
}
#[test]
fn known_priority_can_intercept_a_certain_finish() {
    // A synthetic fast lead with 5 HP versus a nearly empty bar. The
    // opponent last used an ordinary attack but previously hit for ten
    // with Mach Punch. A normal attack does not outspeed that line.
    let m = |id, priority, power| Move {
        id,
        power,
        kind: 0,
        accuracy: 100,
        priority,
        pp: 10,
        ..Default::default()
    };
    let v = View {
        mine: Actor {
            level: 42,
            types: [0, 0],
            ability: 0,
            stats: [105, 155, 82, 133, 156, 50],
        },
        hp: 5,
        moves: [m(34, 0, 85), m(98, 1, 40), Move::default(), Move::default()],
        pp: [10, 10, 0, 0],
        foe: crate::rom::Species {
            id: 15,
            base: [65, 80, 40, 75, 45, 80],
            types: [6, 3],
            ..Default::default()
        },
        level: 30,
        pixels: 1,
        lab: false,
        disabled: 0,
        last_forbidden: 0,
        long_window: false,
    };
    let notes = Notes {
        incoming: 30,
        ..Default::default()
    };
    let opts = Context {
        mask: 3,
        seen_faster: Some(true),
        repeat_id: Some(69),
        ..Default::default()
    };
    let chart = [[10; 18]; 18];
    let run = |ctx| search(&v, &notes, &chart, ctx, 12288).unwrap();
    let normal = run(opts);
    let quick = run(Context {
        priority_hit: Some((183, 10)),
        ..opts
    });
    println!("ordinary: {}; priority: {}", normal.report, quick.report);
    assert_eq!(quick.first, 1);
    assert!(normal.report.contains("1:n=6144,"));
    assert!(normal.report.contains("clear=6144,ko=0 2:"));
    assert!(!quick.report.contains("clear=6144,ko=0 2:"));
    assert!(quick.report.ends_with("clear=6144,ko=0"));
    assert!(priority_reply(None, 5, 0).is_none());
    assert!(priority_reply(Some((252, 20)), 5, 0).is_none());
    assert!(priority_reply(Some((183, 10)), 5, 1).is_none());
}
#[test]
fn search_requires_an_explicit_low_bst_for_power_after_lab() {
    let v = View {
        mine: Actor {
            level: 8,
            stats: [30, 18, 11, 14, 8, 16],
            ability: 37,
            types: [11, 11],
        },
        hp: 14,
        moves: [
            Move {
                id: 155,
                kind: 4,
                power: 50,
                accuracy: 90,
                pp: 10,
                ..Default::default()
            },
            Move::default(),
            Move::default(),
            Move::default(),
        ],
        pp: [10, 0, 0, 0],
        foe: crate::rom::Species {
            id: 1,
            base: [45, 49, 49, 45, 65, 65],
            types: [12, 3],
            ..Default::default()
        },
        level: 9,
        pixels: 37,
        lab: false,
        disabled: 0,
        last_forbidden: 0,
        long_window: false,
    };
    let plan = |runner_bst| {
        search(
            &v,
            &Notes::default(),
            &[[10; 18]; 18],
            Context {
                mask: 1,
                runner_bst,
                ..Default::default()
            },
            1536,
        )
        .map(|p| p.first)
    };
    assert_eq!(plan(0), None);
    assert_eq!(plan(320), Some(0));
    assert_eq!(plan(450), None);
}
// Probe only: a narrow KO with another forced opponent is less useful
// than one immediately followed by a legal Center trip. Full health gets
// no bonus. The cap limits the discount when two foes remain.
fn carry_cost(hp: u32, max: u32, left: u8) -> i32 {
    let weight = match left {
        0 => 0,
        1 => 4800,
        _ => 6400,
    };
    (weight * max.saturating_sub(hp) / max.max(1)) as i32
}
#[test]
fn carry_cost_is_only_for_forced_send_outs() {
    assert_eq!(carry_cost(1, 32, 0), 0);
    assert_eq!(carry_cost(32, 32, 2), 0);
    assert_eq!(carry_cost(8, 32, 1), 3600);
    assert_eq!(carry_cost(8, 32, 2), 4800);
    for hp in 1..41 {
        assert!(carry_cost(hp, 41, 2) > carry_cost(hp + 1, 41, 2));
    }
}
fn sleep(id: usize) -> bool {
    matches!(id, 47 | 79 | 95 | 142 | 320)
}
fn charge(id: usize) -> bool {
    matches!(id, 13 | 76 | 91 | 130 | 143 | 340)
}
fn effective(m: &Move) -> bool {
    m.power > 0 || matches!(m.id, 49 | 69 | 82 | 101 | 162 | 283)
}
fn return_damage(id: usize, physical: bool, hit: u32, types: [u8; 2]) -> u32 {
    match id {
        68 if physical && !types.contains(&7) => hit * 2,
        243 if !physical && !types.contains(&17) => hit * 2,
        _ => 0,
    }
}
#[test]
fn only_return_damage_from_the_matching_class() {
    assert_eq!(return_damage(243, true, 14, [13, 13]), 0);
    assert_eq!(return_damage(68, true, 14, [13, 13]), 28);
    assert_eq!(return_damage(243, false, 9, [13, 13]), 18);
    assert_eq!(return_damage(243, false, 9, [17, 3]), 0);
    assert_eq!(return_damage(68, true, 9, [7, 3]), 0);
    assert_eq!(return_damage(68, true, 0, [13, 13]), 0);
}
fn ineffective_status(id: usize, types: [u8; 2]) -> bool {
    match id {
        86 => types.contains(&4),
        77 | 92 => types.contains(&3) || types.contains(&8),
        261 => types.contains(&10),
        _ => false,
    }
}
#[test]
fn status_immunities_are_move_specific() {
    assert!(ineffective_status(86, [10, 4]));
    assert!(!ineffective_status(137, [10, 4]));
    assert!(ineffective_status(92, [8, 2]));
    assert!(ineffective_status(261, [10, 10]));
    assert!(!ineffective_status(60, [10, 4]));
}
#[test]
fn no_spit_up_without_stockpile() {
    let mut n = Notes::default();
    n.record("SPINDA USED SPIT UP!");
    n.record("BUT IT FAILED TO SPIT UP A THING!");
    assert!(n.reported_miss);
    assert!(!supported(&Move {
        id: 255,
        power: 100,
        ..Default::default()
    }));
    assert!(supported(&Move {
        id: 311,
        power: 50,
        ..Default::default()
    }));
    assert!(supported(&Move {
        id: 134,
        ..Default::default()
    }));
}
fn supported(m: &Move) -> bool {
    (effective(m)
        && !matches!(
            m.id,
            117 | 173 | 255 | 264 | 283 | 329 | 12 | 32 | 90 | 206 | 353
        ))
        || sleep(m.id)
        || matches!(m.id, 81 | 178 | 184)
        || matches!(
            m.id,
            28 | 108
                | 134
                | 148
                | 39
                | 43
                | 45
                | 48
                | 77
                | 78
                | 86
                | 92
                | 103
                | 109
                | 113
                | 115
                | 137
                | 204
                | 261
                | 313
                | 319
                | 321
        )
}
fn spark_and_ice(p: &mut Position, id: usize, user: u8, target: Actor, sun: bool, roll: u32) {
    if p.poison || p.asleep || p.paralyzed || p.frozen || target.ability == 19 {
        return;
    }
    let grace = if user == 32 { 2 } else { 1 };
    let chance = match id {
        34 | 87 | 122 | 209 | 225 | 340 => 30,
        9 | 84 | 85 => 10,
        192 => 100,
        _ => 0,
    };
    if target.ability != 7 && roll < chance * grace {
        p.paralyzed = true;
    }
    if matches!(id, 8 | 58 | 59 | 181)
        && !sun
        && !target.types.contains(&15)
        && target.ability != 40
        && roll < 10 * grace
    {
        p.frozen = true;
    }
}
#[test]
fn denied_turns_are_conditional() {
    let mut foe = Actor {
        stats: [20; 6],
        level: 8,
        types: [0; 2],
        ability: 0,
    };
    for (id, ability, expected) in [
        (209, 0, 30),
        (209, 32, 60),
        (8, 0, 10),
        (85, 0, 10),
        (350, 0, 0),
    ] {
        let mut hits = 0;
        for roll in 0..100 {
            let mut p = Position::default();
            spark_and_ice(&mut p, id, ability, foe, false, roll);
            hits += u32::from(p.paralyzed || p.frozen);
        }
        assert_eq!(hits, expected);
    }
    foe.ability = 19;
    let mut p = Position::default();
    spark_and_ice(&mut p, 209, 0, foe, false, 0);
    assert!(!p.paralyzed);
    foe.ability = 0;
    spark_and_ice(&mut p, 8, 0, foe, true, 0);
    assert!(!p.frozen);
}
fn secondary_odds(id: usize, user: u8, foe: u8, first: bool) -> (u32, u32) {
    if foe == 19 {
        return (0, 0);
    }
    let flinch = if !first || foe == 39 {
        0
    } else {
        match id {
            23 | 27 | 29 | 44 | 143 | 157 | 302 | 310 => 30,
            239 => 20,
            125 | 158 | 326 => 10,
            252 => 100,
            _ => 0,
        }
    };
    let confuse = if foe == 20 {
        0
    } else {
        match id {
            60 | 93 | 324 => 10,
            146 | 352 => 20,
            223 => 100,
            _ => 0,
        }
    };
    let grace = if user == 32 { 2 } else { 1 };
    ((flinch * grace).min(100), (confuse * grace).min(100))
}
#[test]
fn stomp_needs_tempo_water_pulse_does_not() {
    assert_eq!(secondary_odds(23, 0, 0, true), (30, 0));
    assert_eq!(secondary_odds(23, 0, 0, false), (0, 0));
    assert_eq!(secondary_odds(23, 32, 0, true), (60, 0));
    assert_eq!(secondary_odds(23, 0, 39, true), (0, 0));
    assert_eq!(secondary_odds(352, 0, 0, false), (0, 20));
    assert_eq!(secondary_odds(352, 0, 20, false), (0, 0));
    assert_eq!(secondary_odds(352, 0, 19, true), (0, 0));
}
fn slow_after_hit(id: usize, ability: u8, bonus: bool, coin: u32) -> u8 {
    if matches!(ability, 29 | 73) {
        return 0;
    }
    match id {
        81 => 1,
        178 | 184 => 2,
        196 | 317 | 341 if ability != 19 => 1,
        61 | 132 | 145 if ability != 19 && coin < if bonus { 20 } else { 10 } => 1,
        _ => 0,
    }
}
fn slowed(speed: u32, base: i8, drops: u8) -> u32 {
    let mut root = Stages::default();
    root.0[2] = base;
    let mut next = root;
    next.0[2] = (base - drops as i8).max(-6);
    next.scale(root, 2, speed)
}
#[test]
fn slower_replies_after_rock_tomb() {
    assert_eq!(slow_after_hit(317, 0, false, 99), 1);
    assert_eq!(slow_after_hit(317, 19, false, 0), 0);
    assert_eq!(slow_after_hit(178, 0, false, 0), 2);
    assert_eq!(slowed(18, 0, 1), 12);
    assert_eq!(slowed(24, 2, 2), 12);
    assert_eq!(slowed(3, -6, 1), 3);
}
fn poison_chance(id: usize, ability: u8) -> u32 {
    let n = match id {
        123 => 40,
        124 | 188 => 30,
        _ => 0,
    };
    if ability == 32 { 2 * n } else { n }
}
#[test]
fn smog_has_its_own_secondary_chance() {
    assert_eq!(poison_chance(123, 3), 40);
    assert_eq!(poison_chance(123, 32), 80);
    assert_eq!(poison_chance(188, 0), 30);
}
fn strikes(id: usize, roll: u32) -> u32 {
    match id {
        24 | 41 | 155 => 2,
        3 | 4 | 31 | 42 | 131 | 140 | 154 | 198 | 292 | 331 | 333 | 350 => {
            [2, 2, 2, 3, 3, 3, 4, 5][(roll % 8) as usize]
        }
        _ => 1,
    }
}
#[test]
fn bone_rush_and_fixed_pairs() {
    assert_eq!(
        (0..8).map(|i| strikes(198, i)).collect::<Vec<_>>(),
        [2, 2, 2, 3, 3, 3, 4, 5]
    );
    assert_eq!(strikes(155, 7), 2);
    assert_eq!(strikes(5, 7), 1);
}
fn reply_accuracy(base: u32, drops: u8) -> u32 {
    base * 3 / (3 + u32::from(drops.min(6)))
}
#[test]
fn smoke_stacks_but_caps() {
    assert_eq!(reply_accuracy(100, 0), 100);
    assert_eq!(reply_accuracy(100, 1), 75);
    assert_eq!(reply_accuracy(100, 2), 60);
    assert_eq!(reply_accuracy(100, 7), 33);
    assert!(supported(&Move {
        id: 108,
        ..Default::default()
    }));
}
fn aim(m: &Move, ability: u8, evasion: i8) -> u32 {
    if evasion == 0
        || Stages::default().apply(m.id).is_some()
        || m.accuracy == 0
        || matches!(m.id, 113 | 115 | 233 | 332 | 185 | 129 | 325 | 351)
    {
        return accuracy(m, ability);
    }
    let base = u32::from(m.accuracy);
    let n = u32::from(evasion.unsigned_abs());
    let scaled = if evasion > 0 {
        base * 3 / (3 + n)
    } else {
        base * (3 + n) / 3
    };
    match ability {
        14 => (scaled * 13 / 10).min(100),
        55 if m.kind <= 8 => (scaled * 4 / 5).min(100),
        _ => scaled.min(100),
    }
}
#[test]
fn minimize_changes_accuracy() {
    let m = Move {
        id: 152,
        accuracy: 85,
        ..Default::default()
    };
    assert_eq!(aim(&m, 0, 1), 63);
    assert_eq!(aim(&m, 14, 1), 81);
    assert_eq!(aim(&m, 0, 0), 85);
}
// The shared calculator uses Drizzle/Drought as entry-weather defaults. Set
// the weather on a damage-only copy for Fire and Water, retaining suppressors
// and the actual combatants for all ability-dependent selection logic.
fn field_damage(
    m: &Move,
    power: u8,
    mut me: Actor,
    foe: Actor,
    chart: &Chart,
    weather: Option<u8>,
) -> u32 {
    if let Some(w) = weather
        && matches!(m.kind, 10 | 11)
        && !matches!(me.ability, 13 | 77)
    {
        me.ability = w;
    }
    damage(m, power, me, foe, chart)
}
#[test]
fn weather_changes_water_but_not_physical_attack() {
    let me = Actor {
        stats: [25, 20, 19, 18, 18, 13],
        level: 7,
        ability: 2,
        types: [11, 11],
    };
    let mut foe = me;
    foe.types = [10, 1];
    foe.ability = 0;
    let mut m = Move {
        id: 61,
        kind: 11,
        power: 65,
        ..Default::default()
    };
    let chart = [[10; 18]; 18];
    let calc = |m: &Move, w| field_damage(m, m.power, me, foe, &chart, w);
    assert!(calc(&m, None) > calc(&m, Some(0)));
    assert!(calc(&m, Some(0)) > calc(&m, Some(70)));
    m.kind = 3;
    assert_eq!(calc(&m, None), calc(&m, Some(70)));
}
fn roots(hp: u32, max: u32) -> u32 {
    if hp == 0 {
        0
    } else {
        (hp + (max / 16).max(1)).min(max)
    }
}
#[test]
fn ingrain_heals_only_survivors() {
    assert_eq!(roots(0, 33), 0);
    assert_eq!(roots(32, 33), 33);
    assert_eq!(roots(20, 33), 22);
    assert_eq!(roots(1, 12), 2);
}
fn confusion_check(p: &mut Position, me: Actor, base: Stages, end: u32, coin: u32) -> bool {
    if !p.own_confused {
        return false;
    }
    // Unknown duration: approximate recovery, never read the countdown.
    if end % 100 < 28 {
        p.own_confused = false;
        return false;
    }
    if coin % 2 == 1 {
        return false;
    }
    let atk = stage(p.stages.scale(base, 0, me.stats[1]), p.drop[0]);
    let def = p.stages.scale(base, 1, me.stats[2]);
    let loss = (me.level * 2 / 5 + 2) * 40 * atk / def / 50 + 2;
    p.hp = p.hp.saturating_sub(loss);
    true
}
#[test]
fn confusion_can_deny_our_hit_without_spending_pp() {
    let mut p = Position {
        hp: 17,
        own_confused: true,
        pp: [29; 4],
        ..Default::default()
    };
    let me = Actor {
        stats: [32, 14, 10, 11, 24, 7],
        level: 5,
        types: [5, 6],
        ability: 35,
    };
    assert!(confusion_check(&mut p, me, Default::default(), 82, 0));
    assert_eq!((p.hp, p.pp[0]), (11, 29));
    assert!(!confusion_check(&mut p, me, Default::default(), 85, 1));
    assert!(p.own_confused);
    assert!(!confusion_check(&mut p, me, Default::default(), 0, 0));
    assert!(!p.own_confused);
}
fn stage(n: u32, delta: u8) -> u32 {
    (n * 2 / (2 + u32::from(delta))).max(1)
}
fn bar(p: Position, w: World) -> u32 {
    if p.enemy == 0 {
        0
    } else {
        (48 * p.enemy / w.foe.stats[0].max(1)).clamp(1, 48)
    }
}
fn observation(p: Position, w: World, max: u32) -> u64 {
    // Coarse bins pool experience from different plausible spreads. No internal
    // enemy HP, private timers, sampled moves or future rolls in this key.
    let own = (p.hp * 10 / max.max(1)).min(10);
    let enemy = bar(p, w).div_ceil(6);
    let mut key = u64::from(own * 10 + enemy);
    for x in [
        p.asleep,
        p.paralyzed,
        p.frozen,
        p.confused,
        p.poison,
        p.used,
        p.cured,
        p.recover,
        p.own_confused,
    ] {
        key = key * 2 + u64::from(x)
    }
    // Radices reflect the stage cap, 4 move slots, 2 screen kinds and 5 turns.
    for x in [
        p.weak,
        p.smoke,
        p.drop[0],
        p.drop[1],
        p.def_drop[0],
        p.def_drop[1],
    ] {
        key = key * 7 + u64::from(x);
    }
    key = key * 5 + u64::from(p.charged);
    key = key * 3 + u64::from(p.guard);
    key = key * 6 + u64::from(p.screen);
    key = key * 13 + u64::from(p.slower);
    for stage in p.stages.0 {
        key = key * 13 + (stage + 6) as u64;
    }
    key
}
// Price only observed weather damage, never a hidden weather counter. A
// replacement after our direct KO can still expose us to the current tick.
fn storm_residual(p: &mut Position, ours: u32, theirs: u32, ctx: Context, hidden: bool) {
    let [own, foe] = ctx.storm_ticks;
    let direct_ko = p.enemy == 0;
    if direct_ko && !ctx.post_ko_residual {
        return;
    }
    if !hidden && own >= p.elapsed {
        let ticks = if direct_ko && p.recover && own > p.elapsed {
            2
        } else {
            1
        };
        p.hp = p.hp.saturating_sub(ticks * (ours / 16).max(1));
    }
    if !direct_ko && foe >= p.elapsed {
        p.enemy = p.enemy.saturating_sub((theirs / 16).max(1));
    }
}
#[test]
fn storm_can_finish_the_lead_after_crunch() {
    let ctx = Context {
        storm_ticks: [3, 3],
        post_ko_residual: true,
        ..Default::default()
    };
    let p = Position {
        hp: 2,
        enemy: 0,
        elapsed: 1,
        ..Default::default()
    };
    let mut replacement = p;
    storm_residual(&mut replacement, 168, 100, ctx, false);
    assert_eq!(replacement.hp, 0);
    let mut last = p;
    storm_residual(
        &mut last,
        168,
        100,
        Context {
            post_ko_residual: false,
            ..ctx
        },
        false,
    );
    assert_eq!(last.hp, 2);
    let mut hole = Position { enemy: 8, ..p };
    storm_residual(&mut hole, 168, 100, ctx, true);
    assert_eq!((hole.hp, hole.enemy), (2, 2));
    let mut expired = Position {
        elapsed: 4,
        enemy: 8,
        ..p
    };
    storm_residual(&mut expired, 168, 100, ctx, false);
    assert_eq!((expired.hp, expired.enemy), (2, 8));
    let mut immune = Position { enemy: 8, ..p };
    storm_residual(
        &mut immune,
        168,
        100,
        Context {
            storm_ticks: [0, 2],
            ..ctx
        },
        false,
    );
    assert_eq!((immune.hp, immune.enemy), (2, 2));
}
// The opponent can faint and be replaced before burn is processed. A
// known remaining trainer party is not a free pass to the next prompt.
// Keep the preexisting 1/8 approximation for poison; no hidden toxic count.
fn own_residual(p: &mut Position, max: u32, ctx: Context) {
    if (p.enemy > 0 || ctx.post_ko_residual) && !p.cured && (ctx.poisoned || ctx.burn) {
        // A successful recharge move does not grant an action on the next
        // send-out. Include the second status tick before our next choice.
        // We do not know the next attacker or any level-up HP gain, so do
        // not sample an attack from the old opponent for this extra turn.
        let ticks = if p.enemy == 0 && p.recover { 2 } else { 1 };
        p.hp = p.hp.saturating_sub(ticks * (max / 8).max(1));
    }
}
#[test]
fn burn_through_forced_recharge() {
    let ctx = Context {
        burn: true,
        post_ko_residual: true,
        ..Default::default()
    };
    let p = Position {
        hp: 24,
        enemy: 0,
        recover: true,
        ..Default::default()
    };
    let mut a = p;
    own_residual(&mut a, 110, ctx);
    assert_eq!(a.hp, 0);
    let mut b = Position {
        recover: false,
        ..p
    };
    own_residual(&mut b, 110, ctx);
    assert_eq!(b.hp, 11);
    let mut c = p;
    own_residual(
        &mut c,
        110,
        Context {
            post_ko_residual: false,
            ..ctx
        },
    );
    assert_eq!(c.hp, 24);
    let mut d = Position { enemy: 25, ..p };
    own_residual(&mut d, 110, ctx);
    assert_eq!(d.hp, 11);
}
#[test]
fn residual_can_lose_after_a_knockout() {
    let ctx = Context {
        burn: true,
        post_ko_residual: true,
        ..Default::default()
    };
    let mut p = Position {
        hp: 13,
        enemy: 0,
        ..Default::default()
    };
    let mut last = p;
    own_residual(
        &mut last,
        154,
        Context {
            post_ko_residual: false,
            ..ctx
        },
    );
    assert_eq!(last.hp, 13);
    let mut cured = Position { cured: true, ..p };
    own_residual(&mut cured, 154, ctx);
    assert_eq!(cured.hp, 13);
    own_residual(&mut p, 154, ctx);
    assert_eq!(p.hp, 0);
    let mut edge = Edge::default();
    edge.add(-1000, p);
    assert_eq!((edge.won, edge.dead), (0, 1));
    let mut q = Position {
        hp: 30,
        enemy: 1,
        ..Default::default()
    };
    own_residual(&mut q, 154, ctx);
    assert_eq!(q.hp, 11);
}
struct Tree<'a> {
    v: &'a View,
    notes: &'a Notes,
    chart: &'a Chart,
    ctx: Context,
    worlds: Vec<World>,
    prior: [i32; N],
    pp_prices: [i32; 4],
    nodes: Vec<Node>,
    links: HashMap<(u32, u8, u64), u32>,
    steps: usize,
}
impl Tree<'_> {
    fn options(&self, p: Position) -> u8 {
        if p.recover {
            return 1;
        }
        if p.charged > 0 {
            return 1 << (p.charged - 1);
        }
        let mut mask = self.ctx.mask;
        if p.cured
            || !(self.ctx.burn || self.ctx.paralyzed || self.ctx.poisoned || self.ctx.immobilized)
        {
            mask &= !(1 << CURE);
        }
        if p.used
            || p.hp == self.v.mine.stats[0] && (!self.ctx.full_restore || p.cured)
            || self.ctx.heal == 0
        {
            mask &= !(1 << BAG)
        }
        for (i, m) in self.v.moves.iter().enumerate() {
            if p.pp[i] == 0
                || p.stages.apply(m.id).is_some_and(|s| s == p.stages)
                || (m.id == 252 && (p.elapsed != 0 || !self.ctx.first_turn))
                || (m.id == 138 && !p.asleep)
                || (sleep(m.id) && (p.asleep || p.paralyzed || p.poison || p.frozen))
                || (matches!(m.id, 78 | 86 | 137 | 77 | 92 | 261)
                    && (p.asleep || p.paralyzed || p.poison || p.frozen))
                || (matches!(m.id, 48 | 109) && p.confused)
                || (matches!(m.id, 113 | 115) && p.screen != 0)
                || (p.elapsed > 0 && !effective(m) && p.elapsed > 4)
            {
                mask &= !(1 << i)
            }
        }
        mask
    }
    fn hint(&self, p: Position, i: usize, b: u32) -> i32 {
        let max = self.v.mine.stats[0];
        if i == CURE {
            return if self.ctx.immobilized { 3000 } else { 0 };
        }
        if i == BAG {
            return if p.hp * 3 <= max && self.ctx.heal >= max / 3 {
                3700
            } else {
                -3000
            };
        }
        let m = &self.v.moves[i];
        let mut val = self.prior[i];
        if m.id == 138 && p.asleep {
            val += 4000
        }
        if sleep(m.id) {
            val = if b > 24 && p.elapsed < 2 { 2000 } else { -1900 }
        }
        if effective(m) && b <= 12 {
            val +=
                accuracy(m, self.v.mine.ability) as i32 * 25 + if m.priority > 0 { 2500 } else { 0 }
        }
        if m.id == 252 {
            val += 3500
        }
        if p.drop[usize::from(m.kind > 8)] > 0 {
            val /= 2
        }
        val
    }
    fn select(&mut self, node: u32, p: Position, b: u32, mask: u8) -> usize {
        let parent = &self.nodes[node as usize];
        let mut best = i32::MIN;
        let mut pick = 0;
        for i in 0..N {
            if mask & (1 << i) == 0 {
                continue;
            }
            let e = parent.edges[i];
            let bonus =
                (5400. * (((parent.visits + 2) as f32).ln() / (e.n + 1) as f32).sqrt()) as i32;
            let val = (e.sum / (i64::from(e.n) + 2)) as i32
                + bonus
                + self.hint(p, i, b) * 3 / (e.n as i32 + 3);
            if val > best {
                pick = i;
                best = val
            }
        }
        pick
    }
    fn reply(&self, p: &mut Position, w: World, r: Draw, t: usize) {
        if t == 0 && self.ctx.recharge {
            return;
        }
        if p.asleep {
            if r.at(t, 2) % 100 < 68 {
                return;
            }
            p.asleep = false;
        }
        if p.confused {
            if r.at(t, 3) % 100 < 28 {
                p.confused = false
            } else if r.at(t, 4).is_multiple_of(2) {
                p.enemy = p.enemy.saturating_sub((w.foe.stats[0] / 9).max(1));
                return;
            }
        }
        if p.frozen {
            if !r.at(t, 46).is_multiple_of(5) {
                return;
            }
            p.frozen = false;
        }
        if p.paralyzed && r.at(t, 5).is_multiple_of(4) {
            return;
        }
        // Stress a *revealed* OHKO move on some replies. The frequency is
        // a sensitivity assumption; do not treat defense as protection.
        if self.ctx.ohko_risk
            && !(t == 0 && self.ctx.solar_release)
            && r.at(t, 62).is_multiple_of(3)
        {
            if r.at(t, 63) % 100 < 30 + self.v.level.saturating_sub(self.v.mine.level) {
                p.hp = 0;
            }
            return;
        }
        if t == 0 && self.ctx.solar_release && w.hit == 0 {
            return;
        }
        let adjusted = reply_accuracy(w.reply_acc, self.ctx.accuracy_drop.saturating_add(p.smoke));
        if r.at(t, 6) % 100 >= adjusted {
            return;
        }
        let crit = !matches!(self.v.mine.ability, 4 | 75) && r.at(t, 7).is_multiple_of(16);
        let mut hit = if w.moves.is_some() {
            if w.selected.hit == 0 {
                return;
            }
            w.selected.amount(*p)
        } else {
            w.hit
        };
        hit = hit * (85 + r.at(t, 8) % 16) / 100;
        if crit {
            hit *= 2
        } else {
            let defense = if w.physical { 1 } else { 4 };
            hit = hit * 1000 / p.stages.scale(self.ctx.stages, defense, 1000);
            if w.physical {
                hit = stage(hit, p.weak)
            }
            if p.screen > 0 && (w.physical && p.guard == 1 || !w.physical && p.guard == 2) {
                hit /= 2
            }
        }
        p.hp = p.hp.saturating_sub(hit.max(1));
    }
    fn apply(&self, p: &mut Position, mut w: World, r: Draw, t: usize, a: usize) {
        let changed = p.slower != 0
            || p.stages.0[2] != self.ctx.stages.0[2]
            || p.cured && self.ctx.paralyzed
            || p.paralyzed != self.ctx.foe_paralyzed;
        if changed || p.paralyzed && self.ctx.seen_faster.is_none() {
            let speed = p.stages.scale(self.ctx.stages, 2, self.v.mine.stats[3])
                * if p.cured && self.ctx.paralyzed { 4 } else { 1 };
            let theirs = slowed(w.foe.stats[3], self.ctx.speed_stage, p.slower)
                / if p.paralyzed { 4 } else { 1 };
            w.faster = speed > theirs || speed == theirs && r.at(t, 47).is_multiple_of(2);
        }
        if t == 0 && self.ctx.solar_release {
            let beam = Move {
                id: 76,
                kind: 12,
                power: 120,
                accuracy: 100,
                ..Default::default()
            };
            w.moves = None;
            w.physical = false;
            w.selected = Attack::default();
            w.reply_acc = 100;
            w.hit = w.foe.full_hit(&beam, &self.v.mine, self.chart);
            if self.ctx.weather == Some(2) {
                w.hit /= 2;
            }
        } else if let Some(set) = w.moves {
            let at = if self.ctx.smart {
                let turn = smart::Turn {
                    current: *p,
                    max: w.foe.stats[0],
                    target_max: self.v.mine.stats[0],
                    target_faster: w.faster,
                    first: t == 0 && self.ctx.first_turn,
                    target_status: !p.cured
                        && (self.ctx.poisoned || self.ctx.paralyzed || self.ctx.burn),
                    stages: self.ctx.stages,
                };
                set[smart::select(set, turn, r, t)]
            } else {
                Attack::pick(set, *p, r, t)
            };
            w.hit = at.hit;
            w.reply_acc = at.acc;
            w.physical = at.physical;
            w.selected = at;
        } else if let Some(quick) = priority_reply(self.ctx.priority_hit, p.hp, r.at(t, 93)) {
            // Sample the attack before resolving our action, including a
            // possible Potion. A bag use still preempts a priority attack.
            w.hit = quick.hit;
            w.reply_acc = quick.acc;
            w.physical = quick.physical;
            w.selected = quick;
        }
        p.elapsed += 1;
        let mut avoid = false;
        if p.recover {
            p.recover = false;
            self.reply(p, w, r, t)
        } else if a == CURE {
            p.cured = true;
            self.reply(p, w, r, t)
        } else if a == BAG {
            p.used = true;
            p.cured |= self.ctx.full_restore;
            p.hp = (p.hp + self.ctx.heal).min(self.v.mine.stats[0]);
            self.reply(p, w, r, t)
        } else {
            let m = &self.v.moves[a];
            let faster = w.faster;
            let first =
                m.priority > w.selected.priority || m.priority == w.selected.priority && faster;
            let release = p.charged > 0;
            let hp_before_reply = p.hp;
            // When slower we are still hidden before releasing. When faster
            // the opponent instead attacks after takeoff on the charge turn.
            if !first {
                if !release {
                    self.reply(p, w, r, t)
                } else if let Some(exposed) = hiding::exposed(w, m.id) {
                    self.reply(p, exposed, r, t)
                }
            }
            if p.hp == 0 || p.enemy == 0 {
                return;
            }
            p.charged = 0;
            if !p.cured && self.ctx.immobilized && r.at(t, 20) % 100 < 25 {
                p.cured = true;
            }
            let denied = !p.cured && self.ctx.immobilized
                || confusion_check(p, self.v.mine, self.ctx.stages, r.at(t, 86), r.at(t, 87))
                || !p.cured && self.ctx.paralyzed && r.at(t, 10).is_multiple_of(4);
            if !release && !denied {
                p.pp[a] = p.pp[a].saturating_sub(1);
            }
            if denied { /* lost turn */
            } else if charge(m.id)
                && !release
                && !(m.id == 76 && self.ctx.weather.unwrap_or(self.v.mine.ability) == 70)
            {
                p.charged = a as u8 + 1;
                if first {
                    if let Some(exposed) = hiding::exposed(w, m.id) {
                        w = exposed;
                    } else {
                        avoid = true;
                    }
                }
            } else if r.at(t, 11) % 100 < aim(m, self.v.mine.ability, self.ctx.evasion) {
                match m.id {
                    id if p.stages.apply(id).is_some() => p.stages = p.stages.apply(id).unwrap(),
                    x if sleep(x) => {
                        if !matches!(self.notes.immunity, 15 | 72) {
                            p.asleep = true;
                            avoid = true;
                        }
                    }
                    68 | 243 => {
                        let lost = hp_before_reply.saturating_sub(p.hp);
                        p.enemy = p.enemy.saturating_sub(return_damage(
                            m.id,
                            w.physical,
                            lost,
                            w.foe.types,
                        ));
                    }
                    81 | 178 | 184 => {
                        p.slower = (p.slower + slow_after_hit(m.id, w.foe.ability, false, 0))
                            .min((6 + self.ctx.speed_stage) as u8);
                    }
                    28 | 108 | 134 | 148 => p.smoke = (p.smoke + 1).min(6),
                    48 | 109 => p.confused = true,
                    78 | 86 | 137 => {
                        if m.id != 86 || !w.foe.types.contains(&4) {
                            p.paralyzed = true
                        }
                    }
                    77 | 92 => {
                        if !w.foe.types.iter().any(|x| matches!(x, 3 | 8)) {
                            p.poison = true
                        }
                    }
                    261 => {
                        if !w.foe.types.contains(&10) {
                            p.poison = true;
                            p.weak = 2
                        }
                    }
                    39 | 43 | 103 | 321 => {
                        p.def_drop[0] = (p.def_drop[0] + if m.id == 103 { 2 } else { 1 }).min(6);
                        if m.id == 321 {
                            p.weak = (p.weak + 1).min(6)
                        }
                    }
                    45 | 204 => p.weak = (p.weak + if m.id == 204 { 2 } else { 1 }).min(6),
                    313 | 319 => p.def_drop[1] = (p.def_drop[1] + 2).min(6),
                    113 | 115 => {
                        p.guard = if m.id == 115 { 1 } else { 2 };
                        p.screen = 5
                    }
                    _ => {
                        let guessed;
                        let m = if m.id == 237 {
                            let mut x = m.clone();
                            x.kind = 1 + (r.at(0, 18) % 16) as u8;
                            if x.kind >= 9 {
                                x.kind += 1
                            }
                            x.power = 30 + (r.at(0, 19) % 41) as u8;
                            guessed = x;
                            &guessed
                        } else {
                            m
                        };
                        let side = usize::from(m.kind > 8);
                        let mut target = w.foe;
                        let mut me = self.v.mine;
                        let (atk, def) = if side == 0 { (1, 2) } else { (4, 5) };
                        if self.ctx.burn && p.cured && me.ability != 62 {
                            me.stats[1] *= 2;
                        }
                        me.stats[atk] = stage(
                            p.stages.scale(self.ctx.stages, atk - 1, me.stats[atk]),
                            p.drop[side],
                        );
                        target.stats[def] = stage(target.stats[def], p.def_drop[side]);
                        let count = strikes(m.id, r.at(t, 21));
                        let mut pow = if count > 1 {
                            m.power
                        } else {
                            power(m, p.hp, me.stats[0], self.v.lab)
                        };
                        if m.id == 263
                            && !p.cured
                            && (self.ctx.poisoned || self.ctx.burn || self.ctx.paralyzed)
                        {
                            pow = pow.saturating_mul(2)
                        }
                        if m.id == 138 && !p.asleep {
                            pow = 0;
                        }
                        let mut d = if pow == 0 {
                            0
                        } else {
                            field_damage(m, pow, me, target, self.chart, self.ctx.weather)
                        };
                        if self.notes.damage[a] > 0
                            && count == 1
                            && d > 0
                            && !matches!(
                                m.id,
                                49 | 69 | 82 | 101 | 162 | 283 | 284 | 323 | 315 | 354 | 276
                            )
                            && !(self.ctx.roots || self.ctx.reflect && side == 0)
                            && p.stages.0[atk - 1] == self.ctx.stages.0[atk - 1]
                            && p.drop[side] == 0
                            && p.def_drop[side] == 0
                        {
                            d = (u32::from(self.notes.damage[a]) * w.foe.stats[0] / 48).max(1)
                        }
                        if self.notes.no_progress[m.kind as usize] >= 2 && self.notes.damage[a] == 0
                        {
                            d = 0
                        }
                        if m.id == 162 {
                            d = (p.enemy / 2).max(1)
                        }
                        if m.id == 283 {
                            d = p.enemy.saturating_sub(p.hp)
                        }
                        if !matches!(m.id, 49 | 69 | 82 | 101 | 162 | 283) {
                            let low = d;
                            d = (0..u64::from(count))
                                .map(|strike| {
                                    let amount = low * (85 + r.at(t, 12 + strike * 32) % 16) / 85;
                                    let crit_rate = if matches!(
                                        m.id,
                                        2 | 13
                                            | 75
                                            | 143
                                            | 152
                                            | 163
                                            | 177
                                            | 238
                                            | 299
                                            | 314
                                            | 342
                                            | 348
                                    ) {
                                        8
                                    } else {
                                        16
                                    };
                                    if !matches!(target.ability, 4 | 75)
                                        && r.at(t, 13 + strike * 32).is_multiple_of(crit_rate)
                                    {
                                        amount * 2
                                    } else if self.ctx.reflect && side == 0 && t < 3 {
                                        amount.div_ceil(2)
                                    } else {
                                        amount
                                    }
                                })
                                .sum();
                        }
                        if m.id == 206 {
                            d = d.min(p.enemy.saturating_sub(1))
                        }
                        let dealt = d.min(p.enemy);
                        p.enemy -= dealt;
                        if dealt > 0 {
                            p.slower = (p.slower
                                + slow_after_hit(
                                    m.id,
                                    target.ability,
                                    me.ability == 32,
                                    r.at(t, 54) % 100,
                                ))
                            .min((6 + self.ctx.speed_stage) as u8);
                            if matches!(m.id, 123 | 124 | 188)
                                && !p.poison
                                && !p.asleep
                                && !p.paralyzed
                                && !p.frozen
                                && !matches!(target.ability, 17 | 19)
                                && !ineffective_status(92, target.types)
                                && r.at(t, 50) % 100 < poison_chance(m.id, me.ability)
                            {
                                p.poison = true;
                            }
                            if m.kind == 10 {
                                p.frozen = false;
                            }
                            spark_and_ice(
                                p,
                                m.id,
                                me.ability,
                                target,
                                self.ctx.weather.unwrap_or(me.ability) == 70,
                                r.at(t, 45) % 100,
                            );
                            let (flinch, confuse) =
                                secondary_odds(m.id, me.ability, target.ability, first);
                            if r.at(t, 44) % 100 < confuse {
                                p.confused = true;
                            }
                            if matches!(m.id, 71 | 72 | 141 | 202 | 138) {
                                if self.notes.immunity == 64 {
                                    p.hp = p.hp.saturating_sub(dealt / 2)
                                } else {
                                    p.hp = (p.hp + dealt / 2).min(me.stats[0])
                                }
                            }
                            if matches!(m.id, 36 | 38 | 66 | 344) {
                                p.hp = p.hp.saturating_sub(dealt / 3)
                            }
                            if self.notes.immunity == 24 && m.contact {
                                p.hp = p.hp.saturating_sub((me.stats[0] / 16).max(1))
                            }
                            if matches!(m.id, 315 | 354 | 276) {
                                p.drop[side] =
                                    (p.drop[side] + if m.id == 276 { 1 } else { 2 }).min(6)
                            }
                            if super::recharges(m.id) && dealt > 0 {
                                p.recover = true
                            }
                            if r.at(t, 15) % 100 < flinch {
                                avoid = true;
                            }
                            if first && t == 0 && self.notes.destiny && p.enemy == 0 {
                                p.hp = 0
                            }
                            if p.enemy > 0
                                && (side == 0 && self.notes.counter
                                    || side == 1 && self.notes.mirror)
                                && r.at(t, 16).is_multiple_of(2)
                            {
                                p.hp = p.hp.saturating_sub(2 * dealt)
                            }
                        }
                    }
                }
            } else if matches!(m.id, 26 | 136) {
                // Accuracy failure, not a denied action. Rock Head blocks
                // normal recoil but not the distinct crash damage script.
                self.kick_miss(p, w, a, r.at(t, 12), t);
            }
            if p.hp > 0 && p.enemy > 0 && first && !avoid {
                self.reply(p, w, r, t)
            }
        }
        p.stages.speed_boost(self.v.mine.ability);
        p.screen = p.screen.saturating_sub(1);
        if self.ctx.roots {
            p.enemy = roots(p.enemy, w.foe.stats[0]);
        }
        if p.enemy > 0 && p.poison {
            p.enemy = p.enemy.saturating_sub((w.foe.stats[0] / 8).max(1))
        }
        if self.ctx.storm_ticks != [0; 2] {
            let underground =
                p.charged > 0 && matches!(self.v.moves[usize::from(p.charged) - 1].id, 91 | 291);
            storm_residual(
                p,
                self.v.mine.stats[0],
                w.foe.stats[0],
                self.ctx,
                underground,
            );
        }
        own_residual(p, self.v.mine.stats[0], self.ctx);
        if let Some(hit) = self.ctx.delayed {
            hit.apply(p, self.ctx.post_ko_residual, r, t);
        }
    }
    fn value(&self, p: Position, w: World) -> i32 {
        if p.hp == 0 {
            return -1000;
        }
        let reserve = if self.v.lab {
            0
        } else {
            let pressure = if self.v.long_window { 2 } else { 1 };
            let hp = 2400 * p.hp / self.v.mine.stats[0].max(1);
            let pp =
                p.pp.iter()
                    .enumerate()
                    .map(|(i, &n)| {
                        if effective(&self.v.moves[i]) {
                            u32::from(n).min(6)
                        } else {
                            0
                        }
                    })
                    .sum::<u32>();
            let bag_price = 380;
            #[cfg(test)]
            let bag_price = self.ctx.test_bag_price.unwrap_or(bag_price);
            let taxes = if p.recover { 900 } else { 0 }
                + if p.used { bag_price } else { 0 }
                + 250 * i32::from(p.drop[0] + p.drop[1]);
            let carry = if self.ctx.reserves == 0 || p.stages == self.ctx.stages {
                0
            } else {
                let mut gain = 0;
                for (i, stage) in p.stages.0.iter().enumerate() {
                    let matches_offense = matches!(i, 0 | 3)
                        && self.v.moves.iter().enumerate().any(|(j, m)| {
                            p.pp[j] != 0 && effective(m) && (m.kind <= 8) == (i == 0)
                        });
                    let weight = if matches_offense {
                        260
                    } else if i == 2 {
                        200
                    } else if i == 1 || i == 4 {
                        90
                    } else {
                        0
                    };
                    gain += weight * i32::from(*stage - self.ctx.stages.0[i]);
                }
                gain.clamp(-600, 850) * i32::from(self.ctx.reserves.min(2))
            };
            let spent = if self.ctx.pp_reserve {
                reserve::spent(self.pp_prices, self.v.pp, p.pp)
            } else {
                0
            };
            hp as i32 + pressure * (pp as i32 * 28 - taxes) + carry - spent
        };
        if p.enemy == 0 {
            let immediate = 12500 + reserve - 50 * i32::from(p.elapsed);
            if self.ctx.forest_carry && self.ctx.smart && !self.v.lab && !self.v.long_window {
                return immediate - carry_cost(p.hp, self.v.mine.stats[0], self.ctx.reserves);
            }
            if (1..=7).contains(&self.ctx.gym_tail)
                && matches!(self.ctx.heal, 0 | 20)
                && self.v.long_window
                && !self.v.lab
            {
                let next = gym::relative(
                    self.ctx.gym_tail,
                    p.hp,
                    self.v.mine.stats[0],
                    !p.used && self.ctx.heal == 20,
                );
                // Shrink a pooled, resource-only forecast toward the existing
                // tactical evaluation. The latter also prices PP and recharge.
                return (immediate + (next * 16 / 10 - 1000)) / 2;
            }
            return immediate;
        }
        ((48 - bar(p, w)) as i32 * 115 + reserve / 3 + if p.asleep { 450 } else { 0 }).max(0)
    }
    fn sample(&mut self, idx: usize, root: usize) -> i32 {
        let r = Draw(idx as u64);
        let w = self.worlds[idx % self.worlds.len()];
        let v = self.v;
        let mut p = Position {
            hp: v.hp,
            stages: self.ctx.stages,
            enemy: (w.foe.stats[0] * v.pixels).div_ceil(48).max(1),
            pp: v.pp.map(|x| x as u8),
            asleep: self.ctx.asleep,
            poison: self.notes.poison,
            paralyzed: self.ctx.foe_paralyzed,
            frozen: self.ctx.foe_frozen,
            confused: self.ctx.foe_confused,
            own_confused: self.ctx.own_confused,
            ..Position::default()
        };
        let mut path = [(0u32, 0u8); HORIZON];
        let mut len = 0;
        let mut node = 0;
        for t in 0..HORIZON {
            let mask = self.options(p);
            if mask == 0 {
                break;
            }
            let a = if t == 0 {
                root
            } else {
                self.select(node, p, bar(p, w), mask)
            };
            path[len] = (node, a as u8);
            len += 1;
            self.apply(&mut p, w, r, t, a);
            self.ctx.perish.end_turn(&mut p, self.ctx.post_ko_residual);
            self.steps += 1;
            if p.hp == 0 || p.enemy == 0 || t == HORIZON - 1 {
                break;
            }
            let key = (node, a as u8, observation(p, w, v.mine.stats[0]));
            node = *self.links.entry(key).or_insert_with(|| {
                let index = self.nodes.len() as u32;
                self.nodes.push(Node::default());
                index
            });
        }
        let val = self.value(p, w);
        for &(node, a) in &path[..len] {
            let n = &mut self.nodes[node as usize];
            n.visits += 1;
            n.edges[a as usize].add(val, p)
        }
        val
    }
}
/// Rebuild at every real prompt. Discard all simulated state before input.
pub fn search(
    v: &View,
    notes: &Notes,
    chart: &Chart,
    ctx: Context,
    budget: usize,
) -> Option<Search> {
    search_with(v, notes, chart, ctx, budget, None)
}
pub fn search_with(
    v: &View,
    notes: &Notes,
    chart: &Chart,
    mut ctx: Context,
    budget: usize,
    pool: Option<Pool<'_>>,
) -> Option<Search> {
    if notes.blocked || budget == 0 {
        return None;
    }
    for (i, m) in v.moves.iter().enumerate() {
        let key = Name::from_display(&m.name);
        if !super::legal_for(m, v.mine.ability, v.lab, ctx.runner_bst)
            || !(supported(m)
                || ctx.can_setup
                    && ctx.stages.apply(m.id).is_some()
                    && !(m.id == 174 && v.mine.types.contains(&7)))
            || v.pp[i] == 0
            || m.id == v.disabled
            || m.id == v.last_forbidden
            || key.is_some_and(|k| notes.sealed.contains(&k))
            || notes.choice_band.is_some() && notes.choice_band != key
        {
            ctx.mask &= !(1 << i)
        }
    }
    let mut prior = [0i32; N];
    let anchors = calibration::evidence(v, notes, ctx);
    let mut worlds = Vec::with_capacity(48);
    let base = ctx.replica.map_or(v.foe.base, |form| form.source_base);
    for (k, mut foe) in super::scenarios_for(v, base).enumerate() {
        let r = Draw(k as u64 + 100000);
        foe.ability = notes.immunity;
        if let Some(form) = ctx.replica {
            form.apply(&mut foe);
        }
        if let Some(t) = notes.transformed_type {
            foe.types = [t, t]
        }
        if ctx.replica.is_none() && anchors != [None; 2] {
            calibration::adjust(&mut foe, v, notes, chart, anchors, r);
        }
        for (i, &d) in notes.enemy_def.iter().enumerate() {
            let j = [2, 5][i];
            foe.stats[j] = if d > 0 {
                foe.stats[j] * (2 + d as u32) / 2
            } else {
                stage(foe.stats[j], d.unsigned_abs())
            };
        }
        for (i, m) in v.moves.iter().enumerate() {
            if ctx.mask & (1 << i) != 0 && effective(m) {
                let x = field_damage(
                    m,
                    power(m, v.hp, v.mine.stats[0], v.lab),
                    v.mine,
                    foe,
                    chart,
                    ctx.weather,
                );
                prior[i] +=
                    (x.min(foe.stats[0]) * accuracy(m, v.mine.ability) / foe.stats[0]) as i32;
            }
        }
        let repeats = notes.incoming > 0 && !ctx.psywave && k % 4 != 0;
        let physical = if repeats {
            ctx.last_physical.unwrap_or(r.at(0, 1).is_multiple_of(2))
        } else {
            r.at(0, 1).is_multiple_of(2)
        };
        let (a, d) = if physical { (1, 2) } else { (4, 5) };
        let power = [45, 60, 70, 80, 90, 100, 120, 135][(r.at(0, 2) % 8) as usize];
        let raw = (v.level * 2 / 5 + 2) * power * foe.stats[a] / v.mine.stats[d].max(1) / 50 + 2;
        let hit = if repeats {
            notes.incoming * 100 / 92
        } else {
            raw * [75, 100, 100, 100, 125, 150, 200, 100][k % 8] / 100
        };
        let s = ctx.speed_stage;
        foe.stats[3] = if s < 0 {
            stage(foe.stats[3], s.unsigned_abs())
        } else {
            foe.stats[3] * (2 + s as u32) / 2
        };
        let fast = ctx.seen_faster.unwrap_or(
            v.mine.stats[3] > foe.stats[3] || v.mine.stats[3] == foe.stats[3] && k % 2 == 0,
        );
        worlds.push(World {
            moves: pool.map(|p| p.fill(v, foe, chart, ctx.weather, r)),
            selected: Attack {
                id: if repeats {
                    ctx.repeat_id.unwrap_or_default()
                } else {
                    0
                },
                ..Default::default()
            },
            foe,
            hit: hit.max(1),
            physical,
            faster: fast,
            reply_acc: if let (true, Some(base)) = (repeats, ctx.repeat_accuracy) {
                base
            } else if notes.explosive {
                95
            } else {
                72 + (r.at(0, 3) % 20)
            },
        });
    }
    // The ordinary search pairs each hypothesized defense with just one
    // moveset for the entire search. In the probe, cross each spread with
    // eight sets. Retain the first bank, root draws, ordering, prior scale,
    // and the same 48 spreads in every block. No additional tree visits.
    if ctx.forest_sets
        && ctx.smart
        && !v.lab
        && !v.long_window
        && let Some(source) = pool
    {
        assert_eq!(worlds.len(), 48);
        worlds.reserve(7 * 48);
        for i in 48..8 * 48 {
            let mut other = worlds[i % 48];
            other.moves =
                Some(source.fill(v, other.foe, chart, ctx.weather, Draw(100000 + i as u64)));
            worlds.push(other);
        }
    }
    // Do not let sampling noise or a nonterminal leaf rank an immune hit
    // ahead of a real attack. Keep a fallback if no damaging alternative
    // exists (e.g. a locked moveset must still advance the game).
    let mut blocked = 0u8;
    let mut damaging = 0u8;
    for (i, m) in v.moves.iter().enumerate() {
        let types = notes.transformed_type.map_or(v.foe.types, |t| [t, t]);
        if ineffective_status(m.id, types) {
            blocked |= 1 << i;
        }
        if ctx.mask & (1 << i) == 0 || !effective(m) {
            continue;
        }
        if m.id != 237
            && (prior[i] == 0 || notes.no_progress[m.kind as usize] >= 2 && notes.damage[i] == 0)
        {
            blocked |= 1 << i
        } else if m.id != 138 || ctx.asleep {
            damaging |= 1 << i
        }
    }
    if damaging != 0 {
        ctx.mask &= !blocked;
    }
    let mut tree = Tree {
        v,
        notes,
        chart,
        ctx,
        worlds,
        prior,
        pp_prices: if ctx.pp_reserve && v.long_window && !v.lab {
            reserve::prices(v, chart, ctx.runner_bst)
        } else {
            [0; 4]
        },
        nodes: vec![Node::default()],
        links: HashMap::new(),
        steps: 0,
    };
    let initial = Position {
        stages: ctx.stages,
        hp: v.hp,
        pp: v.pp.map(|x| x as u8),
        asleep: ctx.asleep,
        poison: notes.poison,
        paralyzed: ctx.foe_paralyzed,
        ..Position::default()
    };
    let mask = tree.options(initial);
    let mut candidates: Vec<usize> = (0..N).filter(|i| mask & (1 << i) != 0).collect();
    if candidates.is_empty() {
        return None;
    }
    let mut cursor = 0;
    let rounds = (candidates.len().next_power_of_two().ilog2() as usize).max(1);
    for round in 0..rounds {
        let draws = (budget / rounds / candidates.len()).max(48).div_ceil(48) * 48;
        for x in cursor..cursor + draws {
            for &i in &candidates {
                tree.sample(x, i);
            }
        }
        cursor += draws;
        candidates.sort_by_key(|&i| {
            std::cmp::Reverse((
                tree.nodes[0].edges[i].mean(),
                tree.prior[i],
                std::cmp::Reverse(i),
            ))
        });
        if round + 1 < rounds {
            candidates.truncate(candidates.len().div_ceil(2));
        }
    }
    let report = tree.nodes[0]
        .edges
        .iter()
        .enumerate()
        .filter(|(_, e)| e.n > 0)
        .map(|(i, e)| {
            format!(
                "{}:n={},value={},clear={},ko={}",
                i + 1,
                e.n,
                e.mean(),
                e.won,
                e.dead
            )
        })
        .collect::<Vec<_>>()
        .join(" ");
    let attacks = &tree.nodes[0].edges[..4];
    let favored_move = (attacks.iter().filter(|e| e.n > 0).count() > 1).then(|| {
        attacks
            .iter()
            .any(|e| e.n > 0 && u64::from(e.won) * 5 >= u64::from(e.n) * 4)
    });
    Some(Search {
        favored_move,
        first: candidates[0],
        second: candidates.get(1).copied(),
        nodes: tree.nodes.len(),
        transitions: tree.steps,
        report,
    })
}
