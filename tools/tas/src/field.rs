//! Deterministic field tasks. These routines advance one live game; every failed
//! capture consumes a real ball and every incorrect can is left in the tape.
use crate::{Result, play::Play};
// Check throughout resolution, not just when control comes back. The game
// heals a wiped party before handing control back at the Pokemon Center.
pub(crate) fn lost_capture(outcome: u32, hp: u32) -> bool {
    outcome == 2 || hp == 0
}
pub(crate) fn audit_capture(game: &str, route: &str, from: usize) -> Result<()> {
    let keys = crate::tape::expand(&std::fs::read_to_string(route)?)?;
    let (mut c, _) = crate::start("./core.so", game)?;
    c.forward_only();
    let mut active = false;
    let mut lost = None;
    for (i, k) in keys.into_iter().enumerate() {
        c.frame(k);
        if i + 1 < from {
            continue;
        }
        if !active {
            if c.read(0x30030f4, 4)? != 0x8011115
                || c.read(0x2022b4c, 4)? & 8 != 0
                || c.read(0x3004fe0, 4)? != 0x802e44d
            {
                return Err("not at a wild decision".into());
            }
            active = true;
        }
        let hp = c.read(0x20242da, 2)?;
        let outcome = c.read(0x2023e8a, 1)?;
        if lost.is_none() && lost_capture(outcome, hp) {
            lost = Some(i + 1);
            println!("loss latched at {} hp={hp} outcome={outcome}", i + 1);
        }
        if c.read(0x30030f4, 4)? == 0x80565c9 && lost.is_none() {
            return Err("encounter ended without observed loss".into());
        }
    }
    println!(
        "first loss={} end party HP={}",
        lost.ok_or("no loss on tape")?,
        c.read(0x20242da, 2)?
    );
    Ok(())
}
#[test]
fn capture_loss_signals() {
    assert!(lost_capture(2, 31));
    assert!(lost_capture(0, 0));
    assert!(!lost_capture(7, 8));
    assert!(!lost_capture(6, 8));
}
// The helper limit is a ledger of actual purchases and past throws, not
// a read of hidden quantities. Always recheck the pocket before each throw.
fn helper_detour(hp: u32, max: u32, status: u32, returns: u32) -> bool {
    returns < 3
        && hp > 0
        && (hp * 3 < max || (status & 0x98 != 0 && hp * 2 < max))
        && (status & 0x88 == 0 || hp > 24)
}
#[test]
fn avoid_repeated_residual_damage_before_a_throw() {
    assert!(helper_detour(70, 151, 0x10, 0));
    assert!(!helper_detour(70, 151, 0, 0));
    assert!(!helper_detour(20, 151, 8, 0));
    assert!(helper_detour(20, 151, 0, 1));
    assert!(!helper_detour(20, 151, 0, 3));
}
// The only ordinary early pivot in this route is in the Forest. No Mt
// Moon floor has a scripted catch. A successful rescue anywhere consumes
// the sole helper slot and blocks another catch, even on a different floor.
pub(crate) fn rescue_map(map: u32, forest_used: bool) -> bool {
    matches!(map, 3019 | 1001..=1003) || map == 1000 && !forest_used
}
#[test]
fn mt_moon_never_reopens_the_forest_or_other_maps() {
    for caught in [true, false] {
        for floor in 1001..=1003 {
            assert!(rescue_map(floor, caught));
        }
        assert_eq!(rescue_map(1000, caught), !caught);
        assert!(rescue_map(3019, caught));
        for other in [1004, 1081, 3024, 4003] {
            assert!(!rescue_map(other, caught));
        }
    }
}
fn helper_budget(bought: u32, earlier: u32) -> Result<u32> {
    if !matches!(bought, 0 | 6 | 12) {
        return Err("unknown ball purchase".into());
    }
    (5 + bought)
        .checked_sub(earlier)
        .ok_or_else(|| "more throws than balls".into())
}
#[test]
fn reserve_is_available_for_the_only_field_partner() {
    assert_eq!(helper_budget(0, 0).unwrap(), 5);
    assert_eq!(helper_budget(6, 0).unwrap() - 5, 6);
    assert_eq!(helper_budget(6, 4).unwrap(), 7);
    assert_eq!(helper_budget(6, 11).unwrap(), 0);
    assert!(helper_budget(6, 12).is_err());
    assert!(helper_budget(7, 0).is_err());
    assert_eq!(helper_budget(12, 2).unwrap() - 9, 6);
    assert!(helper_budget(18, 2).is_err());
}
impl Play {
    pub(crate) fn watch_capture(&mut self, text: &mut crate::dialogue::Dialogue) -> Result<()> {
        if lost_capture(self.r(0x2023e8a, 1), self.r(0x20242da, 2)) {
            return Err("lead fainted during capture".into());
        }
        if self.cb() == 0x8011115
            && let Some(line) = text.line(&self.c)?
            && (line.starts_with("WILD ")
                || line.contains("CAN'T ESCAPE NOW!")
                || line.contains("SUPER EFFECTIVE")
                || line.contains("CRITICAL HIT"))
        {
            if self.is_blind() && line.contains("CAN'T ESCAPE NOW!") && !line.starts_with("WILD ") {
                self.blind_mut().permanent_block = true;
            }
            if line.starts_with("WILD ") && line.contains(" USED ") {
                println!("wild-display\t{}\t{line}", self.inputs.len());
            }
            crate::coach::event(line);
        }
        Ok(())
    }
    // A denied RUN does not advance the turn while bound. A real ball
    // can advance it; any catch is the single pre-Safari HM friend. No
    // moves, ability, item, IVs, wild HP or party data of the friend read.
    pub(crate) fn trap_ball(&mut self) -> Result<()> {
        let total = 5 + self.blind_mut().bought_balls;
        if !rescue_map(self.map(), self.blind_mut().pivoted)
            || !self.blind_mut().route_balls
            || self.blind_mut().early_friend
            || self.blind_mut().must_pivot
            || self.r(0x2024029, 1) != 1
            || self.r(0x2022b4c, 4) & 8 != 0
            || self.control() != 0x802e44d
            || self.r(0x2023c66, 1) > self.r(0x20242d8, 1) + 4
            || self.blind_mut().rescue_throws >= total
        {
            return Err("wild bind: no safe emergency ball available".into());
        }
        let n = self.blind_mut().rescue_throws;
        let prompt = format!(
            "wild capture: {} throws in budget, HP {}/{}; RUN blocked, HM partner only, never attack.",
            total - n,
            self.r(0x2023c0c, 2),
            self.r(0x2023c10, 2)
        );
        if crate::coach::safari_choice(
            self,
            &prompt,
            &["ball".into()],
            "ball",
            "Run was blocked while bound. Use a ball to escape; any catch becomes the sole field partner.",
        )? != "ball"
        {
            return Err("invalid bind action".into());
        }
        self.blind_mut().rescue_throws += 1;
        self.throw_only()?;
        let mut text = crate::dialogue::Dialogue::default();
        for _ in 0..1800 {
            self.watch_capture(&mut text)?;
            if self.control() == 0x802e44d {
                return Ok(());
            }
            if self.cb() == 0x80565c9 {
                if self.r(0x2024029, 1) == 2 && self.r(0x2023e8a, 1) == 7 {
                    self.blind_mut().early_friend = true;
                    crate::coach::event(
                        "Checkpoint: emergency escape catch is the sole HM friend. No inspection or second catch.",
                    );
                } else if self.r(0x2024029, 1) != 1 {
                    return Err("escape catch party mismatch".into());
                }
                self.mash(1, 100);
                return Ok(());
            }
            self.mash(1, 2);
        }
        Err("escape ball did not settle".into())
    }
    pub(crate) fn throw_only(&mut self) -> Result<()> {
        self.cursor(0x2023ff8, 1)?;
        self.tap(256);
        self.frames(0, 96);
        for _ in 0..2 {
            if self.r(0x203ad02, 2) == 2 {
                break;
            }
            self.tap(128);
            self.frames(0, 38);
        }
        if self.cb() != 0x8107f59 || self.r(0x203ad02, 2) != 2 {
            return Err("balls pocket unavailable".into());
        }
        self.tap(256);
        self.frames(0, 31);
        self.tap(256);
        self.frames(0, 24);
        Ok(())
    }
    pub(crate) fn helper(&mut self) -> Result<()> {
        if crate::coach::active()
            && self.blind_mut().rescue_throws >= 5 + self.blind_mut().bought_balls
            && !self.blind_mut().early_friend
        {
            return Err("replenish balls before catching a field partner".into());
        }
        if crate::coach::active() && self.blind_mut().early_friend {
            return self.expect_party(2);
        }
        if self.map() != 3024 || self.r(0x2024029, 1) != 1 || self.pos() != (14, 29) {
            return Err("expect solo lead at Route 6 grass".into());
        }
        self.helper_remaining(0)
    }
    pub(crate) fn helper_remaining(&mut self, spent: u32) -> Result<()> {
        let budget = if crate::coach::active() {
            let state = self.blind_mut();
            helper_budget(state.bought_balls, state.rescue_throws)?
        } else {
            5
        };
        if self.map() != 3024 || self.r(0x2024029, 1) != 1 || spent >= budget {
            return Err("bad Route 6 party or ball budget".into());
        }
        let mut i = spent;
        let mut returns = 0;
        while i < budget {
            // A fleeing wild Pokemon isn't a catch. Resume the same walk,
            // without refunding any balls or checking another route.
            for _ in 0..1600 {
                if self.control() == 0x802e44d {
                    break;
                }
                if self.r(0x20242da, 2) == 0 {
                    return Err("lead fainted in capture".into());
                }
                let (_, y) = self.pos();
                if self.cb() == 0x80565c9 && self.r(0x3000f9c, 1) == 0 {
                    let up = y >= 33 || y > 29 && self.r(0x2036e50, 1) & 15 == 2;
                    self.frames(if up { 16 } else { 32 }, 1);
                } else {
                    self.mash(1, 2)
                }
            }
            if self.control() != 0x802e44d
                || self.r(0x2022b4c, 4) & 8 != 0
                || self.r(0x2023c66, 1) > self.r(0x20242d8, 1) + 4
            {
                return Err("not an eligible wild encounter".into());
            }
            if crate::coach::active() && self.ball_types().is_empty() {
                return Err("out of balls for field partner".into());
            }
            if crate::coach::active() {
                let hp = self.r(0x2023c0c, 2);
                let max = self.r(0x2023c10, 2);
                let status = self.r(0x2023c30, 4) & 0xf8;
                let prompt = format!(
                    "wild capture: {} throws in budget, HP {hp}/{max}; Route 6 HM partner only. Burn or poison: {}. Never attack; a catch ends the search.",
                    budget - i,
                    status & 0x98 != 0
                );
                let danger = helper_detour(hp, max, status, returns);
                let choice = crate::coach::safari_choice(
                    self,
                    &prompt,
                    &["ball".into(), "flee".into()],
                    if danger { "flee" } else { "ball" },
                    if danger {
                        "Low health or residual damage: return to Vermilion before risking another failed throw."
                    } else {
                        "Spend a remaining ball on the only field partner. No attacks or inspection."
                    },
                )?;
                if choice == "flee" {
                    returns += 1;
                    self.settle(false)?;
                    self.fixed("s map:3.5 v15,6 heal n g14,29 map:3.24")?;
                    // No throw occurred. Resume only after the whole paid walk;
                    // do not refund or multiply already spent balls.
                    continue;
                }
            }
            println!("helper\t{}\tball {}", self.inputs.len(), i + 1);
            self.cursor(0x2023ff8, 1)?;
            self.tap(256);
            self.frames(0, 89);
            if self.is_blind() {
                for _ in 0..2 {
                    if self.cb() != 0x8107f59 {
                        return Err("expected battle bag for capture".into());
                    }
                    if self.r(0x203ad02, 2) == 2 {
                        break;
                    }
                    self.tap(128);
                    self.frames(0, 35);
                }
                if self.r(0x203ad02, 2) != 2 {
                    return Err("capture pocket not open".into());
                }
            } else if i == 0 {
                self.tap(128);
                self.frames(0, 35);
                self.tap(128);
                self.frames(0, 35)
            }
            self.tap(256);
            self.frames(0, 29);
            self.tap(256);
            let mut text = crate::dialogue::Dialogue::default();
            for _ in 0..1800 {
                self.watch_capture(&mut text)?;
                if self.control() == 0x802e44d {
                    break;
                }
                if self.cb() == 0x80565c9 && self.r(0x2024029, 1) == 2 && self.r(0x2023e8a, 1) == 7
                {
                    self.mash(1, 100);
                    return self.settle(false);
                }
                self.mash(1, 2);
            }
            if self.r(0x20242da, 2) == 0 {
                return Err("lead fainted in capture".into());
            }
            i += 1;
        }
        if crate::coach::active() && self.blind_mut().bought_balls == 6 {
            // Return on foot once. The ledger now permits six more throws,
            // not six plus the ones already spent. A second stop is a hold.
            self.restock_helper(i)?;
            return self.helper_remaining(i);
        }
        Err("field partner ball budget spent".into())
    }
    pub(crate) fn teach_cut(&mut self) -> Result<()> {
        // The key-item order depends on what was picked up. Never blindly
        // confirm an item, and never send the runner to the forget screen.
        if !self.is_blind() || self.map() != 3005 || self.r(0x2024029, 1) != 2 || self.locked() {
            return Err("Cut requires partner in Vermilion".into());
        }
        self.teach_partner(1)
    }
    pub(crate) fn teach_partner(&mut self, hm: u32) -> Result<()> {
        if !self.is_blind() || !(1..=4).contains(&hm) || self.r(0x2024029, 1) != 2 || self.locked()
        {
            return Err("expected a free field and exactly one helper".into());
        }
        self.fixed("Start -:55")?;
        for _ in 0..7 {
            let row = self.r(0x20370f4, 1);
            if row == 2 {
                break;
            }
            self.fixed(if row < 2 { "Down -:6" } else { "Up -:6" })?;
        }
        if self.r(0x20370f4, 1) != 2 {
            return Err("bag cursor".into());
        }
        self.fixed("A -:120")?;
        if self.cb() != 0x8107f59 {
            return Err("bag did not open".into());
        }
        match self.r(0x203ad02, 2) {
            2 => self.fixed("Left -:38")?,
            0 => self.fixed("Right -:38")?,
            1 => (),
            _ => return Err("unexpected bag pocket".into()),
        }
        if self.r(0x203ad02, 2) != 1 {
            return Err("key items not open".into());
        }
        let index = (0..30)
            .find(|&i| self.r(self.sb() + 0x3b8 + i * 4, 2) == 364)
            .ok_or("missing TM case")?;
        for _ in 0..30 {
            let current = self.r(0x203ad06, 2) + self.r(0x203ad0c, 2);
            if current == index {
                break;
            }
            self.fixed(if current < index {
                "Down -:6"
            } else {
                "Up -:6"
            })?;
        }
        if self.r(0x203ad06, 2) + self.r(0x203ad0c, 2) != index {
            return Err("TM case cursor".into());
        }
        self.fixed("A -:30")?;
        if self.r(0x203ad30, 2) != 364 {
            return Err("wrong key item selected".into());
        }
        self.fixed("A -:125")?;
        if self.cb() != 0x81318dd {
            return Err("TM case not active".into());
        }
        for _ in 0..59 {
            let cursor = self.r(0x203b114, 2) + self.r(0x203b116, 2);
            if cursor == hm - 1 {
                break;
            }
            self.fixed(if cursor < hm - 1 {
                "Down -:8"
            } else {
                "Up -:8"
            })?;
        }
        if self.r(0x203b114, 2) + self.r(0x203b116, 2) != hm - 1 {
            return Err("HM cursor".into());
        }
        self.fixed("A -:38")?;
        if self.r(0x203ad30, 2) != 338 + hm {
            return Err("wrong HM selected".into());
        }
        self.fixed("A -:155")?;
        if self.cb() != 0x811ec19 {
            return Err("no HM party selection".into());
        }
        if self.r(0x203b0a9, 1) == 0 {
            self.fixed("Right -:15")?;
        }
        if self.r(0x203b0a9, 1) != 1 {
            return Err("field partner not selected".into());
        }
        println!("field\t{}\tHM{hm:02} to field partner", self.inputs.len());
        if hm == 1 {
            self.fixed("A -:35 *A:390 *B:310")?;
        } else {
            self.fixed("A -:35 *A:102 -:120")?;
            for _ in 1..hm {
                self.fixed("Down -:12")?;
            }
            self.fixed("*A:370 *B:350")?;
        }
        if self.cb() != 0x80565c9 {
            return Err("did not return from teaching partner".into());
        }
        Ok(())
    }
    pub(crate) fn switches(&mut self) -> Result<()> {
        if self.map() != 9006 {
            return Err("not Vermilion gym".into());
        }
        // Look only at the lock flags. Sweep in a fixed order; try an orthogonal
        // neighbor on each first-lock success. No reading the hidden can IDs.
        let flag = |p: &Self, n: u32| p.r(p.sb() + 0xee0 + n / 8, 1) >> (n % 8) & 1 != 0;
        let order = [
            (5, 14),
            (3, 14),
            (1, 14),
            (1, 12),
            (3, 12),
            (5, 12),
            (7, 12),
            (9, 12),
            (9, 14),
            (7, 14),
            (9, 10),
            (7, 10),
            (5, 10),
            (3, 10),
            (1, 10),
        ];
        for i in 0..450 {
            if flag(self, 0x264) {
                return Ok(());
            }
            let (x, y) = order[i % order.len()];
            self.walk(&format!("t{x},{y}"))?;
            self.settle(false)?;
            if !flag(self, 1) {
                continue;
            }
            let n: Vec<_> = [(x - 2, y), (x + 2, y), (x, y - 2), (x, y + 2)]
                .into_iter()
                .filter(|&(a, b)| (1..=9).contains(&a) && (10..=14).contains(&b))
                .collect();
            let (nx, ny) = n[i / order.len() % n.len()];
            self.walk(&format!("t{nx},{ny}"))?;
            self.settle(false)?;
        }
        Err("switch sweep limit".into())
    }
}
