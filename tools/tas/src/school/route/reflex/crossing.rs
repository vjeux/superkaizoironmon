//! Travel stress test. Models only synthetic, hypothetical encounters; no
//! adapter, ROM encounter table, live party, actual enemy move set or tape.
use super::*;
const SLOTS: [(u32, usize, u32); 12] = [
    (20, 0, 6),
    (20, 1, 6),
    (10, 0, 8),
    (10, 1, 8),
    (10, 0, 5),
    (10, 1, 5),
    (5, 2, 8),
    (5, 3, 8),
    (4, 3, 6),
    (4, 4, 5),
    (1, 3, 9),
    (1, 4, 8),
];
fn land(mut roll: u32) -> (usize, u32) {
    for (weight, group, level) in SLOTS {
        if roll < weight {
            return (group, level);
        }
        roll -= weight;
    }
    unreachable!()
}
// Duplicated species share an area mapping. Level modification is +50%,
// minimum catch rate tier 4 (255), no attacking wilds, at most four balls.
fn species<'a>(t: &'a Tables, g: &mut Dice) -> &'a Species {
    loop {
        let s = g.draw(&t.species);
        if s.eligible() {
            return s;
        }
    }
}
fn make(t: &Tables, s: &Species, l: u32, g: &mut Dice, shift: bool) -> Lead {
    let mut p = Lead::new(g, t, s, l);
    // One guaranteed damaging attack. Mix ordinary attacks and utility;
    // unsupported utility remains unavailable to the search, not a free hit.
    for i in 1..4 {
        if g.get(100) < if shift { 42 } else { 32 } {
            let m = loop {
                let m = g.draw(&t.public);
                if m.power == 0 && m.pp > 0 && player::legal(m, 0, false) {
                    break m;
                }
            };
            p.moves[i] = m.clone();
            p.pp[i] = u32::from(m.pp);
        }
    }
    p.setup = true;
    p.smart_plan = true;
    p.smart_bench = true;
    p.shift = shift;
    p
}
fn run_chance(speed: u32, wild: u32, attempt: u32) -> u32 {
    if speed >= wild {
        256
    } else {
        (speed * 128 / wild + attempt * 30).min(256)
    }
}
fn reply(
    t: &Tables,
    g: &mut Dice,
    player: &mut Lead,
    wild: Actor,
    moves: [&Move; 4],
    harsh: bool,
) -> u32 {
    let m = moves[g.get(4) as usize];
    let idle = g.get(100);
    let roll = g.get(256);
    let accuracy = g.get(100);
    let d = if m.power == 0 || (!harsh && idle < 25) || accuracy >= player::accuracy(m, 0) {
        0
    } else {
        resolve(wild, m, player.actor, wild.stats[0], &t.chart, roll)
    };
    player.hp = player.hp.saturating_sub(d);
    d
}
pub(in crate::school) mod badge;
pub(in crate::school) mod recovery;
fn area<'a>(t: &'a Tables, g: &mut Dice) -> Vec<&'a Species> {
    let mut area = Vec::with_capacity(5);
    while area.len() < 5 {
        let s = species(t, g);
        if !area.iter().any(|&u: &&Species| u.id == s.id) {
            area.push(s);
        }
    }
    area
}
fn travel(t: &Tables, p: Lead, key: u64, harsh: bool, linked: bool) -> Option<Lead> {
    travel_model(t, p, key, harsh, linked, false)
}
// In the matched model the scout and the starter get the same utility-move
// distribution. The set met in the wild is the set obtained on the catch.
fn travel_model(
    t: &Tables,
    p: Lead,
    key: u64,
    harsh: bool,
    linked: bool,
    matched: bool,
) -> Option<Lead> {
    travel_probe(t, p, key, harsh, linked, matched, &mut Probe::default())
}
// Offline only. Keep all generated opponents, hidden spreads and independent
// dice identical before the decision in question. These options do not
// change the controller or make a second playthrough of a real game.
#[derive(Default, Clone, Copy)]
struct Probe {
    earlier: bool,
    more_balls: bool,
    // Separate, matched stopping-rule experiment. Neither flag changes
    // the ball budget, target threshold, or how a previous trial runs.
    stop_at_eighty: bool,
    retreat_hurt: bool,
    stops: [bool; 2],
    extra: bool,
    seen_below_level: bool,
    cap: Option<bool>,
    can_change: [bool; 2],
    caught: bool,
}
impl Probe {
    fn accepts(&mut self, level: u32, total: u32, lead: u32) -> bool {
        if level > lead + 4 {
            return false;
        }
        self.seen_below_level |= level < 8 && total >= 470;
        if level >= 8 && total >= 470 {
            return true;
        }
        let candidate = level == 6 && total >= 515;
        self.can_change[0] |= candidate;
        candidate && self.earlier
    }
}
#[test]
fn opportunity_to_extend_is_stratified_only_by_prior_sightings() {
    let mut p = Probe::default();
    assert!(!p.accepts(5, 469, 7));
    assert!(!p.seen_below_level);
    assert!(!p.accepts(6, 470, 7));
    assert!(p.seen_below_level);
    assert!(!p.accepts(8, 469, 7));
    assert!(p.seen_below_level);
    let mut q = Probe::default();
    assert!(q.accepts(8, 470, 7));
    assert!(!q.seen_below_level);
}
#[test]
fn alternatives_are_disjoint_and_use_only_public_cues() {
    let mut a = Probe::default();
    assert!(!a.accepts(6, 515, 7));
    assert!(a.can_change[0]);
    let mut b = Probe {
        earlier: true,
        ..Default::default()
    };
    assert!(!b.accepts(6, 514, 7));
    assert!(!b.accepts(5, 550, 7));
    assert!(b.accepts(6, 515, 7));
    assert!(b.accepts(8, 470, 7));
    assert!(!b.accepts(9, 550, 4));
}
fn travel_probe(
    t: &Tables,
    mut p: Lead,
    key: u64,
    harsh: bool,
    linked: bool,
    matched: bool,
    probe: &mut Probe,
) -> Option<Lead> {
    let mut g = Dice(key ^ 0xd1709);
    let area = area(t, &mut g);
    let mut gap = 0;
    let mut buff = 0;
    // Check the cap before drawing any further encounter. A low-level
    // sighting is evidence of a species, not access to any unseen slot.
    for step in 0..320 {
        if step == 160 {
            probe.cap = Some(probe.seen_below_level);
            if !probe.extra {
                break;
            }
        }
        if step == 80 {
            probe.stops[0] = true;
            if probe.stop_at_eighty {
                break;
            }
        }
        if gap < 7 {
            gap += 1;
            if g.get(100) >= 5 {
                continue;
            }
        }
        if g.get(1600) >= 224 + buff * 16 / 200 {
            buff += 14;
            continue;
        }
        gap = 0;
        buff = 0;
        let (group, level) = land(g.get(100));
        let s = area[group];
        let mut encounter = Dice((key ^ 0xcd15) + step);
        let wild = spread(&mut encounter, s, level);
        let mut mv = Dice(key ^ ((group as u64 + 1) * 0x159342));
        let loadout = matched.then(|| make(t, s, level, &mut mv, p.shift));
        let moves = match &loadout {
            Some(q) => q.moves.each_ref(),
            None => std::array::from_fn(|_| mv.draw(&t.moves)),
        };
        let seek = probe.accepts(level, bst(s), p.actor.level);
        let max = p.actor.stats[0];
        let mut last = 0;
        if seek {
            let balls = if probe.more_balls { 8 } else { 4 };
            for left in (1..=balls).rev() {
                // The budget can change the break-off decision on throw
                // four, not just whether throw five is available.
                probe.can_change[1] |= balls - left == 3;
                if last >= p.hp && p.med && max.min(p.hp + 20) > last {
                    p.med = false;
                    p.hp = (p.hp + 20).min(max);
                    last = last.max(reply(t, &mut encounter, &mut p, wild, moves, harsh));
                    if p.hp == 0 {
                        return None;
                    }
                }
                if last >= p.hp && left > 1 {
                    break;
                }
                // Approximate Gen III full-HP, no status, ordinary ball.
                if encounter.get(255) < 85 {
                    let mut new = make(t, s, level, &mut Dice(key ^ 0x578b02), p.shift);
                    // On the extra holdout the stats and attacks that made
                    // the catch hard are exactly the ones the runner gets.
                    // The keep/scout decision gets none of them.
                    if linked {
                        new.actor = wild;
                        new.hp = wild.stats[0];
                        new.moves = moves.map(Clone::clone);
                        new.pp = moves.map(|m| u32::from(m.pp));
                    }
                    new.med = p.med;
                    probe.caught = true;
                    return Some(new);
                }
                last = last.max(reply(t, &mut encounter, &mut p, wild, moves, harsh));
                if p.hp == 0 {
                    return None;
                }
            }
        }
        let mut n = 0;
        loop {
            if p.hp * 3 < max && p.med {
                p.med = false;
                p.hp = (p.hp + 20).min(max);
            } else if encounter.get(256) < run_chance(p.actor.stats[3], wild.stats[3], n) {
                break;
            } else {
                n += 1;
            }
            reply(t, &mut encounter, &mut p, wild, moves, harsh);
            if p.hp == 0 {
                return None;
            }
        }
        if seek || p.hp * 2 < max {
            break;
        }
        // This is after an escape, never a free switch out of an encounter.
        if step + 1 < 160 && p.hp * 4 < max * 3 {
            probe.stops[1] = true;
            if probe.retreat_hurt {
                break;
            }
        }
    }
    Some(p)
}
pub(super) fn row(t: &Tables, key: u64, budget: usize, shift: bool) -> Row {
    pair(t, key, budget, shift, false)
}
pub(super) fn linked(t: &Tables, key: u64, budget: usize, shift: bool) -> Row {
    pair(t, key, budget, shift, true)
}
fn pair(t: &Tables, key: u64, budget: usize, shift: bool, linked: bool) -> Row {
    let mut g = Dice(key);
    let s = species(t, &mut g);
    let l = 7 + g.get(3);
    let lead = make(t, s, l, &mut g, shift);
    let x = player::crossing::features(lead.actor, &lead.moves, &t.chart);
    debug_assert_eq!(x, available(&lead, t, true));
    let strength = player::checkpoint_strength(lead.actor, &lead.moves, &t.chart);
    let test = |p| forest(p, t, key ^ 0xabc11, budget, true);
    let stay = test(lead.clone());
    let scout = std::array::from_fn(|i| match travel(t, lead.clone(), key, i != 0, linked) {
        None => ResultRow::default(),
        Some(p)
            if p.med == lead.med
                && p.hp == lead.hp
                && p.actor.stats == lead.actor.stats
                && p.actor.types == lead.actor.types
                && p.moves.each_ref().map(|m| m.id) == lead.moves.each_ref().map(|m| m.id) =>
        {
            stay
        }
        Some(p) => test(p),
    });
    Row {
        x,
        strength,
        stay,
        scout,
    }
}
#[test]
fn chance_bounds() {
    assert_eq!(run_chance(10, 10, 0), 256);
    assert_eq!(run_chance(10, 20, 0), 64);
    assert_eq!(run_chance(10, 20, 1), 94);
    assert_eq!(run_chance(10, 20, 7), 256);
    assert_eq!((0..100).filter(|&i| land(i).1 >= 8).count(), 32);
    assert_eq!(land(98), (3, 9));
}
