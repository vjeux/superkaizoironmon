//! Weather damage that a player has already seen. No engine weather flags,
//! hidden timer or data about the next send-out. Only model a storm started
//! by a move we can date from its public announcement.
#[derive(Default, Clone, Copy)]
pub(super) struct Storm {
    remaining: u8,
    ours: bool,
    theirs: bool,
}
impl Storm {
    pub(super) fn observe(&mut self, line: &str) {
        if line.contains(" WOULD LIKE TO BATTLE!")
            || line.contains("SANDSTORM SUBSIDED")
            || line.contains("HAIL STOPPED")
            || super::read_weather(line).is_some()
        {
            *self = Self::default();
        }
        if line.contains("SANDSTORM BREWED") || line.contains("STARTED TO HAIL") {
            self.remaining = 5;
        }
        if line.contains(" SENT OUT ") {
            self.theirs = false;
        }
        if line.contains("SANDSTORM RAGES") || line.contains("HAIL CONTINUES TO FALL") {
            self.remaining = self.remaining.saturating_sub(1);
            self.ours = false;
            self.theirs = false;
        }
        if line.contains(" IS BUFFETED BY THE SANDSTORM") || line.contains(" IS PELTED BY HAIL") {
            if line.starts_with("FOE ") {
                self.theirs = true;
            } else {
                self.ours = true;
            }
        }
    }
    pub(super) fn ticks(self) -> [u8; 2] {
        [
            if self.ours { self.remaining } else { 0 },
            if self.theirs { self.remaining } else { 0 },
        ]
    }
}
#[test]
fn only_count_seen_damage_during_a_known_storm() {
    let mut s = Storm::default();
    s.observe("FOE ELECTRODE USED SANDSTORM!");
    assert_eq!(s.ticks(), [0, 0]);
    s.observe("A SANDSTORM BREWED!");
    s.observe("THE SANDSTORM RAGES.");
    s.observe("PORYGON2 IS BUFFETED BY THE SANDSTORM!");
    s.observe("FOE ELECTRODE IS BUFFETED BY THE SANDSTORM!");
    assert_eq!(s.ticks(), [4, 4]);
    s.observe("TRAINER SENT OUT FLAREON!");
    assert_eq!(s.ticks(), [4, 0]);
    s.observe("THE SANDSTORM RAGES.");
    s.observe("FOE FLAREON IS BUFFETED BY THE SANDSTORM!");
    assert_eq!(s.ticks(), [0, 3]);
    s.observe("PORYGON2 IS BUFFETED BY THE SANDSTORM!");
    assert_eq!(s.ticks(), [3, 3]);
    for msg in [
        "THE SANDSTORM SUBSIDED.",
        "LEADER WOULD LIKE TO BATTLE!",
        "IT STARTED TO RAIN!",
    ] {
        let mut t = s;
        t.observe(msg);
        assert_eq!(t.ticks(), [0; 2]);
    }
    for _ in 0..4 {
        s.observe("THE SANDSTORM RAGES.");
        s.observe("PORYGON2 IS BUFFETED BY THE SANDSTORM!");
    }
    assert_eq!(s.ticks(), [0; 2]);
}
