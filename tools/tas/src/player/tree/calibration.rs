//! Share an observed bar change across attacks that hit the same defense.
//! This changes only hypothetical spreads. The actual opponent's stats do
//! not enter the estimator, and neither do future damage rolls.
use super::{Actor, Chart, Context, Draw, Move, Notes, View, field_damage, strikes};

fn stable(m: &Move) -> bool {
    // No secondary prerequisites, delayed damage, off-stat fixed damage,
    // HP-/status-/speed-dependent power, multi-hits or self-stat changes.
    m.power >= 35
        && strikes(m.id, 0) == 1
        && !matches!(
            m.id,
            12 | 32
                | 68
                | 76
                | 90
                | 99
                | 117
                | 120
                | 138
                | 153
                | 165
                | 172
                | 173
                | 175
                | 179
                | 205
                | 210
                | 216
                | 217
                | 218
                | 222
                | 228
                | 237
                | 243
                | 248
                | 251
                | 255
                | 263
                | 264
                | 265
                | 276
                | 279
                | 280
                | 283
                | 284
                | 290
                | 291
                | 301
                | 311
                | 315
                | 323
                | 329
                | 353
                | 354
        )
        && !matches!(m.kind, 9..=11 | 15)
}

// Filtered Notes::damage already ignores misses, berries and residual changes.
// Use the largest reliable observation per side. A repeat of the same move
// still uses the old estimator. No need to fit if there is no other option.
pub(super) fn evidence(v: &View, notes: &Notes, ctx: Context) -> [Option<usize>; 2] {
    if !ctx.share_hits || ctx.roots || ctx.burn || v.pixels <= 1 || notes.damage == [0; 4] {
        return [None; 2];
    }
    std::array::from_fn(|side| {
        if (side == 0 && ctx.reflect) || notes.enemy_def[side] != 0 {
            return None;
        }
        let same = |i: usize| usize::from(v.moves[i].kind > 8) == side;
        let pick = (0..4)
            .filter(|&i| same(i) && stable(&v.moves[i]) && notes.damage[i] >= 6)
            .max_by_key(|&i| notes.damage[i])?;
        (0..4)
            .any(|j| {
                j != pick
                    && same(j)
                    && ctx.mask & (1 << j) != 0
                    && stable(&v.moves[j])
                    && notes.damage[j] == 0
            })
            .then_some(pick)
    })
}

pub(super) fn adjust(
    foe: &mut Actor,
    v: &View,
    notes: &Notes,
    chart: &Chart,
    anchors: [Option<usize>; 2],
    r: Draw,
) {
    for (side, slot) in anchors.into_iter().enumerate() {
        let Some(i) = slot else { continue };
        // Retain 1/8 of the unconditioned prior for model error. In the
        // remaining worlds allow a column of HUD quantization and simulate
        // the unknown roll of the previous attack independently of this one.
        if r.at(0, 72 + side as u64).is_multiple_of(8) {
            continue;
        }
        let bar = u32::from(notes.damage[i]) + r.at(0, 74 + side as u64) % 3 - 1;
        let target = (bar * foe.stats[0] + 24) / 48;
        if target < 3 {
            continue;
        }
        let roll = 85 + r.at(0, 76 + side as u64) % 16;
        let stat = [2, 5][side];
        let m = &v.moves[i];
        let hit =
            |other: Actor| (field_damage(m, m.power, v.mine, other, chart, None) * roll + 42) / 85;
        if hit(*foe) == 0 {
            continue;
        }
        // Invert the *public damage calculator on the synthetic actor*.
        // Keep HP, typing and the opposite defense unchanged. Bound the
        // adjustment to avoid extreme extrapolations from a small hit.
        let start = foe.stats[stat];
        let mut lo = (start / 4).max(1);
        let mut hi = start * 4;
        while lo < hi {
            let mut probe = *foe;
            let mid = (lo + hi) / 2;
            probe.stats[stat] = mid;
            if hit(probe) > target {
                lo = mid + 1;
            } else {
                hi = mid;
            }
        }
        foe.stats[stat] = lo;
    }
}

#[test]
fn physical_hit_never_modifies_special_defense_or_hp() {
    let mv = |id, kind, power| Move {
        id,
        kind,
        power,
        pp: 10,
        accuracy: 100,
        ..Default::default()
    };
    let me = Actor {
        level: 39,
        types: [11, 11],
        ability: 73,
        stats: [155, 148, 20, 99, 56, 70],
    };
    let mut v = View {
        mine: me,
        hp: 1,
        moves: [
            mv(136, 1, 85),
            mv(177, 2, 100),
            mv(246, 5, 60),
            mv(352, 11, 60),
        ],
        pp: [15, 5, 4, 19],
        foe: Default::default(),
        level: 35,
        pixels: 27,
        lab: false,
        disabled: 0,
        last_forbidden: 0,
        long_window: true,
    };
    let ctx = Context {
        mask: 15,
        share_hits: true,
        ..Default::default()
    };
    let notes = Notes {
        damage: [21, 0, 0, 0],
        ..Default::default()
    };
    let anchors = evidence(&v, &notes, ctx);
    assert_eq!(anchors, [Some(0), None]);
    let mut changed = 0;
    for k in 0..48 {
        let mut foe = Actor {
            stats: [110, 71, 45, 81, 79, 55],
            level: 35,
            types: [13, 13],
            ability: 0,
        };
        adjust(
            &mut foe,
            &v,
            &notes,
            &[[10; 18]; 18],
            anchors,
            Draw(k + 100000),
        );
        assert_eq!([foe.stats[0], foe.stats[5]], [110, 55]);
        if foe.stats[2] != 45 {
            changed += 1;
            assert!(foe.stats[2] > 65);
        }
    }
    assert!((35..48).contains(&changed));
    assert_eq!(
        evidence(
            &v,
            &notes,
            Context {
                reflect: true,
                ..ctx
            }
        ),
        [None; 2]
    );
    assert_eq!(
        evidence(
            &v,
            &notes,
            Context {
                share_hits: false,
                ..ctx
            }
        ),
        [None; 2]
    );
    v.moves[0] = mv(3, 0, 15);
    assert_eq!(evidence(&v, &notes, ctx), [None; 2]);
    v.moves[0] = mv(82, 16, 1);
    assert_eq!(evidence(&v, &notes, ctx), [None; 2]);
}
