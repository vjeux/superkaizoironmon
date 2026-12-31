use crate::{
    blind::permitted,
    player::{Notes, View, learn},
    rom::{Move, Species},
    scout::Actor,
    tape,
};
use std::collections::BTreeSet;
#[test]
fn only_public_opponent_fields() {
    let sb = 0x202552c;
    for addr in 0x2023c3c..0x2023d44 {
        for n in [1, 2, 4] {
            assert_eq!(
                permitted(addr, n, sb),
                matches!((addr, n), (0x2023c3c, 2) | (0x2023c66, 1))
            );
        }
    }
    for addr in 0x202402c..0x2024284 {
        for n in [1, 2, 4] {
            assert!(!permitted(addr, n, sb));
        }
    }
}
#[test]
fn disjoint_draws_and_complete_accounting() {
    let first = include_str!("../../../routes/blind/draws-001.tsv");
    let second = include_str!("../../../routes/blind/draws-002.tsv");
    let mut used = BTreeSet::new();
    for data in [first, second] {
        for (i, l) in data.lines().enumerate() {
            let row = l.split('\t').collect::<Vec<_>>();
            assert_eq!(row.len(), 3);
            assert_eq!(row[0].parse::<usize>().unwrap(), i + 1);
            let seed = row[1].parse::<u64>().unwrap();
            assert!((2_000_000_000..1 << 48).contains(&seed));
            assert!(used.insert(seed));
            assert!(matches!(
                row[2],
                "123" | "132" | "213" | "231" | "312" | "321"
            ));
        }
    }
    let log = include_str!("../../../routes/blind/pilot.tsv");
    assert_eq!(log.lines().count(), 96);
    assert_eq!(first.lines().count(), 96);
    assert_eq!(second.lines().count(), 960);
    for (row, result) in first.lines().zip(log.lines()) {
        assert!(result.starts_with(&format!("{row}\tframes=")));
        assert!(
            result.contains("lead fainted")
                || result.ends_with("retired after lab") && !result.contains("wins=0 ")
        );
    }
    assert_eq!(log.lines().filter(|s| s.contains("wins=0 ")).count(), 64);
    assert_eq!(
        log.lines()
            .filter(|s| s.ends_with("retired after lab"))
            .count(),
        24
    );
    let keys = tape::expand(include_str!("../../../routes/blind/pilot-006.route")).unwrap();
    assert_eq!(keys.len(), 88760);
}
#[test]
fn avoids_hms_and_learns_into_the_weak_slot() {
    let mut chart = [[10; 18]; 18];
    chart[10][8] = 20; // Fire covers Steel
    chart[13][11] = 20; // Electric covers Water
    chart[15][16] = 20; // Ice covers Dragon
    let a = Actor {
        stats: [65, 20, 30, 40, 50, 30],
        types: [11, 11],
        ability: 11,
        level: 19,
    };
    let m = |id, power, kind| Move {
        id,
        power,
        kind,
        accuracy: 100,
        pp: 15,
        ..Default::default()
    };
    let mut v = View {
        mine: a,
        hp: 60,
        moves: [m(53, 95, 10), m(85, 95, 13), m(57, 95, 11), m(58, 95, 15)],
        pp: [15; 4],
        foe: Species {
            id: 25,
            base: [50; 6],
            types: [13; 2],
            ..Default::default()
        },
        level: 12,
        pixels: 48,
        lab: false,
        disabled: 0,
        last_forbidden: 0,
        long_window: false,
    };
    let mut n = Notes::default();
    let slot = n.decide(&v, &chart).unwrap();
    assert_ne!(slot, 2);
    v.pp = [0, 0, 15, 0];
    assert!(n.decide(&v, &chart).is_none());
    // Forget a status move rather than a coverage move; HMs can't be forgotten here.
    v.moves[2] = m(45, 0, 0);
    assert_eq!(learn(a, &v.moves, &m(323, 150, 11), &chart), Some(2));
}
