//! Offline lesson probe: trade at most 3% of ordinary type coverage to
//! retain a reliable direct answer to a possible Bug/Ghost Wonder Guard.
//! No knowledge that such a foe exists in any particular game.
use super::{Actor, Chart, Move, accuracy, fixed_lesson, legal, loadout, offensive};

fn answer(m: &Move, me: Actor, chart: &Chart) -> bool {
    let t = usize::from(m.kind);
    // Instant, repeatable, known type. Exclude conditional attacks and
    // variable-type effects even when their printed type looks favorable.
    m.usable()
        && offensive(m)
        && legal(m, me.ability, false)
        && !matches!(m.id, 138 | 173 | 237 | 252 | 255 | 264 | 311 | 353)
        && accuracy(m, me.ability) >= 90
        && u32::from(chart[t][6]) * u32::from(chart[t][7]) > 100
}
pub(crate) fn choose<const PER_MILLE: u64>(
    me: Actor,
    set: &[Move; 4],
    new: &Move,
    chart: &Chart,
) -> Option<usize> {
    let ordinary = fixed_lesson(me, set, new, chart);
    let removed = ordinary?;
    if me.level < 30
        || !answer(&set[removed], me, chart)
        || answer(new, me, chart)
        || set
            .iter()
            .enumerate()
            .any(|(i, m)| i != removed && answer(m, me, chart))
        || set
            .iter()
            .any(|m| matches!(m.id, 15 | 19 | 57 | 70 | 127 | 148 | 249 | 291))
    {
        return ordinary;
    }
    let mut normal = set.each_ref();
    normal[removed] = new;
    let max = loadout(normal, me, chart);
    let mut best = loadout(set.each_ref(), me, chart);
    let mut alternative = None;
    for i in 0..4 {
        if i == removed {
            continue;
        }
        let mut next = set.each_ref();
        next[i] = new;
        let value = loadout(next, me, chart);
        if value > best {
            best = value;
            alternative = Some(i);
        }
    }
    assert!(PER_MILLE <= 30);
    if best * 1000 >= max * (1000 - PER_MILLE) {
        alternative
    } else {
        ordinary
    }
}
#[test]
fn protective_slot_must_be_usable_and_super_effective_against_both_types_combined() {
    let me = Actor {
        stats: [121, 36, 41, 95, 85, 123],
        types: [13, 13],
        ability: 27,
        level: 36,
    };
    let mut chart = [[10; 18]; 18];
    chart[7][7] = 20;
    chart[1][7] = 0;
    chart[1][6] = 5;
    chart[12][6] = 5;
    let mut m = Move {
        id: 247,
        power: 80,
        pp: 15,
        kind: 7,
        accuracy: 100,
        ..Default::default()
    };
    assert!(answer(&m, me, &chart));
    assert!(!answer(&m, Actor { ability: 37, ..me }, &chart));
    m.accuracy = 80;
    assert!(!answer(&m, me, &chart));
    m.accuracy = 100;
    m.kind = 12;
    m.id = 302;
    assert!(!answer(&m, me, &chart));
    m.kind = 1;
    m.id = 280;
    assert!(!answer(&m, me, &chart));
}
