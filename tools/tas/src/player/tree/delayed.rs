//! An attack announced earlier can still hit after its user faints. No
//! engine timer or stored damage: keep the previous public matchup, date a
//! successful cast from text, and sample a fresh hypothetical attacker.
use super::{Draw, Name, Position, View};

#[derive(Clone, Copy)]
struct Source {
    name: Name,
    level: u32,
    bst: u32,
    defense: [u32; 2],
}
#[derive(Clone, Copy, Debug)]
pub(crate) struct Delayed {
    pub turns: u8,
    pub id: usize,
    level: u32,
    bst: u32,
    defense: u32,
}
#[derive(Default)]
pub(crate) struct Clock {
    prior: Option<Source>,
    pub pending: Option<Delayed>,
}
impl Clock {
    pub fn advance(&mut self, lines: &str, v: &View) {
        // Do not age the forecast on a menu retry, move rejection or
        // duplicate command prompt. The on-screen landing clears it even
        // when several forced turns passed without a new decision.
        let mut elapsed = false;
        for line in lines.lines() {
            if line.contains(" WOULD LIKE TO BATTLE!") {
                *self = Self::default();
            }
            if (line.contains(" USED ") && !crate::player::berry_hustle(line))
                || line.contains("CAN'T MOVE!")
                || line.contains("FLINCHED!")
                || line.contains("HURT ITSELF")
                || line.contains("IS FAST ASLEEP")
                || line.contains("MUST RECHARGE")
            {
                elapsed = true;
            }
            if !line.starts_with("FOE ")
                && (line.contains(" TOOK THE DOOM DESIRE ATTACK!")
                    || line.contains(" TOOK THE FUTURE SIGHT ATTACK!"))
            {
                self.pending = None;
            }
            let Some(foe) = line.strip_prefix("FOE ") else {
                continue;
            };
            let (who, id, slot) =
                if let Some(who) = foe.strip_suffix(" CHOSE DOOM DESIRE AS ITS DESTINY!") {
                    (who, 353, 0)
                } else if let Some(who) = foe.strip_suffix(" FORESAW AN ATTACK!") {
                    (who, 248, 1)
                } else {
                    continue;
                };
            if let Some(caster) = self.prior
                && Name::from_display(who) == Some(caster.name)
            {
                self.pending = Some(Delayed {
                    turns: 2,
                    id,
                    level: caster.level,
                    bst: caster.bst,
                    defense: caster.defense[slot].max(1),
                });
                elapsed = false;
                // A forced sequence may even reveal the landing before
                // the next menu. Discard it instead of charging it twice.
                if lines.lines().any(|s| {
                    !s.starts_with("FOE ")
                        && (s.contains(" TOOK THE DOOM DESIRE ATTACK!")
                            || s.contains(" TOOK THE FUTURE SIGHT ATTACK!"))
                }) {
                    self.pending = None;
                }
                break;
            }
        }
        if elapsed && let Some(p) = &mut self.pending {
            p.turns = p.turns.saturating_sub(1);
            if p.turns == 0 {
                self.pending = None;
            }
        }
        self.prior = Name::from_display(&v.foe.name).map(|name| Source {
            name,
            level: v.level,
            bst: v.foe.base.iter().map(|&x| u32::from(x)).sum(),
            defense: [v.mine.stats[2], v.mine.stats[5]],
        });
    }
}
impl Delayed {
    pub(super) fn apply(self, p: &mut Position, more: bool, r: Draw, t: usize) {
        if p.hp == 0 || (p.enemy == 0 && !more) || p.elapsed != self.turns {
            return;
        }
        let (power, acc) = if self.id == 353 { (120, 85) } else { (80, 90) };
        if r.at(t, 101) % 100 >= acc {
            return;
        }
        // Same normalized six-weight prior as an ordinary pressure draw.
        // No STAB or chart multiplier on either Gen III delayed attack.
        // Use the original user's public BST, not its replacement's.
        let w: [u32; 6] = std::array::from_fn(|i| 1 + r.at(t, 102 + i as u64) % 65536);
        let base = 10
            + self.bst.saturating_sub(70) * w[if self.id == 353 { 1 } else { 4 }]
                / w.iter().sum::<u32>();
        let attack = (2 * base + 12) * self.level / 100 + 5;
        let hit = (2 * self.level / 5 + 2) * power * attack / self.defense / 50 + 2;
        p.hp =
            p.hp.saturating_sub((hit * (85 + r.at(t, 108) % 16) / 100).max(1));
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        rom::{Move, Species},
        scout::Actor,
    };
    fn view(name: &str) -> View {
        View {
            mine: Actor {
                level: 48,
                stats: [180, 179, 58, 44, 18, 93],
                types: [11, 2],
                ability: 64,
            },
            hp: 41,
            foe: Species {
                name: name.into(),
                base: [75, 105, 75, 45, 105, 75],
                ..Default::default()
            },
            level: 33,
            pixels: 48,
            moves: std::array::from_fn(|_| Move::default()),
            pp: [0; 4],
            lab: false,
            disabled: 0,
            last_forbidden: 0,
            long_window: true,
        }
    }
    #[test]
    fn delayed_attack_outlives_its_user_but_not_the_battle() {
        let mut c = Clock::default();
        let old = view("OCTILLERY");
        c.advance("SERVANT WOULD LIKE TO BATTLE!", &old);
        c.advance("FOE OCTILLERY USED DOOM DESIRE!\nBUT IT FAILED!", &old);
        assert!(c.pending.is_none());
        let mut next = view("TORKOAL");
        next.foe.base = [18; 6];
        c.advance("FOE OCTILLERY USED DOOM DESIRE!\nFOE OCTILLERY CHOSE DOOM DESIRE AS ITS DESTINY!\nGYARADOS USED MEGA KICK!\nFOE OCTILLERY FAINTED!\nSERVANT SENT OUT TORKOAL!", &next);
        let d = c.pending.unwrap();
        assert_eq!((d.turns, d.id, d.bst, d.defense), (2, 353, 480, 58));
        c.advance("WHAT WILL GYARADOS DO", &next);
        assert_eq!(c.pending.unwrap().turns, 2);
        c.advance("FOE TORKOAL USED BITE!\nGYARADOS FLINCHED!", &next);
        let due = c.pending.unwrap();
        assert_eq!(due.turns, 1);
        let mut hits = 0;
        for i in 0..4096 {
            let mut live = Position {
                hp: 1,
                enemy: 10,
                elapsed: 1,
                ..Default::default()
            };
            d.apply(&mut live, false, Draw(i), 0);
            assert_eq!(live.hp, 1);
            let mut clear = Position { enemy: 0, ..live };
            due.apply(&mut clear, false, Draw(i), 0);
            assert_eq!(clear.hp, 1);
            due.apply(&mut live, false, Draw(i), 0);
            due.apply(&mut clear, true, Draw(i), 0);
            assert_eq!(live.hp, clear.hp);
            hits += usize::from(live.hp == 0);
        }
        assert!((3200..3700).contains(&hits));
        c.advance("GYARADOS TOOK THE DOOM DESIRE ATTACK!", &next);
        assert!(c.pending.is_none());
        c.advance("FOE TORKOAL FORESAW AN ATTACK!", &next);
        assert_eq!(c.pending.unwrap().defense, 93);
        c.advance("NEW TRAINER WOULD LIKE TO BATTLE!", &old);
        assert!(c.pending.is_none());
    }
}
