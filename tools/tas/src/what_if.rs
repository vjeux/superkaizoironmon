//! Replay-free stress tests of choices. No emulator, seed, outcomes from later
//! turns or opponent tables. A hit size is a scenario, never a prediction.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Stress {
    pub failed_throw: u32,
    pub heal_then_hit: u32,
    pub heal_then_two: u32,
}
pub fn stress(hp: u32, max: u32, heal: u32, hit: u32) -> Stress {
    let healed = hp.saturating_add(heal).min(max);
    Stress {
        failed_throw: hp.saturating_sub(hit),
        heal_then_hit: healed.saturating_sub(hit),
        heal_then_two: healed.saturating_sub(hit.saturating_mul(2)),
    }
}
pub fn explain(hp: u32, max: u32, heal: u32, hit: u32) -> String {
    let s = stress(hp, max, heal, hit);
    format!(
        "If the observed {hit} HP loss repeats: failed throw or failed escape -> {} HP; heal {heal} then take a hit -> {} HP; heal then two hits -> {} HP. Success avoids that reply. No odds assumed.",
        s.failed_throw, s.heal_then_hit, s.heal_then_two
    )
}
#[test]
fn one_extra_turn_is_not_a_win() {
    assert_eq!(
        stress(8, 31, 20, 17),
        Stress {
            failed_throw: 0,
            heal_then_hit: 11,
            heal_then_two: 0
        }
    );
    assert_eq!(stress(8, 31, 20, 6).heal_then_two, 16);
    assert_eq!(stress(25, 31, 20, 6).heal_then_hit, 25);
    assert_eq!(stress(8, 31, 20, 28).heal_then_hit, 0);
}
