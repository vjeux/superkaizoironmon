//! A single Safari visit. No hidden species checks, timing choices or restores.
//! With the field partner in storage, only legally caught candidates can be
//! selected. Read the actual open Summary pages, never a party data structure.
use crate::{
    Result,
    play::Play,
    player,
    rom::{Move, Rom, Species},
    scout::Actor,
};
const COUNT: u32 = 0x2024029;
const BALLS: u32 = 0x2039994;
const STEPS: u32 = 0x2039996;
const PROMPT: u32 = 0x80dd5b9;
const FIELD: u32 = 0x80565c9;
const SUMMARY: u32 = 0x8137f61;
fn consider(s: &Species, l: u32, lead: u32, previous: &[usize], steps: u32, balls: u32) -> bool {
    let total: u32 = s.base.iter().map(|x| u32::from(*x)).sum();
    let floor = if steps > 75 && balls >= 12 {
        470
    } else if steps > 38 && balls > 7 {
        415
    } else if steps > 20 {
        335
    } else {
        0
    };
    s.eligible()
        && !previous.contains(&s.id)
        && l <= lead + 4
        && total + 4 * l.saturating_sub(35) >= floor
}
#[test]
fn pivot_constraints_do_not_relax_at_deadline() {
    let mut s = Species {
        id: 131,
        base: [80; 6],
        ..Default::default()
    };
    assert!(consider(&s, 41, 45, &[327], 100, 30));
    assert!(!consider(&s, 41, 45, &[131], 5, 2));
    assert!(!consider(&s, 41, 36, &[], 5, 2));
    s.id = 150;
    assert!(!consider(&s, 40, 48, &[], 5, 2));
}
// Byte ranges of formatted UI fields, disjoint from the summary's private
// currentMon. 1 = skills page, 2 = move list. Verified on the stock 1.1 UI.
fn shown(page: u32, offset: u32, size: usize) -> bool {
    match (page, size) {
        (1, 1) => {
            (0x3028..0x3032).contains(&offset)
                || (0x3090..0x3099).contains(&offset)
                || (0x309c..0x30b5).contains(&offset)
                || (0x31bc..0x31c9).contains(&offset)
        }
        (0, 1) => (0x3028..0x3032).contains(&offset) || (0x3074..0x3082).contains(&offset),
        (2, 2) => (0x3258..0x3260).contains(&offset) && offset.is_multiple_of(2),
        _ => false,
    }
}
#[test]
fn only_the_displayed_fields() {
    assert!(shown(1, 0x31bc, 1));
    assert!(!shown(1, 0x3258, 2));
    assert!(shown(2, 0x3258, 2));
    assert!(!shown(2, 0x3259, 2));
    assert!(!shown(2, 0x3260, 2));
    for a in 0x3290..0x3300 {
        for p in 0..3 {
            assert!(!shown(p, a, 1) && !shown(p, a, 2));
        }
    }
}
impl Play {
    fn summary_field(&self, slot: u32, page: u32, off: u32, n: usize) -> Result<u32> {
        if self.cb() != SUMMARY || self.r(0x203b0a9, 1) != slot || !shown(page, off, n) {
            return Err("not viewing the selected Safari summary field".into());
        }
        let base = self.c.read(0x203b140, 4)?;
        if !(0x2000000..0x2020000).contains(&base) || self.c.read(base + 0x3214, 1)? != page {
            return Err("wrong Summary page".into());
        }
        self.c.read(base + off, n)
    }
    fn label(&self, slot: u32, off: u32, len: u32) -> Result<String> {
        let mut s = String::new();
        for i in 0..len {
            let info_page = slot == 0 && (off == 0x3074 || off == 0x3028 && self.map() == 11005);
            let b = self.summary_field(slot, u32::from(!info_page), off + i, 1)? as u8;
            s.push(match b {
                255 => break,
                0 => ' ',
                0xa1..=0xaa => (b - 0xa1 + b'0') as char,
                0xbb..=0xd4 => (b - 0xbb + b'A') as char,
                0xd5..=0xee => (b - 0xd5 + b'A') as char,
                0xad => '.',
                0xae => '-',
                0xb4 => '\'',
                0xb5 => '♂',
                0xb6 => '♀',
                0xba => '/',
                _ => '?',
            })
        }
        Ok(s.trim().to_string())
    }
    pub(crate) fn inspect_catch(
        &mut self,
        slot: u32,
        id: usize,
        level: u32,
    ) -> Result<Option<u64>> {
        if self.map() != 11005
            || !(1..=3).contains(&slot)
            || self.r(COUNT, 1) <= slot
            || self.r(COUNT, 1) > 4
            || self.r(self.sb() + 0xfe4, 1) != 15
        {
            return Err("outside Fuchsia candidate comparison".into());
        }
        self.start_menu(1)?;
        self.fixed("A -:125 Right -:14")?;
        for _ in 1..slot {
            self.fixed("Down -:10")?;
        }
        if self.cb() != 0x811ec19 || self.r(0x203b0a9, 1) != slot {
            return Err("wrong catch highlighted".into());
        }
        let (name, actor, moves) = self.skills_and_moves(slot, level)?;
        let rom = Rom::open(&self.cart)?;
        let stats = actor.stats;
        let max = stats[0];
        let ab = actor.ability;
        let ability = rom.ability(ab)?;
        if rom.species(id)?.name.to_uppercase() != name || !rom.species(id)?.eligible() {
            return Err("wrong Safari candidate".into());
        }
        let power = player::loadout(moves.each_ref(), actor, &rom.chart);
        let score = if matches!(ab, 4 | 53 | 75) || power == 0 {
            None
        } else {
            let durability =
                u64::from(max) * u64::from(stats[2].min(stats[5]) + stats[2].max(stats[5]) / 3);
            let speed = u64::from(stats[3].min(180));
            Some(power / 100 * (50 + speed) * durability.isqrt().max(1))
        };
        let summary = format!(
            "Safari: candidate {slot}: {name} L{level} {ability} {stats:?} {:?} score={score:?}",
            moves.each_ref().map(|m| m.name.as_str())
        );
        println!("{summary}");
        crate::coach::event(&summary);
        Ok(score)
    }
    pub(crate) fn party_row_from_bottom(&mut self, slot: u32, above_cancel: u32) -> Result<()> {
        let last = self.r(0x203ade8, 1);
        if self.cb() != 0x811ec19
            || self.r(0x203b0a9, 1) != slot
            || !(2..=7).contains(&last)
            || last <= above_cancel
            || self.r(0x203ade6, 1) != 0
        {
            return Err(format!("expected party actions at slot {slot}, last row {last}").into());
        }
        for _ in 0..last - above_cancel {
            self.fixed("Down -:9")?;
        }
        if self.r(0x203ade6, 1) != last - above_cancel {
            return Err("party menu cursor mismatch".into());
        }
        Ok(())
    }
    // On field menus, Dig/Teleport/etc insert actions after Summary. The
    // item entry is immediately before Cancel, regardless of the move set.
    pub(crate) fn unequip_lead(&mut self, party: u32, row: u32) -> Result<()> {
        self.expect_party(party)?;
        self.start_menu(row)?;
        self.fixed("A -:125 A -:34")?;
        self.party_row_from_bottom(0, 1)?;
        self.fixed("A -:25 Down -:8 A -:90 *B:210")?;
        self.expect_party(party)?;
        self.start_menu(row)?;
        self.fixed("A -:125 A -:34 A -:135")?;
        let item = self.label(0, 0x3074, 14)?;
        self.fixed("*B:385")?;
        self.expect_party(party)?;
        if item != "NONE" {
            return Err("item removal failed on the lead Summary page".into());
        }
        crate::coach::event("Checkpoint: Summary confirmed empty held item slot before travel.");
        Ok(())
    }
    // Super Kaizo permits Pickup only with no benefit. Inspect the lead
    // after a victory, before moving or spending any items. Never take an
    // unidentified Pickup item into the usable bag or another battle.
    pub(crate) fn check_pickup(&mut self) -> Result<()> {
        let party = self.r(0x2024029, 1);
        self.expect_party(party)?;
        self.start_menu(1)?;
        self.fixed("A -:125 A -:34 A -:135")?;
        let item = self.label(0, 0x3074, 14)?;
        self.fixed("*B:385")?;
        self.expect_party(party)?;
        if item != "NONE" {
            return Err("Pickup item on lead: discard before any further movement or use".into());
        }
        crate::coach::event("Checkpoint: lead Summary confirmed no Pickup item after the trainer.");
        Ok(())
    }
    pub(crate) fn forest_strength(&mut self) -> Result<bool> {
        self.fixed("map:1.0 badge:00")?;
        self.expect_party(1)?;
        self.start_menu(1)?;
        self.fixed("A -:125")?;
        if self.cb() != 0x811ec19 || self.r(0x203b0a9, 1) != 0 {
            return Err("expected solo starter".into());
        }
        let level = self.r(0x20242d8, 1);
        let (name, actor, moves) = self.skills_and_moves(0, level)?;
        self.expect_party(1)?;
        let rom = Rom::open(&self.cart)?;
        let score = player::checkpoint_strength(actor, &moves, &rom.chart);
        let summary = format!(
            "Checkpoint: {name} L{level} {} {:?} {:?} strength={score}",
            rom.ability(actor.ability)?,
            actor.stats,
            moves.each_ref().map(|m| m.name.as_str())
        );
        println!("{summary}");
        crate::coach::event(&summary);
        let restricted = matches!(actor.ability, 4 | 53 | 75);
        let eligible = (7..=9).contains(&level)
            && !restricted
            && self.r(0x20242da, 2) == actor.stats[0]
            && self.r(0x20242d4, 4) & 255 == 0
            && self.bag_contents().contains(&13);
        let seek = if eligible {
            let x = player::crossing::features(actor, &moves, &rom.chart);
            let gain = player::crossing::value(x);
            crate::coach::event(&format!(
                "Checkpoint: crossing-v1 estimated scout minus keep value {gain:+.6}; synthetic estimate, before any Forest scouting."
            ));
            // Only the ordinary voluntary choice reaches this point. No arm
            // can change a mandatory replacement, lab, or wild encounter.
            use crate::forest_trial::{Arm, ENV};
            let arm = match std::env::var(ENV) {
                Ok(s) => Arm::parse(&s).ok_or("unknown Forest experiment arm")?,
                Err(std::env::VarError::NotPresent) => Arm::Outside,
                Err(e) => return Err(e.into()),
            };
            if arm != Arm::Outside {
                crate::coach::event(&format!(
                    "Checkpoint: Forest trial v1 {} gain={gain} margin={} seek={}",
                    arm.name(),
                    Arm::margin(gain),
                    arm.seek(gain)
                ));
            }
            arm.seek(gain)
        } else {
            crate::coach::event(if restricted {
                "Checkpoint: replacement required; no voluntary comparison."
            } else {
                "Checkpoint: outside crossing-v1 band; use the original 20000 strength rule."
            });
            restricted || score < 20_000
        };
        self.blind_mut().must_pivot = restricted;
        Ok(seek)
    }
    fn skills_and_moves(&mut self, slot: u32, level: u32) -> Result<(String, Actor, [Move; 4])> {
        self.fixed("A -:32 A -:120 Right -:75")?;
        let name = self.label(slot, 0x3028, 10)?;
        let ability = self.label(slot, 0x31bc, 13)?;
        let hp = self.label(slot, 0x3090, 9)?;
        let max = hp
            .split_once('/')
            .ok_or("bad HP text")?
            .1
            .trim()
            .parse::<u32>()?;
        let mut stats = [max, 0, 0, 0, 0, 0];
        for (i, index) in [1, 2, 4, 5, 3].into_iter().enumerate() {
            stats[index] = self.label(slot, 0x309c + 5 * i as u32, 5)?.parse()?;
        }
        self.fixed("Right -:75")?;
        let mut ids = [0; 4];
        for (i, x) in ids.iter_mut().enumerate() {
            *x = self.summary_field(slot, 2, 0x3258 + 2 * i as u32, 2)? as usize;
        }
        self.fixed("*B:385")?;
        let rom = Rom::open(&self.cart)?;
        let mon = (1..=251)
            .chain(277..=411)
            .filter_map(|i| rom.species(i).ok())
            .find(|x| x.name.to_uppercase() == name)
            .ok_or_else(|| format!("unrecognized Summary name {name}"))?;
        if stats.contains(&0) {
            return Err("empty skill on summary".into());
        }
        let ab = (1..=77)
            .find(|&j| rom.ability(j).is_ok_and(|x| x.to_uppercase() == ability))
            .ok_or_else(|| format!("unknown ability label {ability}"))?;
        let mut moves = [const { None }; 4];
        for (i, mid) in ids.into_iter().enumerate() {
            moves[i] = Some(if mid == 0 {
                Move::default()
            } else {
                rom.attack(mid)?
            });
        }
        let moves = moves.map(Option::unwrap);
        let actor = Actor {
            types: mon.types,
            stats,
            ability: ab,
            level,
        };
        Ok((name, actor, moves))
    }
    fn safari_step(&mut self, right: bool) -> Result<()> {
        let pos = self.pos();
        for _ in 0..30 {
            self.frames(if right { 128 } else { 64 }, 1);
            if self.pos() != pos || self.locked() {
                break;
            }
        }
        self.frames(0, 3);
        for i in 0..1400 {
            if self.cb() == 0x8011115 && self.control() == PROMPT
                || self.cb() == FIELD && !self.locked() && self.r(0x203707b, 1) == 0 && i >= 16
            {
                return Ok(());
            }
            self.frames(if i % 2 == 0 { 1 } else { 0 }, 1);
        }
        Err("unresolved Safari step".into())
    }
    fn safari_throw(&mut self) -> Result<bool> {
        let n = self.r(COUNT, 1);
        let balls = self.r(BALLS, 1);
        if !(1..=3).contains(&n)
            || balls <= 1
            || self.control() != PROMPT
            || self.r(0x2023ff8, 1) != 0
        {
            return Err("unsafe Safari action".into());
        }
        self.tap(256);
        for t in 0..3000 {
            if t > 50
                && self.control() == PROMPT
                && self.cb() == 0x8011115
                && self.r(BALLS, 1) < balls
            {
                return Ok(false);
            }
            if t > 50 && self.cb() == FIELD && self.r(BALLS, 1) < balls {
                self.mash(1, 100);
                self.settle(false)?;
                let caught = self.r(COUNT, 1) == n + 1;
                if caught != (self.r(0x2023e8a, 1) == 7) {
                    return Err("inconsistent Safari catch".into());
                }
                return Ok(caught);
            }
            self.frames(if t % 2 == 0 { 1 } else { 0 }, 1);
        }
        Err("no Safari throw outcome".into())
    }
    pub(crate) fn safari(&mut self) -> Result<()> {
        self.fixed("badge:0f map:1.66")?;
        self.expect_party(1)?;
        let lead = self.r(0x20242d8, 1);
        let past = self.blind_mut().runners.clone();
        if past.is_empty() || self.blind_mut().final_runner.is_some() {
            return Err("missing runner history or already pivoted".into());
        }
        let mut catches = vec![];
        let mut right = true;
        for _ in 0..145 {
            let steps = self.r(STEPS, 2);
            let balls = self.r(BALLS, 1);
            if steps <= 3 || balls <= 1 || catches.len() == 3 {
                break;
            }
            let (x, y) = self.pos();
            if self.map() != 1066 || y != 27 || !(18..=24).contains(&x) {
                return Err("off Safari West row".into());
            }
            if x >= 24 {
                right = false
            } else if x <= 18 {
                right = true
            }
            self.safari_step(right)?;
            if self.control() != PROMPT || self.cb() != 0x8011115 {
                continue;
            }
            let id = self.r(0x2023c3c, 2) as usize;
            let level = self.r(0x2023c66, 1);
            let s = Rom::open(&self.cart)?.species(id)?;
            let take = consider(&s, level, lead, &past, steps, balls);
            println!(
                "Safari {} L{level}, {steps} steps {balls} balls target={take}",
                s.name
            );
            if !s.eligible() || past.contains(&id) || level > lead + 4 {
                self.settle(false)?;
                continue;
            }
            let bst = s.base.iter().map(|x| u32::from(*x)).sum::<u32>();
            for _ in 0..30 {
                let supply = self.r(BALLS, 1);
                if supply <= 1
                    || crate::coach::safari_choice(
                        self,
                        &format!(
                            "Safari: {} L{level} BST={bst}, {steps} steps, {supply} balls, {} catches",
                            s.name,
                            catches.len()
                        ),
                        &["ball".into(), "pass".into()],
                        if take { "ball" } else { "pass" },
                        "Compare visible level and species potential against remaining steps, balls and catch slots.",
                    )? == "pass"
                {
                    self.settle(false)?;
                    break;
                }
                if self.safari_throw()? {
                    catches.push((id, level));
                    break;
                }
                if self.cb() == FIELD {
                    break;
                }
            }
            self.expect_party(catches.len() as u32 + 1)?;
        }
        if catches.is_empty() {
            return Err("no eligible Safari catch, replacement required".into());
        }
        self.leave()?;
        let mut best = None;
        let mut choices = vec![];
        for (i, &(id, l)) in catches.iter().enumerate() {
            if let Some(score) = self.inspect_catch(i as u32 + 1, id, l)? {
                choices.push(format!("runner{}", i + 1));
                if best.is_none_or(|(s, _)| s < score) {
                    best = Some((score, i));
                }
            }
        }
        let (_, suggested) = best.ok_or("no usable Safari catch")?;
        let winner = crate::coach::safari_choice(self,"Safari: select a new runner for the rest of the game",&choices,&format!("runner{}",suggested+1),"Balance reliable coverage, speed and durability for the second half; box the other candidates and original lead.")?[6..].parse::<usize>()?-1;
        let (id, level) = catches[winner];
        self.box_others(winner, catches.len())?;
        self.transfer()?;
        if self.r(0x20242d8, 1) != level || past.contains(&id) {
            return Err("wrong Safari runner".into());
        }
        self.start_menu(1)?;
        self.fixed("A -:125 A -:34 Up -:8 Up -:8 A -:25 Down -:8 A -:90 *B:210")?;
        self.expect_party(2)?;
        self.start_menu(1)?;
        self.fixed("A -:125 A -:34 A -:135")?;
        if self.label(0, 0x3028, 10)? != Rom::open(&self.cart)?.species(id)?.name.to_uppercase()
            || self.label(0, 0x3074, 14)? != "NONE"
        {
            return Err("new lead name or empty held-item slot not confirmed".into());
        }
        self.fixed("*B:385")?;
        self.expect_party(2)?;
        self.blind_mut().final_runner = Some(id);
        self.fixed("heal map:3.7")?;
        Ok(())
    }
}
