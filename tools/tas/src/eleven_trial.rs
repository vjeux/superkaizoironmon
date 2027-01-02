//! An eight-wave feasibility trial. Assignment is sealed by scheduled game
//! number, before launch, not by a seed, runner, progress, or outcome. Only
//! the arm name is sent to the controller, not the number or the world.
pub const ENV: &str = "SKIM_ROUTE11_V1";
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Arm {
    Outside,
    Direct,
    Train,
}
impl Arm {
    pub fn name(self) -> &'static str {
        match self {
            Self::Outside => "off",
            Self::Direct => "direct",
            Self::Train => "train",
        }
    }
    #[allow(dead_code)] // dealer only; the player never has a game number
    pub fn assigned(n: usize) -> Self {
        const FIRST: usize = 679_939;
        if !(FIRST..FIRST + 8 * 12288).contains(&n) {
            return Self::Outside;
        }
        if (n - FIRST).is_multiple_of(4) {
            Self::Direct
        } else {
            Self::Train
        }
    }
    #[allow(dead_code)] // player only
    pub fn parse(name: &str) -> Option<Self> {
        [Self::Outside, Self::Direct, Self::Train]
            .into_iter()
            .find(|a| a.name() == name)
    }
}
#[test]
fn three_to_one_in_each_stripe_and_only_in_the_prespecified_window() {
    assert_eq!(Arm::assigned(679938), Arm::Outside);
    assert_eq!(Arm::assigned(778243), Arm::Outside);
    for first in (679939..778243).step_by(12288) {
        for stripe in 0..3 {
            let mut n = [0; 3];
            for i in (first + stripe..first + 12288).step_by(3) {
                let a = Arm::assigned(i);
                n[a as usize] += 1;
                assert_eq!(Arm::parse(a.name()), Some(a));
            }
            assert_eq!(n, [0, 1024, 3072]);
        }
    }
    assert_eq!(Arm::parse("unknown"), None);
}
