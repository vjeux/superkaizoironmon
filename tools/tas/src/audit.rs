//! Independent, read-only checks at every decision of a US 1.1 power-on replay.
//! Not a complete proof of human rules: map ordering, items and forced events need review.
//! Enforce one visit per gym, all battles before walking out, independent of order.
use crate::{Result, core::Core};

const GYM_TRAINERS: &[(u32, &[u32])] = &[
    (6002, &[142, 414]),
    (7005, &[234, 150, 415]),
    (9006, &[141, 220, 423, 416]),
    (10016, &[132, 265, 160, 266, 402, 133, 267, 417]),
    (14002, &[317, 318, 319, 320, 321]),
    (14003, &[282, 280, 281, 462, 283, 463, 464, 420]),
    (11003, &[293, 292, 288, 295, 294, 289, 418]),
    (12000, &[213, 177, 178, 214, 179, 215, 180, 419]),
    (5001, &[322, 400, 296, 297, 323, 392, 401, 324, 350]),
];
use std::{collections::BTreeSet, fmt::Write};
#[derive(Default)]
pub struct Audit {
    pub report: String,
    seen: BTreeSet<u32>,
    trainer: Option<u32>,
    map: Option<u32>,
    wild: u32,
    actions: u32,
    badges: u32,
    last: u32,
    won: Option<u32>,
    safari_throws: u32,
    pivot: bool,
    champion_flag: bool,
    league: Vec<u32>,
    min_league_hp: Option<u32>,
    clear: bool,
    solo_entry: bool,
    helper_bags: usize,
    completed_gyms: BTreeSet<u32>,
}
impl Audit {
    pub fn tick(&mut self, c: &Core, frame: usize, keys: u16) -> Result<()> {
        let r = |a, n| c.read(a, n).expect("known RAM address");
        let cb = r(0x30030f4, 4);
        let sb = r(0x3005008, 4);
        let active = cb == 0x8011115;
        let flags = r(0x2022b4c, 4);
        let chosen = keys & 256 != 0 && self.last & 256 == 0;
        self.last = keys as u32;
        if cb == 0x080566b9 {
            return Err(format!("whiteout callback at frame {frame}").into());
        }
        if (0x02000000..0x0203c000).contains(&sb) && self.won == Some(439) {
            if !self.champion_flag && r(sb + 0xee0 + 0x4bc / 8, 1) & (1 << (0x4bc % 8)) != 0 {
                self.champion_flag = true;
                writeln!(self.report, "{frame}\tchampion-flag\t1")?;
            }
            if !self.clear && r(sb + 0xee0 + 0x82c / 8, 1) & (1 << (0x82c % 8)) != 0 {
                self.clear = true;
                writeln!(self.report, "{frame}\tgame-clear\t1")?;
            }
        }
        if active && self.trainer.is_some() && r(0x2023c0c, 2) == 0 && r(0x2023c10, 2) > 0 {
            return Err(format!("lead at zero HP on frame {frame}").into());
        }
        if active
            && self
                .trainer
                .is_some_and(|id| crate::rom::LEAGUE.contains(&(id as usize)))
        {
            let hp = r(0x2023c0c, 2);
            self.min_league_hp = Some(self.min_league_hp.unwrap_or(hp).min(hp));
        }
        if cb == 0x80565c9 && (0x02000000..0x0203c000).contains(&sb) {
            if let Some(id) = self.trainer.take() {
                let outcome = r(0x2023e8a, 1);
                if outcome != 1 {
                    return Err(format!("trainer {id} outcome {outcome} at {frame}").into());
                }
                if !self.seen.insert(id) {
                    return Err(format!("repeat trainer {id}").into());
                }
                self.won = Some(id);
                if crate::rom::LEAGUE.contains(&(id as usize)) {
                    self.league.push(id);
                }
                writeln!(
                    self.report,
                    "{frame}\twin\t{id}\tL{} HP {}/{}",
                    r(0x20242d8, 1),
                    r(0x20242da, 2),
                    r(0x20242dc, 2)
                )?;
            }
            let map = r(sb + 4, 1) * 1000 + r(sb + 5, 1);
            if !self.pivot
                && map == 1066
                && self.safari_throws == 1
                && r(0x2024029, 1) == if self.solo_entry { 2 } else { 3 }
                && r(0x2023e8a, 1) == 7
            {
                self.pivot = true;
                let captured = if self.solo_entry {
                    0x2024338
                } else {
                    0x202439c
                };
                writeln!(
                    self.report,
                    "{frame}\tsafari-capture\tWest\tL{} Speed={} SpA={}",
                    r(captured + 4, 1),
                    r(captured + 14, 2),
                    r(captured + 16, 2)
                )?;
            }
            if map == 1092 && (10..=12).contains(&r(sb, 2)) && (8..=10).contains(&r(sb + 2, 2)) {
                return Err("entered purified zone".into());
            }
            if self.map != Some(map) {
                if let Some(&(gym, trainers)) =
                    GYM_TRAINERS.iter().find(|(gym, _)| Some(*gym) == self.map)
                {
                    for id in trainers {
                        if !self.seen.contains(id) {
                            return Err(format!("left gym {gym} before trainer {id}").into());
                        }
                    }
                    self.completed_gyms.insert(gym);
                }
                if self.completed_gyms.contains(&map) {
                    return Err(format!("reentered gym {map}").into());
                }
                if map == 1063 {
                    if self.badges != 15 || self.pivot || !self.seen.contains(&417) {
                        return Err("unexpected Safari entry".into());
                    }
                    self.solo_entry = r(0x2024029, 1) == 1;
                    writeln!(
                        self.report,
                        "{frame}\tsafari-entry\tparty={}",
                        r(0x2024029, 1)
                    )?;
                }
                if ((1042..=1046).contains(&map) && !self.seen.contains(&417))
                    || (map == 30000 && !self.seen.contains(&415))
                    || (self.map == Some(3004)
                        && (3000..4000).contains(&map)
                        && !self.seen.contains(&430))
                {
                    return Err(format!("story order on map {map}").into());
                }
                self.map = Some(map);
                writeln!(
                    self.report,
                    "{frame}\tmap\t{}.{}\t{},{}",
                    map / 1000,
                    map % 1000,
                    r(sb, 2),
                    r(sb + 2, 2)
                )?;
            }
            let badges = r(sb + 0xfe4, 1);
            if badges != self.badges && r(0x3000f9c, 1) == 0 && r(0x2024029, 1) > 0 {
                self.badges = badges;
                writeln!(self.report, "{frame}\tbadges\t{badges:02x}")?;
            }
        }
        if !active || r(0x2023bc8, 1) & 1 == 0 {
            return Ok(());
        }
        let ctrl = r(0x3004fe0, 4);
        if ctrl == 0x80dd5b9 && chosen {
            let cursor = r(0x2023ff8, 1);
            if cursor == 0 {
                self.safari_throws += 1;
                if self.map != Some(1066)
                    || self.safari_throws > 1
                    || self.badges != 15
                    || r(0x2023c3c, 2) != 327
                    || r(0x2023c66, 1) != 41
                    || r(0x2023c5c, 1) != 11
                {
                    return Err(format!("unexpected Safari throw at {frame}").into());
                }
                writeln!(
                    self.report,
                    "{frame}\tsafari-ball\tCrawdaunt L41 Water Absorb"
                )?;
            } else if cursor != 3 {
                return Err("unplanned Safari action".into());
            }
        }
        let action = matches!(ctrl, 0x802e44d | 0x80e7651);
        let moves = matches!(ctrl, 0x802ea25 | 0x80e799d);
        if !action && !moves {
            return Ok(());
        }
        let trainer = flags & 8 != 0;
        let id = r(0x20386ae, 2);
        let species = r(0x2023be4, 2);
        let item = r(0x2023c12, 2);
        let ability = r(0x2023c04, 1);
        if trainer && self.trainer.is_none() {
            if self.map.is_some_and(|m| (1004..=1029).contains(&m)) && id != 427 {
                return Err("non-rival trainer aboard ship".into());
            }
            if self.seen.contains(&356)
                && !self.seen.contains(&415)
                && !matches!(id, 234 | 150 | 415)
            {
                return Err("detour between bridge and Misty".into());
            }
            if r(0x2023bcc, 1) != 2 || r(0x2023bce, 2) != 0 {
                return Err("expected a singles battle with lead".into());
            }
            self.trainer = Some(id);
            writeln!(
                self.report,
                "{frame}\ttrainer\t{id}\tspecies={species} ability={ability} item={item}"
            )?;
            if id != 327 && (item != 0 || matches!(ability, 4 | 75)) {
                return Err(format!("hold or ability outside strategy at trainer {id}").into());
            }
            if species != if self.pivot { 327 } else { 131 } || (self.pivot && ability != 11) {
                return Err(
                    format!("wrong trainer lead at {frame}: {species} ability {ability}").into(),
                );
            }
            let sb2 = r(0x300500c, 4);
            if !(0x02000000..0x0203f000).contains(&sb2) || r(sb2 + 21, 1) & 2 == 0 {
                return Err("not Set battle style".into());
            }
        }
        if !chosen {
            return Ok(());
        }
        let ghost = self.map == Some(1093) && flags & 0xa000 == 0xa000;
        if action && ghost {
            writeln!(self.report, "{frame}\tstory\tSilph Scope ghost")?;
        }
        if action && !trainer && !ghost {
            match r(0x2023ff8, 1) {
                3 => self.wild += 1,
                1 if self.map == Some(3024) && r(0x2024029, 1) == 1 => {
                    self.helper_bags += 1;
                    writeln!(self.report, "{frame}\tbag\tRoute 6 HM friend")?
                }
                _ => return Err(format!("unexpected wild action at frame {frame}").into()),
            }
        }
        if action && trainer && r(0x2023ff8, 1) != 0 {
            return Err(format!("non-Fight trainer action at {frame}").into());
        }
        if moves {
            let slot = r(0x2023ffc, 1);
            if slot > 3 {
                return Err("move cursor outside grid".into());
            }
            let mv = r(0x2023bf0 + slot * 2, 2);
            if (!trainer && !ghost)
                || r(0x2023bce, 2) != 0
                || !matches!(mv, 8 | 53 | 56 | 59 | 152 | 242 | 323)
            {
                return Err(format!("unplanned move #{mv} at {frame}").into());
            }
            self.actions += 1;
            writeln!(
                self.report,
                "{frame}\tmove\t{mv}\ttrainer={id} foe={} L{} HP={}",
                r(0x2023c3c, 2),
                r(0x2023c66, 1),
                r(0x2023c0c, 2)
            )?;
        }
        Ok(())
    }
    pub fn victory(&mut self, c: &Core) -> Result<()> {
        let sb = c.read(0x03005008, 4)?;
        if self.league != [410, 411, 412, 413, 439]
            || self.won != Some(439)
            || self.badges != 255
            || !self.pivot
            || !self.solo_entry
            || !self.champion_flag
            || self.helper_bags != 1
            || self.completed_gyms.len() != GYM_TRAINERS.len()
            || ![356, 427, 430, 348, 433, 349, 436]
                .iter()
                .all(|id| self.seen.contains(id))
            || self.safari_throws != 1
            || !self.clear
            || self.map != Some(1080)
            || c.read(sb + 4, 2)? != 0x5001
            || c.read(0x030030f4, 4)? != 0x080f1e39
            || c.read(0x02023e8a, 1)? != 1
            || c.read(0x02023be4, 2)? != 327
            || c.read(0x02023c0c, 2)? == 0
            || c.read(0x02024029, 1)? != 2
        {
            return Err(format!(
                "no verified finish: league={:?}, map={:?}, badges={}, clear={}, pivot={}",
                self.league, self.map, self.badges, self.clear, self.pivot
            )
            .into());
        }
        // The Hall ceremony heals the party. Use the final battle record here.
        writeln!(
            self.report,
            "finish\tHall of Fame\tCrawdaunt L{} battle-HP={}/{} PP={}/{}/{}/{} min-League-HP={} WRAM={}",
            c.read(0x2023c0e, 1)?,
            c.read(0x2023c0c, 2)?,
            c.read(0x2023c10, 2)?,
            c.read(0x2023c08, 1)?,
            c.read(0x2023c09, 1)?,
            c.read(0x2023c0a, 1)?,
            c.read(0x2023c0b, 1)?,
            self.min_league_hp.ok_or("no league HP")?,
            c.fingerprint()
        )?;
        Ok(())
    }
    pub fn finish(mut self) -> Result<String> {
        if self.trainer.is_some() || !self.seen.contains(&327) {
            return Err("incomplete opening or pending battle".into());
        }
        writeln!(
            self.report,
            "summary\ttrainers={}\tattacks={}\twild-run-inputs={}\tbadges={:02x}\tlast-trainer={}",
            self.seen.len(),
            self.actions,
            self.wild,
            self.badges,
            self.won.unwrap()
        )?;
        Ok(self.report)
    }
}
