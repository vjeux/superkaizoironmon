//! Decision 292 of the Ledian → Jolteon run. Only the public menu.
//! Never load its randomized opponent, damage rolls, or any alternate tape.
use super::*;

#[test]
fn jolteon_prices_the_last_heal_against_gyarados() {
    let v = View {
        mine: Actor {
            types: [13, 13],
            ability: 27,
            level: 52,
            stats: [121, 45, 79, 132, 313, 92],
        },
        hp: 43,
        moves: [
            (295, 14, 70, 100, 5),
            (31, 0, 15, 85, 20),
            (75, 12, 55, 95, 25),
            (299, 10, 85, 90, 10),
        ]
        .map(|(id, kind, power, accuracy, pp)| Move {
            id,
            kind,
            power,
            accuracy,
            pp,
            contact: matches!(id, 31 | 299),
            ..Default::default()
        }),
        pp: [0, 20, 19, 4],
        foe: crate::rom::Species {
            id: 130,
            base: [95, 125, 79, 81, 60, 100],
            types: [11, 2],
            ..Default::default()
        },
        level: 44,
        pixels: 48,
        lab: false,
        disabled: 0,
        last_forbidden: 0,
        long_window: true,
    };
    // All 17 types matter to the PP reserve prices. Only three attacks have PP.
    let mut chart = [[10; 18]; 18];
    for (kind, weak, resist) in [
        (0, &[][..], &[5, 8][..]),
        (12, &[4, 5, 11][..], &[2, 3, 6, 8, 10, 12, 16][..]),
        (10, &[6, 8, 12, 15][..], &[5, 10, 11, 16][..]),
    ] {
        for &k in weak {
            chart[kind][k] = 20;
        }
        for &k in resist {
            chart[kind][k] = 5;
        }
    }
    chart[0][7] = 0;
    let plan = |budget, price| {
        search(
            &v,
            &Notes::default(),
            &chart,
            Context {
                mask: 30,
                heal: 50,
                share_hits: true,
                runner_bst: 525,
                weather: Some(2),
                pp_reserve: true,
                test_bag_price: price,
                ..Default::default()
            },
            budget,
        )
        .unwrap()
    };
    let base = plan(12288, None);
    println!("original {} {}", base.first + 1, base.report);
    for budget in [12288, 196608] {
        for price in [380, 190, 0] {
            let forecast = plan(budget, Some(price));
            println!(
                "{budget} price={price} choice={} {}",
                forecast.first + 1,
                forecast.report
            );
            if budget == 12288 && price == 380 {
                assert_eq!(forecast.report, base.report);
            }
        }
    }
    assert_eq!(base.first, 2);
    assert!(
        base.report
            .contains("3:n=4608,value=9473,clear=3261,ko=1347")
    );
    assert!(
        base.report
            .contains("5:n=4608,value=9344,clear=3286,ko=1322")
    );
}
