//! Early-game setup is legal in the lab and ordinary Forest trainer battles.
//! Fail closed everywhere else (particularly all gyms and the League). Use
//! only the runner's displayed stages; no opposing party data.
#[derive(Clone, Copy, Default, Debug, PartialEq, Eq)]
pub struct Stages(pub [i8; 5]); // attack, defense, speed, special attack, special defense
impl Stages {
    pub fn apply(self, id: usize) -> Option<Self> {
        let delta = match id {
            14 => [2, 0, 0, 0, 0],
            74 => [0, 0, 0, 1, 0],
            96 | 159 | 336 => [1, 0, 0, 0, 0],
            97 => [0, 0, 2, 0, 0],
            106 | 110 | 111 => [0, 1, 0, 0, 0],
            112 | 151 | 334 => [0, 2, 0, 0, 0],
            133 => [0, 0, 0, 0, 2],
            174 => [1, 1, -1, 0, 0],
            294 => [0, 0, 0, 2, 0],
            322 => [0, 1, 0, 0, 1],
            339 => [1, 1, 0, 0, 0],
            347 => [0, 0, 0, 1, 1],
            349 => [1, 0, 1, 0, 0],
            _ => return None,
        };
        Some(Self(std::array::from_fn(|i| {
            (self.0[i] + delta[i]).clamp(-6, 6)
        })))
    }
    pub fn speed_boost(&mut self, ability: u8) {
        if ability == 3 {
            self.0[2] = (self.0[2] + 1).min(6);
        }
    }
    pub fn scale(self, base: Self, index: usize, x: u32) -> u32 {
        let (a, b) = ratio(self.0[index]);
        let (c, d) = ratio(base.0[index]);
        (x * a * d / (b * c)).max(1)
    }
    pub fn permits(id: usize, lab: bool, map: u32, types: [u8; 2]) -> bool {
        (lab && map == 4003 || map == 1000)
            && !(id == 174 && types.contains(&7))
            && Self::default().apply(id).is_some()
    }
}
fn ratio(stage: i8) -> (u32, u32) {
    if stage >= 0 {
        (2 + stage as u32, 2)
    } else {
        (2, 2 + u32::from(stage.unsigned_abs()))
    }
}
#[test]
fn slowking_and_boss_guards() {
    let z = Stages::default();
    let mut boosted = z;
    boosted.speed_boost(1);
    assert_eq!(boosted, z);
    boosted.speed_boost(3);
    assert_eq!(boosted.scale(z, 2, 10), 15);
    for _ in 0..6 {
        boosted.speed_boost(3);
    }
    assert_eq!(boosted.0[2], 6);
    let a = z.apply(294).unwrap();
    assert_eq!(a.scale(z, 3, 35), 70);
    assert_eq!(a.scale(z, 0, 12), 12);
    let b = a.apply(294).unwrap();
    assert_eq!(b.scale(a, 3, 70), 105);
    let c = b.apply(294).unwrap();
    assert_eq!(c, c.apply(294).unwrap());
    let dance = z.apply(349).unwrap();
    assert_eq!(dance.scale(z, 2, 18), 27);
    assert_eq!(dance.scale(z, 3, 51), 51);
    for id in [14, 97, 111, 133, 174, 294, 339, 347, 349] {
        assert!(Stages::permits(id, false, 1000, [11, 14]));
        assert!(Stages::permits(id, true, 4003, [11, 14]));
        for map in [
            6002, 7005, 9006, 10016, 5001, 14003, 11003, 12000, 1075, 1076, 1077, 1078, 1079,
        ] {
            assert!(!Stages::permits(id, false, map, [11, 14]));
        }
    }
    assert!(!Stages::permits(174, false, 1000, [7, 7]));
    assert!(!Stages::permits(105, false, 1000, [11, 14]));
}
