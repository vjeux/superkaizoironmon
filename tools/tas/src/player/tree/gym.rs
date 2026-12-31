//! Pooled suffix outcomes, not an estimate of the particular party on this
//! cartridge. Fixed before paired validation. Values within each row are
//! relative to a full-health, one-Potion continuation from that depth.
//! `pewter-value STOCK.gba 96000 1536 1255629000`.
const RELATIVE: [[u16; 10]; 7] = [
    [2382, 4288, 6933, 8677, 9878, 3236, 5170, 7374, 8907, 10000],
    [1040, 2460, 5117, 7568, 9660, 1842, 3544, 5941, 8113, 10000],
    [586, 1693, 3936, 6613, 9318, 1242, 2674, 4951, 7481, 10000],
    [394, 1162, 3049, 5715, 8980, 890, 2003, 4114, 6876, 10000],
    [303, 969, 2580, 5106, 8501, 745, 1713, 3672, 6417, 10000],
    [250, 773, 2225, 4582, 8273, 600, 1408, 3240, 6122, 10000],
    [253, 814, 2102, 4413, 8041, 639, 1478, 3112, 5876, 10000],
];
/// Interpolate at the actual integer HP used in training. Do not extrapolate
/// this one-Potion model to large heals, cure effects, or to a different gym.
pub(super) fn relative(left: u8, hp: u32, max: u32, potion: bool) -> i32 {
    assert!((1..=7).contains(&left) && (1..=max).contains(&hp) && max >= 8);
    let row = RELATIVE[(left - 1) as usize];
    let off = 5 * usize::from(potion);
    let upper = (1..=4).find(|&i| hp <= max * i / 4).unwrap();
    let x0 = (max * (upper - 1) / 4).max(1);
    let x1 = max * upper / 4;
    let i = off + upper as usize;
    ((u32::from(row[i - 1]) * (x1 - hp) + u32::from(row[i]) * (hp - x0)) / (x1 - x0)) as i32
}
#[test]
fn boundaries_and_monotonicity() {
    for n in 1..=7 {
        for max in 40..=124 {
            let mut prev = 0;
            for hp in 1..=max {
                let value = relative(n, hp, max, false);
                assert!(value >= prev);
                prev = value;
                assert!(relative(n, hp, max, true) >= value);
            }
            assert_eq!(relative(n, max, max, true), 10000);
            assert_eq!(
                relative(n, 1, max, true),
                i32::from(RELATIVE[n as usize - 1][5])
            );
        }
    }
    assert_eq!(relative(2, 19, 79, true), 3544);
    assert_eq!(relative(1, 1, 65, false), 2382);
}
