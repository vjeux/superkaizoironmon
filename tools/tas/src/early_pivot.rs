//! Optional early pivot. Only tackle this on runs that won the lab but do
//! not have a viable runner. Do not check any wild stats, moves, items or
//! abilities before committing. 1 catch in the Forest, then box the starter.
use crate::{
    Result,
    play::Play,
    rom::{Rom, Species},
};
pub(crate) fn choices(required: bool, wild: bool) -> &'static [&'static str] {
    match (required, wild) {
        (true, false) => &["scout"],
        (false, false) => &["keep", "scout"],
        (true, true) => &["catch", "pass"],
        (false, true) => &["catch", "pass", "keep"],
    }
}
#[test]
fn banned_starter_cannot_continue() {
    for wild in [false, true] {
        assert!(!choices(true, wild).contains(&"keep"));
        assert!(choices(false, wild).contains(&"keep"));
    }
}
fn target(s: &Species, l: u32, lead: u32) -> bool {
    let total = s.base.iter().map(|&x| u32::from(x)).sum::<u32>();
    s.eligible() && l <= lead + 4 && ((l >= 8 && total >= 470) || (l >= 6 && total >= 515))
}
impl Play {
    pub(crate) fn early_pivot(&mut self) -> Result<()> {
        if self.map() != 1000 || self.r(0x2024029, 1) != 1 {
            return Err("early pivot expects solo starter in Viridian Forest".into());
        }
        let lead = self.r(0x20242d8, 1);
        let required = crate::coach::active() && self.blind_mut().must_pivot;
        let mut spent = self.blind_mut().rescue_throws as usize;
        if spent >= 4 && !required {
            return Ok(());
        }
        let mut trips = 0;
        self.walk("g43,61")?;
        let mut right = true;
        let mut recovery_offered = false;
        'walk: for _ in 0..160 {
            if required && !recovery_offered && self.r(0x20242da, 2) * 2 < self.r(0x20242dc, 2) {
                recovery_offered = true;
                if trips >= 3 {
                    return Err("Forest recovery budget reached; replacement still required".into());
                }
                if self.field_choice("Replacement still needed. Low health before the next catch; consider returning to the Center.",&["center","scout"])?=="center"{
                    trips+=1;
                    self.fixed("v29,62 v7,10 s v26,26 heal n v5,51 v7,1 g43,61")?;
                    right=true;
                }
            }
            let (x, y) = self.pos();
            if y != 61 || self.map() != 1000 {
                return Err("off scouting row".into());
            }
            if x >= 50 {
                right = false
            } else if x <= 44 {
                right = true
            }
            for _ in 0..32 {
                self.frames(if right { 128 } else { 64 }, 1);
                if self.pos() != (x, y) || self.locked() {
                    break;
                }
            }
            self.frames(0, 3);
            for _ in 0..1500 {
                if self.control() == 0x802e44d {
                    break;
                }
                if !self.locked()
                    && self.r(0x203707b, 1) == 0
                    && !self.active_task(0x807f635)
                    && !self.active_task(0x80d098d)
                {
                    break;
                }
                self.mash(1, 2);
            }
            if self.control() != 0x802e44d {
                continue;
            }
            if self.r(0x2022b4c, 4) & 8 != 0 {
                return Err("unexpected trainer in grass".into());
            }
            recovery_offered = false;
            let visible = Rom::open(&self.cart)?.species(self.r(0x2023c3c, 2) as usize)?;
            let level = self.r(0x2023c66, 1);
            let consider = !target(&visible, level, lead);
            let pass = if crate::coach::active() && visible.eligible() && level <= lead + 4 {
                let action = self.field_choice(
                    &format!(
                        "Forest: {} L{}; commit on capture, without checking its stats",
                        visible.name, level
                    ),
                    choices(required, true),
                )?;
                if action == "keep" {
                    self.settle(false)?;
                    return Ok(());
                }
                action == "pass"
            } else {
                consider
            };
            if pass {
                self.settle(false)?;
                if !required && self.r(0x20242da, 2) * 2 < self.r(0x20242dc, 2) {
                    if crate::coach::active() {
                        return Ok(());
                    }
                    return Err("retire: unsafe to keep looking".into());
                }
                continue;
            }
            println!(
                "commit\t{}\t{} L{level} from Forest, before any stats",
                self.inputs.len(),
                visible.name
            );
            self.blind_mut().permanent_block = false;
            let mut caught = false;
            let mut text = crate::dialogue::Dialogue::default();
            let mut before = self.r(0x2023c0c, 2);
            let mut hit = 0;
            while spent < 4 {
                self.watch_capture(&mut text)?;
                if self.control() != 0x802e44d {
                    if crate::coach::active() && self.cb() == 0x80565c9 && self.r(0x2024029, 1) == 1
                    {
                        self.settle(false)?;
                        if required {
                            continue 'walk;
                        }
                        return Ok(());
                    }
                    return Err("not at wild prompt".into());
                }
                if crate::coach::active() {
                    let hp = self.r(0x2023c0c, 2);
                    hit = hit.max(before.saturating_sub(hp));
                    before = hp;
                    let choice = self.coach_capture(4 - spent, hit)?;
                    if choice == "flee" {
                        self.settle(false)?;
                        if required {
                            continue 'walk;
                        }
                        return Ok(());
                    }
                    if let Some(j) = choice.strip_prefix("item") {
                        self.spend_medicine(j.parse()?, &mut text, false)?;
                        for _ in 0..1700 {
                            self.watch_capture(&mut text)?;
                            if self.control() == 0x802e44d || self.cb() == 0x80565c9 {
                                break;
                            }
                            self.mash(1, 2);
                        }
                        continue;
                    }
                }
                spent += 1;
                self.blind_mut().rescue_throws = spent as u32;
                self.throw_only()?;
                for _ in 0..1700 {
                    self.watch_capture(&mut text)?;
                    if self.control() == 0x802e44d {
                        break;
                    }
                    if self.cb() == 0x80565c9
                        && self.r(0x2024029, 1) == 2
                        && self.r(0x2023e8a, 1) == 7
                    {
                        caught = true;
                        break;
                    }
                    self.mash(1, 2)
                }
                if self.r(0x20242da, 2) == 0 {
                    return Err("lead fainted during pivot".into());
                }
                if caught {
                    break;
                }
                if !crate::coach::active() && self.r(0x20242da, 2) * 2 < self.r(0x20242dc, 2) {
                    return Err("retire: capture unsafe".into());
                }
            }
            if !caught
                && crate::coach::active()
                && self.blind_mut().permanent_block
                && spent == 4
                && self.control() == 0x802e44d
            {
                return self.blocked_pivot();
            }
            if !caught {
                if crate::coach::active() {
                    return self.settle(false);
                }
                return Err("retire: reserve last ball for field partner".into());
            }
            return self.install_pivot(level, visible.id);
        }
        if crate::coach::active() {
            return Ok(());
        }
        Err("retire: no suitable encounter".into())
    }
    /// Block does not expire. Do not trade a possible escape now for the
    /// convenience of reserving one ball for a future HM helper. Shops are
    /// allowed to sell balls. Never attack the wild target to escape.
    pub(crate) fn blocked_pivot(&mut self) -> Result<()> {
        if !crate::coach::active()
            || self.map() != 1000
            || !self.blind_mut().permanent_block
            || self.r(0x2024029, 1) != 1
            || self.r(0x2022b4c, 4) & 8 != 0
            || self.control() != 0x802e44d
            || self.blind_mut().pivoted
        {
            return Err("expected blocked Forest capture".into());
        }
        let level = self.r(0x2023c66, 1);
        let id = self.r(0x2023c3c, 2) as usize;
        if level > self.r(0x20242d8, 1) + 4 || !Rom::open(&self.cart)?.species(id)?.eligible() {
            return Err("not a permitted pivot".into());
        }
        let total = 5 + self.blind_mut().bought_balls;
        for used in 4..total {
            if self.ball_types() != [4] {
                return Err("missing or unexpected emergency ball pocket".into());
            }
            let left = total - used;
            let mut prompt = format!(
                "wild capture: {left} throws left, HP {}/{}; Block confirmed, commit to this runner on catch.",
                self.r(0x2023c0c, 2),
                self.r(0x2023c10, 2)
            );
            let mut opts = vec!["ball".into()];
            for (j, item, value) in self.medicine_actions() {
                prompt.push_str(&format!("\nitem{j}: id={item} heal={value}"));
                opts.push(format!("item{j}"));
            }
            if crate::coach::safari_choice(
                self,
                &prompt,
                &opts,
                "ball",
                "Block prevents escape. A heal cannot remove it and gives a free reply. Spend an emergency ball on the already committed replacement.",
            )? != "ball"
            {
                return Err("blocked capture choice changed".into());
            }
            self.blind_mut().rescue_throws = used + 1;
            self.throw_only()?;
            let mut text = crate::dialogue::Dialogue::default();
            for _ in 0..1800 {
                self.watch_capture(&mut text)?;
                if self.control() == 0x802e44d {
                    break;
                }
                if self.cb() == 0x80565c9 && self.r(0x2024029, 1) == 2 && self.r(0x2023e8a, 1) == 7
                {
                    self.blind_mut().permanent_block = false;
                    return self.install_pivot(level, id);
                }
                self.mash(1, 2);
            }
            if self.control() != 0x802e44d {
                return Err("blocked pivot ball did not resolve".into());
            }
        }
        self.blocked_items()
    }
    fn install_pivot(&mut self, level: u32, id: usize) -> Result<()> {
        self.mash(1, 100);
        self.settle(false)?;
        if self.r(0x2024029, 1) != 2 {
            return Err("expected one catch".into());
        }
        // Party menu. Switch the new catch to lead immediately, removing
        // any held item before encountering the first trainer.
        self.fixed("Start -:65")?;
        match self.r(0x20370f4, 1) {
            0 => self.fixed("Down -:8")?,
            1 => (),
            _ => return Err("unexpected start menu position".into()),
        }
        self.fixed("A -:122 Right -:12 A -:33")?;
        self.party_row_from_bottom(1, 2)?;
        self.fixed("A -:24 Left -:12 A -:130 *B:220")?;
        self.unequip_lead(2, 1)?;
        if self.r(0x20242d8, 1) != level || self.r(0x20242da, 2) == 0 {
            return Err("runner switch failed".into());
        }
        // Store the old lead in the first box. It cannot be used for
        // combat or an HM. No more wild catches on this map.
        self.fixed("v29,62 v7,10 s v26,26 g11,2 Up:6 -:10 A -:55 A -:60 A -:80 *A:13 -:42 Down -:10 A -:125 Right -:16 A -:13 A -:65 A -:120 *B:65 *A:26 *B:190")?;
        if self.r(0x2024029, 1) != 1 || self.r(0x20242d8, 1) != level {
            return Err("deposit check failed".into());
        }
        self.fixed("heal n v5,51 v7,1")?;
        self.blind_mut().runners.push(id);
        self.blind_mut().pivoted = true;
        Ok(())
    }
}
#[test]
fn respects_catch_limit() {
    let mut s = Species {
        id: 59,
        base: [90; 6],
        ..Default::default()
    };
    assert!(target(&s, 9, 5));
    assert!(!target(&s, 10, 5));
    s.id = 145;
    assert!(!target(&s, 9, 5));
}
