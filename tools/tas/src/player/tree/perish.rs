//! Our visible Perish Song deadline. Activation text alone is not enough:
//! Soundproof can protect one side. An opposing replacement doesn't switch
//! the solo runner out. Live counts are never inferred by counting menus.
use super::Position;

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(crate) struct Countdown(Option<u8>);
impl Countdown {
    pub fn remaining(self) -> Option<u8> {
        self.0
    }
    pub fn tower_reserve(self, map: u32, celadon_wins: u8, sent: u8) -> bool {
        self.0.is_some() && map == 1089 && celadon_wins == 0 && (1..5).contains(&sent)
    }
    pub fn observe(&mut self, line: &str) {
        if line.ends_with(" WOULD LIKE TO BATTLE!")
            || line.starts_with("PLAYER DEFEATED ")
            || line.starts_with("GO! ")
        {
            *self = Self::default();
            return;
        }
        if line.starts_with("FOE ") || line.starts_with("WILD ") {
            return;
        }
        if let Some((who, count)) = line.split_once("'S PERISH COUNT FELL TO ")
            && !who.is_empty()
            && let [n @ b'0'..=b'3', b'!'] = count.as_bytes()
        {
            self.0 = Some(n - b'0');
        }
    }
    // Called exactly once per simulated turn, including a bag action,
    // recharge, paralysis or a miss. In FRLG the counter executes after
    // delayed hits; a battle-ending KO bypasses the turn-end sequence.
    // Use only the existing public route's known non-final KO cases.
    pub(super) fn end_turn(self, p: &mut Position, more: bool) {
        if self.0.is_some_and(|n| p.elapsed >= n) && (p.enemy != 0 || more) {
            p.hp = 0;
        }
    }
}

#[test]
fn only_the_runner_count_is_authoritative() {
    let mut c = Countdown::default();
    for line in [
        "FOE LUDICOLO USED PERISH SONG!",
        "ALL AFFECTED POKMON WILL FAINT IN THREE TURNS!",
        "FOE LUDICOLO'S PERISH COUNT FELL TO 3!",
        "WILD CROBAT'S PERISH COUNT FELL TO 1!",
        "CROBAT'S PERISH COUNT FELL TO 12!",
        "CROBAT'S PERISH COUNT FELL TO 4!",
    ] {
        c.observe(line);
        assert_eq!(c.remaining(), None);
    }
    c.observe("CROBAT'S PERISH COUNT FELL TO 3!");
    c.observe("WHAT WILL CROBAT DO");
    c.observe("FOE LUDICOLO'S PERISH COUNT FELL TO 2!");
    assert_eq!(c.remaining(), Some(3));
    c.observe("CROBAT'S PERISH COUNT FELL TO 2!");
    c.observe("FOE LUDICOLO FAINTED!");
    c.observe("RICH BOY AAAAAAA SENT OUT WIGGLYTUFF!");
    assert_eq!(c.remaining(), Some(2));
    c.observe("CROBAT'S PERISH COUNT FELL TO 1!");
    c.observe("WHAT WILL CROBAT DO");
    assert_eq!(c.remaining(), Some(1));
    assert!(c.tower_reserve(1089, 0, 4));
    assert!(!c.tower_reserve(1089, 0, 5));
    assert!(!c.tower_reserve(1089, 0, 0));
    assert!(!c.tower_reserve(1089, 8, 1));
    assert!(!c.tower_reserve(1090, 0, 4));
    c.observe("CROBAT'S PERISH COUNT FELL TO 0!");
    assert_eq!(c.remaining(), Some(0));
    c.observe("RICH BOY AAAAAAA WOULD LIKE TO BATTLE!");
    assert_eq!(c.remaining(), None);
}
#[test]
fn only_a_battle_ending_finish_can_beat_the_last_tick() {
    for (elapsed, enemy, more, hp) in [
        (1, 1, true, 125),
        (2, 1, false, 0),
        (2, 0, false, 125),
        (2, 0, true, 0),
    ] {
        let mut p = Position {
            elapsed,
            enemy,
            hp: 125,
            cured: true,
            ..Default::default()
        };
        Countdown(Some(2)).end_turn(&mut p, more);
        assert_eq!(p.hp, hp);
    }
}
#[test]
fn crobat_cannot_budget_multiple_turns_against_wigglytuff() {
    use super::{Actor, Context, Move, Notes, View, search};
    // Public matchup in #474812, not the randomized game. One Kinesis
    // accuracy drop, paralysis, and the newly arrived opponent's Drizzle.
    let v = View {
        mine: Actor {
            types: [3, 2],
            ability: 49,
            level: 46,
            stats: [133, 147, 148, 28, 28, 100],
        },
        hp: 125,
        moves: [
            (65, 2, 80, 100),
            (29, 0, 70, 100),
            (324, 6, 75, 100),
            (136, 1, 85, 90),
        ]
        .map(|(id, kind, power, accuracy)| Move {
            id,
            kind,
            power,
            accuracy,
            pp: 20,
            contact: id != 324,
            ..Default::default()
        }),
        pp: [16, 15, 12, 20],
        foe: crate::rom::Species {
            id: 40,
            base: [140, 70, 45, 45, 75, 50],
            types: [0, 0],
            ..Default::default()
        },
        level: 30,
        pixels: 48,
        lab: false,
        disabled: 0,
        last_forbidden: 0,
        long_window: true,
    };
    let mut chart = [[10; 18]; 18];
    chart[1][0] = 20;
    let plan = |n, more| {
        search(
            &v,
            &Notes::default(),
            &chart,
            Context {
                mask: 15,
                paralyzed: true,
                evasion: 1,
                weather: Some(2),
                perish: Countdown(n),
                post_ko_residual: more,
                ..Default::default()
            },
            12288,
        )
        .unwrap()
    };
    let old = plan(None, false);
    let new = plan(Some(1), false);
    let nonfinal = plan(Some(1), true);
    println!(
        "no clock slot={}: {}\nlast tick, final slot={}: {}\nlast tick, reserve: {}",
        old.first + 1,
        old.report,
        new.first + 1,
        new.report,
        nonfinal.report
    );
    assert!(old.transitions > 12288);
    assert_eq!(new.transitions, 12288);
    assert_eq!(nonfinal.transitions, 12288);
    assert_eq!(nonfinal.report.matches("clear=0,").count(), 4);
    assert_eq!(new.favored_move, Some(false));
    assert_eq!(old.favored_move, Some(true));
}
