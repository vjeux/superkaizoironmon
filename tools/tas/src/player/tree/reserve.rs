//! Price scarce attacks by what a runner could use instead against future
//! public types. The only inputs are its own menu, its stats and the chart.
use super::{Chart, View, accuracy, effective, power};

pub(super) fn prices(v: &View, chart: &Chart, runner_bst: u16) -> [i32; 4] {
    let mut cost = [0; 4];
    for ty in (0..18).filter(|&t| t != 9) {
        let score: [u64; 4] = std::array::from_fn(|i| {
            let m = &v.moves[i];
            if v.pp[i] == 0
                || !super::super::legal_for(m, v.mine.ability, false, runner_bst)
                || !effective(m)
                || m.kind >= 18
                || matches!(
                    m.id,
                    12 | 32 | 68 | 90 | 138 | 165 | 243 | 252 | 255 | 264 | 283 | 329 | 353
                )
            {
                return 0;
            }
            let off = v.mine.stats[if m.kind <= 8 { 1 } else { 4 }];
            let stab = if v.mine.types.contains(&m.kind) { 3 } else { 2 };
            let acc = u64::from(accuracy(m, v.mine.ability));
            let p = match m.id {
                49 | 82 | 69 | 101 => 60,
                id if super::super::recharges(id) || matches!(id, 91 | 340 | 76) => 66,
                _ => u32::from(power(m, v.hp, v.mine.stats[0], false)),
            };
            u64::from(off)
                * u64::from(p)
                * stab
                * u64::from(chart[usize::from(m.kind)][ty])
                * acc
                * acc
        });
        let best = (0..4).max_by_key(|&i| score[i]).unwrap();
        let backup = (0..4)
            .filter(|&i| i != best)
            .map(|i| score[i])
            .max()
            .unwrap();
        if score[best] > 0 {
            cost[best] += ((score[best] - backup) * 100 / score[best]) as i32;
        }
    }
    cost.map(|x| (x / 6).min(160))
}
// Only tax actual spending by the simulated line. Moving a good attack from
// 1 to 0 costs more than from 9 to 8; never price a miss as a saved use.
pub(super) fn spent(cost: [i32; 4], before: [u32; 4], after: [u8; 4]) -> i32 {
    let units = |x: u32| x.min(10) + x.min(3) + x.min(1);
    (0..4)
        .map(|i| cost[i] * units(before[i]).saturating_sub(units(u32::from(after[i]))) as i32 / 2)
        .sum::<i32>()
        .min(500)
}
#[test]
fn topping_a_backup_is_not_worth_an_immediate_loss() {
    let prices = [140, 0, 10, 0];
    assert_eq!(spent(prices, [1, 5, 2, 0], [1, 4, 2, 0]), 0);
    assert_eq!(spent(prices, [1, 5, 2, 0], [0, 5, 2, 0]), 210);
    assert_eq!(spent(prices, [9, 5, 2, 0], [8, 5, 2, 0]), 70);
    assert_eq!(spent(prices, [15, 5, 2, 0], [14, 5, 2, 0]), 0);
    assert_eq!(spent(prices, [10, 5, 2, 0], [0, 0, 0, 0]), 500);
}
