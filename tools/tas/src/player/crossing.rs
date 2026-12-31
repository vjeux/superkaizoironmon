//! One frozen keep/scout decision. Inputs: our own Summary and public stock
//! definitions only. No encounter, opponent, seed, game or planner handle.
use super::{Actor, Chart, Move, checkpoint_strength};
pub(crate) type X = [f64; 18];
// `crossing STOCK 40000 12288 911750000` training split. Rule 3 frozen
// on its separate development set; average utility, not a probability.
pub(crate) const FIT: [X; 2] = [
    [
        0.03524793930116686,
        -0.10450038172745583,
        -0.07170202077653316,
        0.07006530475841434,
        -0.023976258497634854,
        -0.0033897675158110676,
        0.02586452886310385,
        0.06715467602205726,
        0.0074472075427817995,
        -0.16418894121680302,
        0.018402959970219297,
        -0.0007608831381433447,
        -0.028590184820782443,
        -0.026434525580278284,
        0.005001667386385706,
        0.006849902039006411,
        -0.015223768431451004,
        -0.008345262618983478,
    ],
    [
        0.03313771877132328,
        -0.10749688122170407,
        -0.08757946926798639,
        0.060362398834138534,
        -0.018372168278066082,
        -0.0036983118224094575,
        0.012867635266530758,
        0.060560589434161385,
        0.00818385284588725,
        -0.155017573161102,
        0.027455828209804366,
        -0.0016728341468879528,
        -0.02665964244028422,
        -0.026904301693781114,
        0.00685984132153337,
        0.0076423415584825375,
        -0.01374452883619411,
        -0.010855893024646126,
    ],
];
pub(crate) fn features(a: Actor, moves: &[Move; 4], chart: &Chart) -> X {
    let [h, atk, def, speed, spa, spd] = a.stats.map(f64::from);
    let s = checkpoint_strength(a, moves, chart) as f64;
    let coverage = (s / 50000.).ln_1p();
    let top = moves
        .iter()
        .filter(|m| m.power > 1)
        .map(|m| {
            f64::from(m.power)
                * if m.kind <= 8 { atk } else { spa }
                * if a.types.contains(&m.kind) { 1.5 } else { 1. }
                * f64::from(if m.accuracy == 0 { 100 } else { m.accuracy })
                / 100.
        })
        .fold(0., f64::max)
        / 2000.;
    let swift = speed / 20.;
    let bulk = h * def.min(spd) / 600.;
    let has = |id| f64::from(moves.iter().any(|m| m.id == id));
    [
        1.,
        coverage,
        coverage * coverage,
        swift,
        swift * swift,
        f64::from(speed < 13.),
        bulk,
        top,
        top * swift,
        top * bulk,
        swift * bulk,
        f64::from(a.level) - 8.,
        atk / 20.,
        spa / 20.,
        def / 20.,
        spd / 20.,
        has(294) + has(347),
        has(14) + has(349),
    ]
}
pub(crate) fn value(x: X) -> f64 {
    FIT.iter()
        .map(|w| x.iter().zip(w).map(|(a, b)| a * b).sum::<f64>())
        .sum::<f64>()
        * 0.5
}
#[test]
fn always_hit_and_weak_runner() {
    let mut moves: [Move; 4] = Default::default();
    let mut actor = Actor {
        level: 8,
        stats: [30, 10, 10, 10, 10, 10],
        types: [10, 10],
        ability: 0,
    };
    let chart = [[10; 18]; 18];
    let weak = features(actor, &moves, &chart);
    assert!(value(weak) > 0.);
    moves[0] = Move {
        id: 53,
        power: 95,
        pp: 15,
        kind: 10,
        ..Default::default()
    };
    let sure = features(actor, &moves, &chart);
    moves[0].accuracy = 100;
    assert_eq!(sure, features(actor, &moves, &chart));
    actor.stats = [48, 30, 30, 30, 30, 30];
    assert!(value(features(actor, &moves, &chart)) < 0.);
}
