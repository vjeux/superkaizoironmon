//! Optional outdoor training before the Vermilion gym. Ordinary play only:
//! no NPC identifiers, hidden defeat flags, motion predictions or retries.
use super::{DIR, HashSet, Play, Pt, Result};

// Dave walks down/right/left/up starting at (28,10). Yasu walks vertically.
// These patrol areas are disjoint from the stationary trainers' home tiles.
fn mobile(home: Pt, pos: Pt, objects: &HashSet<Pt>) -> Result<Option<Pt>> {
    let mut seen = objects.iter().copied().filter(|&(x, y)| {
        (x - pos.0).abs() <= 6
            && (y - pos.1).abs() <= 4
            && match home {
                (28, 10) => (28..=36).contains(&x) && (10..=14).contains(&y),
                (50, 14) => x == 50 && (10..=18).contains(&y),
                _ => false,
            }
    });
    let npc = seen.next();
    if seen.next().is_some() {
        return Err("ambiguous Route 11 patrol".into());
    }
    Ok(npc)
}
fn vantage(home: Pt) -> Pt {
    if home == (28, 10) { (32, 12) } else { (47, 14) }
}
#[test]
fn can_approach_a_patrol_that_starts_on_its_spawn() {
    for (home, from) in [((50, 14), (42, 9)), ((28, 10), (16, 17))] {
        let g = super::Grid {
            w: 72,
            h: 20,
            tiles: vec![(0, 3, 0); 72 * 20],
            objects: HashSet::from([home]),
            surf: false,
        };
        assert_eq!(mobile(home, from, &g.objects).unwrap(), None);
        assert!(g.path(from, home, 'g', &HashSet::new()).is_err());
        assert!(
            g.path(from, vantage(home), 'g', &HashSet::new())
                .unwrap()
                .is_some()
        );
        assert_eq!(mobile(home, vantage(home), &g.objects).unwrap(), Some(home));
    }
}
#[test]
fn only_follow_visible_patrol_tiles() {
    let d = (28, 10);
    let y = (50, 14);
    let objects = HashSet::from([(31, 8), (28, 13), (38, 15), (50, 4), (50, 18), (42, 12)]);
    assert_eq!(mobile(d, (0, 9), &objects).unwrap(), None);
    assert_eq!(mobile(d, (30, 8), &objects).unwrap(), None);
    assert_eq!(mobile(d, (30, 9), &objects).unwrap(), Some((28, 13)));
    assert_eq!(mobile(y, (50, 14), &objects).unwrap(), Some((50, 18)));
    assert_eq!(mobile(y, (50, 8), &objects).unwrap(), None);
    assert!(mobile(d, (30, 12), &HashSet::from([(30, 13), (31, 13)])).is_err());
}
impl Play {
    fn approach_patrol(&mut self, home: Pt) -> Result<()> {
        // Stand off the patrol itself. Yasu can be occupying (50,14) while
        // still out of view at (42,9); a path to the occupied tile fails
        // before the player can walk close enough to see the trainer.
        let middle = vantage(home);
        let mut banned = HashSet::new();
        let mut intercept = false;
        let initial = self.blind_mut().wins;
        let mut moves = 0;
        for _ in 0..140 {
            self.settle(false)?;
            if self.map() != 3029 {
                return Err("left Route 11 during patrol".into());
            }
            let pos = self.pos();
            let grid = self.grid(false)?;
            let goal = mobile(home, pos, &grid.objects)?;
            if home == (50, 14) {
                // Chasing a vertical walker from the parallel column can
                // oscillate indefinitely. Enter the lane at its midpoint,
                // then walk straight toward the trainer. Don't time a turn.
                intercept |= pos == middle;
                if !intercept {
                    let Some((_, dir)) = grid.path(pos, middle, 'g', &banned)? else {
                        return Err("missing Route 11 approach".into());
                    };
                    if !self.one_step(dir)? {
                        banned.insert((pos, dir));
                    }
                    continue;
                }
                if self.blind_mut().wins > initial {
                    return Ok(());
                }
                moves += 1;
                if moves > 16 {
                    crate::coach::event(
                        "Checkpoint: vertical patrol not reached in a single pass; preserve health and move on.",
                    );
                    return Ok(());
                }
                if pos.0 != 50 && goal != Some((pos.0 + 1, pos.1)) {
                    if !(47..50).contains(&pos.0) || pos.1 != 14 {
                        return Err("Route 11 lane changed".into());
                    }
                    self.one_step(128)?;
                    continue;
                }
                if pos.0 == 50
                    && let Some((_, y)) = goal
                    && y.abs_diff(pos.1) > 1
                {
                    self.one_step(if y < pos.1 { 16 } else { 32 })?;
                    continue;
                }
            }
            let Some((_, dir)) = grid.path(
                pos,
                goal.unwrap_or(middle),
                if goal.is_some() { 't' } else { 'g' },
                &banned,
            )?
            else {
                let Some(goal) = goal else {
                    // Optional fight only. Never invent a win or talk to
                    // something outside the observed patrol area.
                    crate::coach::event(
                        "Checkpoint: no Route 11 patrol in view; leave the optional fight unclaimed.",
                    );
                    return Ok(());
                };
                let (i, (_, _, button)) = DIR
                    .iter()
                    .enumerate()
                    .find(|(_, d)| (pos.0 + d.0, pos.1 + d.1) == goal)
                    .ok_or("patrol not adjacent")?;
                if self.r(0x2036e50, 1) & 15 != i as u32 + 1 {
                    self.frames(*button, 1);
                    self.frames(0, 10);
                }
                if self.locked()
                    || self.pos() != pos
                    || self.r(0x2036e50, 1) & 15 != i as u32 + 1
                    || !self.grid(false)?.objects.contains(&goal)
                {
                    continue;
                }
                self.tap(256);
                self.frames(0, 5);
                return self.settle(false);
            };
            if !self.one_step(dir)? {
                banned.insert((pos, dir));
            }
        }
        Err("Route 11 patrol step limit".into())
    }
    pub(crate) fn route11_train(&mut self) -> Result<()> {
        if !self.is_blind()
            || self.map() != 3005
            || self.pos() != (15, 7)
            || self.r(self.sb() + 0xfe4, 1) != 3
            || self.locked()
        {
            return Err("expected a free post-Anne Vermilion Center exit".into());
        }
        self.expect_party(2)?;
        let base = self.blind_mut().wins;
        self.fixed("e map:3.29 t13,3 done")?;
        let mut trips = 0;
        for home in [
            (19, 8),
            (16, 17),
            (28, 10),
            (31, 8),
            (32, 18),
            (38, 15),
            (42, 8),
            (50, 14),
            (50, 4),
            (57, 16),
        ] {
            if self.map() != 3029 {
                return Err("Route 11 approach map".into());
            }
            if self.blind_mut().wins == base + 10 {
                break;
            }
            if matches!(home, (28, 10) | (50, 14)) {
                self.approach_patrol(home)?;
            } else {
                self.fixed(&format!("t{},{} done", home.0, home.1))?;
            }
            self.expect_party(2)?;
            let n = self.blind_mut().wins - base;
            if n > 10 {
                return Err("more than ten Route 11 wins".into());
            }
            println!(
                "Route 11: after {home:?} wins={n} level={} hp={}/{}",
                self.r(0x20242d8, 1),
                self.r(0x20242da, 2),
                self.r(0x20242dc, 2)
            );
            if n < 10
                && home != (57, 16)
                && (self.r(0x20242da, 2) < self.r(0x20242dc, 2)
                    || self.r(0x20242d4, 4) != 0
                    || self.low())
            {
                self.fixed("w map:3.5 v15,6 heal e map:3.29")?;
                trips += 1;
            }
        }
        self.fixed("w map:3.5 v15,6 heal map:3.5")?;
        self.expect_party(2)?;
        let n = self.blind_mut().wins - base;
        if self.pos() != (15, 7)
            || self.r(0x20242da, 2) != self.r(0x20242dc, 2)
            || self.r(0x20242d4, 4) != 0
            || n > 10
        {
            return Err("unverified Route 11 return".into());
        }
        crate::coach::event(&format!(
            "Checkpoint: Route 11 outdoor training: {n}/10 trainer wins, {trips} intermediate Center trips, final Center before Surge."
        ));
        Ok(())
    }
}
