//! Frozen marginal-scout experiment. Numbered games are assigned before
//! play. The player receives only its arm, never the number, seed or order.
pub const START: usize = 262_147;
pub const END: usize = START + 6 * 12_288;
pub const ENV: &str = "SKIM_FOREST_ARM_V1";
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Arm {
    Outside,
    Control,
    Scout,
}
impl Arm {
    pub fn name(self) -> &'static str {
        match self {
            Self::Outside => "off",
            Self::Control => "control",
            Self::Scout => "scout",
        }
    }
    pub fn parse(s: &str) -> Option<Self> {
        [Self::Outside, Self::Control, Self::Scout]
            .into_iter()
            .find(|a| a.name() == s)
    }
    pub fn assigned(n: usize) -> Self {
        if !(START..END).contains(&n) {
            return Self::Outside;
        }
        if (n - START).is_multiple_of(2) {
            Self::Control
        } else {
            Self::Scout
        }
    }
    pub fn margin(gain: f64) -> bool {
        (-0.04..=0.).contains(&gain)
    }
    pub fn seek(self, gain: f64) -> bool {
        gain > 0. || self == Self::Scout && Self::margin(gain)
    }
}
#[test]
fn equal_assignment_on_every_worker_and_wave() {
    assert_eq!(Arm::assigned(START - 1), Arm::Outside);
    assert_eq!(Arm::assigned(END), Arm::Outside);
    for first in (START..END).step_by(12288) {
        for part in 0..3 {
            let n = (first + part..first + 12288)
                .step_by(3)
                .filter(|&i| Arm::assigned(i) == Arm::Scout)
                .count();
            assert_eq!(n, 2048);
        }
    }
}
#[test]
fn only_change_the_marginal_band() {
    for arm in [Arm::Outside, Arm::Control, Arm::Scout] {
        assert_eq!(Arm::parse(arm.name()), Some(arm));
        assert!(arm.seek(0.001));
        assert!(!arm.seek(-0.040001));
        for x in [-0.04, -0.01, 0.] {
            assert_eq!(arm.seek(x), arm == Arm::Scout);
        }
    }
    assert_eq!(Arm::parse("unknown"), None);
}
