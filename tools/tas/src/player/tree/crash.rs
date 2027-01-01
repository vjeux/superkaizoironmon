//! FireRed's Jump Kick miss is not ordinary recoil. The missed move's
//! hypothetical damage is halved and capped at half the *target's max* HP.
//! See pret/pokefirered BattleScript_MoveMissedDoDamage and DMG_RECOIL_FROM_MISS.
use super::{Position, Tree, World, stage};

fn loss(damage: u32, max_hp: u32) -> u32 {
    if damage == 0 {
        return 0;
    }
    (damage / 2).max(1).min(max_hp / 2)
}
impl Tree<'_> {
    pub(super) fn kick_miss(
        &self,
        p: &mut Position,
        w: World,
        slot: usize,
        roll: u32,
        turn: usize,
    ) {
        let m = &self.v.moves[slot];
        if !matches!(m.id, 26 | 136) {
            return;
        }
        #[cfg(test)]
        if self.ctx.omit_crash {
            return;
        }
        let mut me = self.v.mine;
        let mut target = w.foe;
        if self.ctx.burn && p.cured && me.ability != 62 {
            me.stats[1] *= 2;
        }
        me.stats[1] = stage(p.stages.scale(self.ctx.stages, 0, me.stats[1]), p.drop[0]);
        target.stats[2] = stage(target.stats[2], p.def_drop[0]);
        let raw = me.full_hit(m, &target, self.chart);
        if raw == 0 {
            return;
        }
        // A previous clean kick constrains damage on a matching defense.
        // It is not the target's current HP. Retain the sampled max HP.
        let estimate = if self.notes.damage[slot] > 0
            && !self.ctx.reflect
            && !self.ctx.roots
            && self.ctx.stages.0[0] == p.stages.0[0]
            && p.drop[0] == 0
            && p.def_drop[0] == 0
        {
            (u32::from(self.notes.damage[slot]) * target.stats[0] * 100 / (48 * 92)).max(1)
        } else {
            raw
        };
        let estimated = if self.ctx.reflect && turn < 3 {
            estimate.div_ceil(2)
        } else {
            estimate
        };
        let applied = (estimated * (85 + roll % 16) / 100).max(1);
        p.hp = p.hp.saturating_sub(loss(applied, target.stats[0]));
    }
}
#[test]
fn floor_and_cap_are_not_based_on_the_runner() {
    assert_eq!(loss(0, 100), 0);
    assert_eq!(loss(1, 100), 1);
    assert_eq!(loss(13, 100), 6);
    assert_eq!(loss(180, 101), 50);
    assert_eq!(loss(80, 1), 0);
}
#[test]
fn rock_head_does_not_save_a_missed_kick() {
    use super::{Actor, Context, Move, Notes, View, search};
    let v = View {
        mine: Actor {
            types: [7, 3],
            ability: 69,
            level: 43,
            stats: [105, 157, 68, 143, 49, 69],
        },
        hp: 30,
        moves: [
            (263, 0, 70, 100),
            (136, 1, 85, 90),
            (314, 2, 55, 95),
            (188, 3, 90, 100),
        ]
        .map(|(id, kind, power, accuracy)| Move {
            id,
            kind,
            power,
            accuracy,
            pp: 20,
            ..Default::default()
        }),
        pp: [20, 16, 25, 9],
        foe: crate::rom::Species {
            id: 403,
            base: [80, 75, 150, 50, 75, 150],
            types: [8, 8],
            ..Default::default()
        },
        level: 35,
        pixels: 10,
        lab: false,
        disabled: 0,
        last_forbidden: 0,
        long_window: true,
    };
    let notes = Notes {
        incoming: 8,
        damage: [0, 38, 0, 0],
        ..Default::default()
    };
    let mut chart = [[10; 18]; 18];
    chart[0][8] = 5;
    chart[1][8] = 20;
    chart[2][8] = 5;
    chart[3][8] = 0;
    let plan = |omit_crash| {
        search(
            &v,
            &notes,
            &chart,
            Context {
                omit_crash,
                mask: 15,
                share_hits: true,
                seen_faster: Some(true),
                last_physical: Some(true),
                repeat_id: Some(232),
                repeat_accuracy: Some(95),
                ..Default::default()
            },
            12288,
        )
        .unwrap()
    };
    let old = plan(true);
    let new = plan(false);
    println!(
        "no crash slot={}: {}\nwith crash slot={}: {}",
        old.first + 1,
        old.report,
        new.first + 1,
        new.report
    );
    assert_eq!(old.first, 1);
    assert_ne!(new.first, 1);
}
