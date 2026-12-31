//! Reachability while already airborne or underground. Resolve only *after*
//! the reply has been selected, without revealing our intended action.
//! FireRed battle scripts EffectThunder, EffectSkyUppercut, EffectGust,
//! EffectTwister and HitsAllWithUndergroundBonusLoop.
use super::World;

fn multiplier(charge: usize, attack: usize) -> u32 {
    match (charge, attack) {
        (340, 87 | 327) => 1, // Thunder, Sky Uppercut
        (340, 16 | 239) => 2, // Gust, Twister
        (91, 89 | 222) => 2,  // Earthquake, Magnitude
        (91 | 340, _) => 0,
        _ => 1,
    }
}
/// None means no direct hit. Other cases still check the ordinary hit roll.
pub(super) fn exposed(mut w: World, charge: usize) -> Option<World> {
    let factor = multiplier(charge, w.selected.id);
    if factor == 0 {
        return None;
    }
    w.hit *= factor;
    w.selected.hit *= factor;
    Some(w)
}
#[test]
fn exceptions_are_move_specific() {
    for (attack, air, buried) in [
        (87, 1, 0),
        (327, 1, 0),
        (16, 2, 0),
        (239, 2, 0),
        (89, 0, 2),
        (222, 0, 2),
        (85, 0, 0),
        (0, 0, 0),
    ] {
        assert_eq!(multiplier(340, attack), air);
        assert_eq!(multiplier(91, attack), buried);
        assert_eq!(multiplier(76, attack), 1);
    }
}
