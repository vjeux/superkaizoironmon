use crate::{
    blind::permitted,
    player::{Notes, View, learn},
    rom::{Move, Species},
    scout::Actor,
    tape,
};
use std::collections::BTreeSet;
#[test]
fn learn_immunity_only_from_battle_text() {
    let mut chart = [[10; 18]; 18];
    chart[4][13] = 20;
    chart[4][8] = 20;
    chart[2][13] = 5;
    chart[2][8] = 5;
    let mut v = View {
        mine: Actor {
            stats: [146, 101, 60, 80, 22, 50],
            types: [10; 2],
            ability: 1,
            level: 31,
        },
        hp: 146,
        moves: [
            Move {
                id: 155,
                power: 50,
                kind: 4,
                accuracy: 90,
                pp: 10,
                ..Move::default()
            },
            Move {
                id: 198,
                power: 25,
                kind: 4,
                accuracy: 80,
                pp: 10,
                ..Move::default()
            },
            Move {
                id: 177,
                power: 100,
                kind: 2,
                accuracy: 95,
                pp: 5,
                ..Move::default()
            },
            Move::default(),
        ],
        pp: [8, 10, 2, 0],
        foe: Species {
            id: 81,
            base: [25, 35, 70, 45, 95, 55],
            types: [13, 8],
            ..Species::default()
        },
        level: 27,
        pixels: 48,
        lab: false,
        disabled: 0,
        last_forbidden: 0,
        long_window: false,
    };
    let mut notes = Notes::default();
    let mut fast = v.clone();
    fast.mine.stats[3] = 1000;
    let mut slow = v.clone();
    slow.mine.stats[3] = 1;
    assert_eq!(crate::player::tempo(&fast), (48, 0));
    assert_eq!(crate::player::tempo(&slow), (0, 0));
    assert_eq!(notes.decide(&v, &chart), Some(0));
    v.pp[0] -= 1;
    notes.record("ARCANINE USED BONEMERANG!");
    notes.record("FOE MAGNEMITE MAKES GROUND MOVES MISS WITH LEVITATE!");
    notes.record("FOE MAGNEMITE USED CURSE!");
    notes.record("FOE MAGNEMITE'S DEFENSE ROSE!");
    assert_eq!(notes.immunity, 26);
    let ctx = crate::player::tree::Context {
        mask: 15,
        ..Default::default()
    };
    let pick = crate::player::tree::search(&v, &notes, &chart, ctx, 3072).unwrap();
    assert_eq!(pick.first, 2, "{pick:?}");
    assert!(!pick.report.contains("1:n=") && !pick.report.contains("2:n="));
    assert_eq!(
        pick.report,
        crate::player::tree::search(&v, &notes, &chart, ctx, 3072)
            .unwrap()
            .report
    );
    assert!(pick.transitions > pick.nodes);
    assert_eq!(notes.decide(&v, &chart), Some(2));
    notes.record("ARTIST MALLORIE SENT OUT MAGNEMITE!");
    assert_eq!(notes.immunity, 0);
    assert_eq!(notes.enemy_def, [0, 0]);
    assert_eq!(notes.decide(&v, &chart), Some(0));
}
#[test]
fn account_for_a_faster_announced_solar_release() {
    use crate::player::tree::{Context, search};
    let mut chart = [[10; 18]; 18];
    chart[12][11] = 20;
    let mut v = View {
        mine: Actor {
            stats: [70, 31, 31, 15, 48, 8],
            types: [11, 15],
            ability: 72,
            level: 18,
        },
        hp: 70,
        moves: std::array::from_fn(|_| Move::default()),
        pp: [5, 5, 0, 0],
        foe: Species {
            id: 45,
            base: [75, 80, 85, 50, 110, 90],
            types: [12, 3],
            ..Default::default()
        },
        level: 18,
        pixels: 1,
        lab: false,
        disabled: 0,
        last_forbidden: 0,
        long_window: true,
    };
    v.moves[0] = Move {
        id: 82,
        kind: 16,
        power: 1,
        accuracy: 100,
        pp: 10,
        ..Default::default()
    };
    v.moves[1] = Move {
        id: 98,
        kind: 0,
        power: 40,
        accuracy: 100,
        pp: 30,
        priority: 1,
        ..Default::default()
    };
    let ctx = Context {
        mask: 3,
        solar_release: true,
        seen_faster: Some(false),
        ..Default::default()
    };
    let s = search(&v, &Notes::default(), &chart, ctx, 3072).unwrap();
    assert_eq!(s.first, 1, "{s:?}");
}
#[test]
fn public_planner_races_heals_against_knockouts() {
    use crate::player::race::{Act, DEPLOY};
    let chart = [[10; 18]; 18];
    let mut v = View {
        mine: Actor {
            stats: [90, 90, 55, 140, 60, 60],
            types: [0, 0],
            level: 25,
            ability: 0,
        },
        hp: 15,
        moves: [
            Move {
                id: 33,
                kind: 0,
                power: 80,
                accuracy: 100,
                pp: 20,
                ..Move::default()
            },
            Move::default(),
            Move::default(),
            Move::default(),
        ],
        pp: [20, 0, 0, 0],
        foe: Species {
            id: 10,
            base: [50; 6],
            types: [3; 2],
            ..Species::default()
        },
        level: 20,
        pixels: 1,
        lab: false,
        disabled: 0,
        last_forbidden: 0,
        long_window: true,
    };
    let mut notes = Notes::default();
    notes.incoming = 32;
    use crate::player::tree::{Context, search};
    let mut ctx = Context {
        mask: 31,
        heal: 20,
        ..Default::default()
    };
    assert_eq!(search(&v, &notes, &chart, ctx, 3072).unwrap().first, 0);
    let cure = Context {
        mask: 32,
        paralyzed: true,
        ..Default::default()
    };
    assert_eq!(search(&v, &notes, &chart, cure, 768).unwrap().first, 5);
    assert!(
        search(
            &v,
            &notes,
            &chart,
            Context {
                mask: 32,
                ..Default::default()
            },
            768
        )
        .is_none()
    );
    let dual = Context {
        mask: 49,
        burn: true,
        heal: 20,
        ..Default::default()
    };
    let evidence = search(&v, &notes, &chart, dual, 1536).unwrap().report;
    assert!(evidence.contains("5:n=") && evidence.contains("6:n="));
    assert_eq!(notes.race(&v, &chart, 20, DEPLOY), Some(Act::Attack(0)));
    let mut notes = Notes::default();
    notes.incoming = 32;
    v.mine.stats[3] = 1;
    ctx.heal = 75;
    assert_eq!(search(&v, &notes, &chart, ctx, 3072).unwrap().first, 4);
    ctx.mask = 15;
    assert_eq!(search(&v, &notes, &chart, ctx, 3072).unwrap().first, 0);
    assert_eq!(notes.race(&v, &chart, 75, DEPLOY), Some(Act::Heal));
    assert!(notes.previous.is_none());
    v.disabled = 33;
    assert_eq!(notes.race(&v, &chart, 0, DEPLOY), None);
    v.moves[0].id = 15;
    v.disabled = 0;
    assert_eq!(notes.race(&v, &chart, 0, DEPLOY), None);
}
#[test]
fn visible_ability_adjusts_kick_accuracy() {
    let m = Move {
        kind: 0,
        accuracy: 75,
        ..Move::default()
    };
    assert_eq!(crate::player::accuracy(&m, 14), 97);
    assert_eq!(crate::player::accuracy(&m, 55), 60);
    assert_eq!(crate::player::accuracy(&m, 0), 75);
}
#[test]
fn visible_locks() {
    let mut n = Notes::default();
    n.record("CHOICE BAND'S EFFECT ALLOWS ONLY ICE PUNCH TO BE USED! ");
    use crate::player::Name;
    assert_eq!(n.choice_band, Name::from_display("ICE PUNCH"));
    n.record("TAUROS CAN'T USE THE SEALED IRON TAIL! ");
    assert_eq!(n.sealed[0], Name::from_display("IRON TAIL").unwrap());
    assert!(!std::mem::needs_drop::<Notes>());
    assert!(std::mem::size_of::<Notes>() <= 128);
}
#[test]
fn coached_witnesses_are_complete_and_distinct() {
    let rows = include_str!("../../../routes/blind/coached.tsv");
    let mut seeds = BTreeSet::new();
    for src in [
        include_str!("../../../routes/blind/draws-001.tsv"),
        include_str!("../../../routes/blind/draws-002.tsv"),
        include_str!("../../../routes/blind/draws-003.tsv"),
        include_str!("../../../routes/blind/draws-004.tsv"),
        include_str!("../../../routes/blind/draws-005.tsv"),
        include_str!("../../../routes/blind/draws-006.tsv"),
        include_str!("../../../routes/blind/draws-007.tsv"),
        include_str!("../../../routes/blind/draws-008.tsv"),
    ] {
        for row in src.lines() {
            seeds.insert(row.split('\t').nth(1).unwrap());
        }
    }
    let games = rows.lines().enumerate().map(|(index, row)| {
        let num = index + 1;
        let base = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../routes/blind");
        let tape = std::fs::read_to_string(base.join(format!("coach-{num:02}.route"))).unwrap();
        let log = std::fs::read_to_string(base.join(format!("coach-{num:02}.txt"))).unwrap();
        let reviews = std::fs::read_to_string(base.join(format!("what-if-{num:02}.tsv"))).unwrap();
        assert_eq!(
            row.split('\t').next().unwrap().parse::<usize>().unwrap(),
            num
        );
        (tape, log, reviews.lines().count())
    });
    assert!(rows.lines().count() >= 5);
    for ((tape, log, count), row) in games.zip(rows.lines()) {
        let frames = tape::expand(&tape).unwrap().len();
        let mut fields = row.split('\t');
        fields.next();
        assert!(seeds.insert(fields.next().unwrap()));
        let result = fields.nth(1).unwrap();
        assert!(result.starts_with(&format!("frames={frames} ")));
        assert!(log.trim_end().ends_with(result));
        let mut n = 0;
        let mut actions = vec![];
        for l in log.lines() {
            if let Some(a) = l.strip_prefix("legal: ") {
                actions = a.split_ascii_whitespace().collect()
            }
            if let Some(c) = l.strip_prefix("commit\t") {
                n += 1;
                let mut entry = c.split('\t');
                assert_eq!(entry.next().unwrap().parse::<usize>().unwrap(), n);
                assert!(actions.contains(&entry.next().unwrap()));
                assert!(!entry.next().unwrap().is_empty());
                actions.clear();
            }
        }
        assert_eq!(n, count);
    }
}
#[test]
fn field_tapes_are_append_only() {
    for (before, after, n) in [
        (
            include_str!("../../../routes/blind/snorlax.route"),
            include_str!("../../../routes/blind/snorlax-surge.route"),
            340025,
        ),
        (
            include_str!("../../../routes/blind/milotic-teleport.route"),
            include_str!("../../../routes/blind/milotic-balls.route"),
            326485,
        ),
    ] {
        let keys = tape::expand(after).unwrap();
        assert_eq!(keys.len(), n);
        assert!(keys.starts_with(&tape::expand(before).unwrap()));
    }
}
#[test]
fn fourth_accounting() {
    let draws = include_str!("../../../routes/blind/draws-004.tsv");
    let out = include_str!("../../../routes/blind/results-004.tsv");
    let fixes = include_str!("../../../routes/blind/lab-completions-004.tsv");
    assert_eq!(draws.lines().count(), out.lines().count());
    let mut open = fixes.lines().skip(1);
    let mut lab_wins = 0;
    for (d, r) in draws.lines().zip(out.lines()) {
        assert!(r.starts_with(d));
        if !r.contains("wins=0 ") {
            lab_wins += 1;
            continue;
        }
        if r.ends_with("lead fainted") {
            continue;
        }
        let f = open.next().unwrap().split('\t').collect::<Vec<_>>();
        assert_eq!(f[0], d.split('\t').next().unwrap());
        assert!(r.contains(&format!("frames={} ", f[1])));
        lab_wins += usize::from(f[3] == "won then retired");
    }
    assert!(open.next().is_none());
    assert_eq!(lab_wins, 843);
    assert_eq!(
        out.lines()
            .filter(|s| s
                .split("wins=")
                .nth(1)
                .unwrap()
                .split_whitespace()
                .next()
                .unwrap()
                .parse::<usize>()
                .unwrap()
                >= 9)
            .count(),
        7
    );
    assert_eq!(
        tape::expand(include_str!("../../../routes/blind/vaporeon.route"))
            .unwrap()
            .len(),
        213650
    );
}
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
    // The entire HM friend's record is forbidden, even during teaching.
    for addr in 0x20242e8..0x202434c {
        for n in [1, 2, 4] {
            assert!(!permitted(addr, n, sb));
        }
    }
    for addr in sb + 0x3b8..sb + 0x430 {
        assert_eq!(permitted(addr, 2, sb), (addr - sb).is_multiple_of(4));
        assert!(!permitted(addr, 4, sb));
    }
    // The public Balls pocket is now read like Key Items. Permit only
    // aligned, two-byte item IDs, not quantities or any adjoining data.
    for addr in sb + 0x430..sb + 0x464 {
        assert_eq!(permitted(addr, 2, sb), (addr - sb).is_multiple_of(4));
        assert!(!permitted(addr, 1, sb));
        assert!(!permitted(addr, 4, sb));
    }
    assert!(!permitted(sb + 0x464, 2, sb));
}
#[test]
fn disjoint_draws_and_complete_accounting() {
    let first = include_str!("../../../routes/blind/draws-001.tsv");
    let second = include_str!("../../../routes/blind/draws-002.tsv");
    let third = include_str!("../../../routes/blind/draws-003.tsv");
    assert_eq!(third.lines().count(), 4800);
    let batch = include_str!("../../../routes/blind/results-002.tsv");
    let lab = include_str!("../../../routes/blind/lab-completions-002.tsv");
    let mut fixes = lab.lines().skip(1);
    let mut won = 0;
    assert_eq!(batch.lines().count(), 960);
    for (draw, row) in second.lines().zip(batch.lines()) {
        assert!(row.starts_with(&format!("{draw}\tframes=")));
        if row.ends_with("wins=0 status=no modeled legal move") {
            let f = fixes.next().unwrap().split('\t').collect::<Vec<_>>();
            assert_eq!(f[0], draw.split('\t').next().unwrap());
            assert!(row.contains(&format!("frames={} ", f[1])));
            assert!(f[2].parse::<usize>().unwrap() > f[1].parse::<usize>().unwrap());
            won += usize::from(f[3] == "won then retired");
        } else if row.contains("wins=0 ") {
            assert!(row.ends_with("lead fainted"))
        } else {
            won += 1;
        }
    }
    assert_eq!(won, 257);
    assert!(fixes.next().is_none());
    let fourth = include_str!("../../../routes/blind/draws-004.tsv");
    assert_eq!(fourth.lines().count(), 3200);
    let third_report = include_str!("../../../routes/blind/results-003.tsv");
    assert_eq!(third_report.lines().count(), 4800);
    for (draw, result) in third.lines().zip(third_report.lines()) {
        assert!(result.starts_with(&format!("{draw}\tframes=")));
    }
    assert_eq!(
        third_report
            .lines()
            .filter(|l| !l.contains("wins=0 "))
            .count(),
        1320
    );
    for (src, frames, won) in [
        (
            include_str!("../../../routes/blind/weezing.route"),
            187609,
            23,
        ),
        (
            include_str!("../../../routes/blind/arcanine.route"),
            222683,
            27,
        ),
    ] {
        assert_eq!(tape::expand(src).unwrap().len(), frames);
        assert!(third_report.contains(&format!("frames={frames} wins={won} ")));
    }
    let mut used = BTreeSet::new();
    let fifth = include_str!("../../../routes/blind/draws-005.tsv");
    assert_eq!(fifth.lines().count(), 9600);
    let sixth = include_str!("../../../routes/blind/draws-006.tsv");
    assert_eq!(sixth.lines().count(), 640);
    let seventh = include_str!("../../../routes/blind/draws-007.tsv");
    assert_eq!(seventh.lines().count(), 4800);
    let eighth = include_str!("../../../routes/blind/draws-008.tsv");
    for (draws, results, badges, no_balls, stops, lab_wins) in [
        (
            eighth,
            include_str!("../../../routes/blind/results-008.tsv"),
            11,
            2,
            1,
            1245,
        ),
        (
            fifth,
            include_str!("../../../routes/blind/results-005.tsv"),
            12,
            4,
            2,
            2457,
        ),
        (
            sixth,
            include_str!("../../../routes/blind/results-006.tsv"),
            1,
            1,
            0,
            178,
        ),
        (
            seventh,
            include_str!("../../../routes/blind/results-007.tsv"),
            4,
            4,
            2,
            1273,
        ),
    ] {
        assert_eq!(draws.lines().count(), results.lines().count());
        for (d, r) in draws.lines().zip(results.lines()) {
            assert!(r.starts_with(&format!("{d}\tframes=")));
        }
        let wins = results
            .lines()
            .map(|l| {
                l.split_once("wins=")
                    .unwrap()
                    .1
                    .split_whitespace()
                    .next()
                    .unwrap()
                    .parse::<usize>()
                    .unwrap()
            })
            .collect::<Vec<_>>();
        assert_eq!(wins.iter().filter(|&&n| n >= 9).count(), badges);
        assert_eq!(
            results.matches("all three starters banned").count(),
            no_balls
        );
        assert_eq!(
            results
                .matches("wins=0 status=no permitted modeled move")
                .count(),
            stops
        );
        assert_eq!(wins.iter().filter(|&&n| n != 0).count(), lab_wins);
    }
    for (src, frames) in [
        (include_str!("../../../routes/blind/snorlax.route"), 305221),
        (include_str!("../../../routes/blind/milotic.route"), 290761),
        (
            include_str!("../../../routes/blind/milotic-teleport.route"),
            323764,
        ),
    ] {
        assert_eq!(tape::expand(src).unwrap().len(), frames);
    }
    assert_eq!(eighth.lines().count(), 4800);
    for data in [first, second, third, fourth, fifth, sixth, seventh, eighth] {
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
