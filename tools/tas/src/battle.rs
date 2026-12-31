//! Search the actual emulated opponent, not a reconstruction of the trainer AI.
use crate::{Result, play::Play, rom::Rom, scout::Actor};
const ACTION: [u32; 2] = [0x802e44d, 0x80e7651];
const MOVE: [u32; 2] = [0x802ea25, 0x80e799d];
const BATTLE: u32 = 0x8011115;
const MON: u32 = 0x2023be4;
const A: u16 = 256;
const B: u16 = 1;
// Visible badges only. The raw sleep field also encodes a private countdown;
// remove it at the common read boundary before any policy or journal sees it.
fn status_badge(bits: u32) -> u32 {
    (bits & 0xf8) | u32::from(bits & 7 != 0)
}
#[test]
fn no_sleep_duration_in_observations() {
    for i in 1..=7 {
        assert_eq!(status_badge(i), 1);
        assert_eq!(status_badge(0xa000 | i), 1)
    }
    for i in [0, 8, 16, 32, 64, 128] {
        assert_eq!(status_badge(i), i);
    }
}
impl Play {
    pub fn r(&self, a: u32, n: usize) -> u32 {
        if self.is_blind() {
            let sb = self.c.read(0x3005008, 4).expect("field state pointer");
            assert!(
                crate::blind::permitted(a, n, sb),
                "non-public observation {a:08x} length {n}"
            );
            if a == MON + 76 || a == 0x20242d4 {
                return status_badge(self.c.read(a, n).expect("own status"));
            }
            if a == MON + 80 {
                return self.c.read(a, n).expect("own move lock") & 0x80000000;
            }
        }
        self.c.read(a, n).expect("mapped US 1.1 RAM")
    }
    pub fn cb(&self) -> u32 {
        self.r(0x30030f4, 4)
    }
    pub fn control(&self) -> u32 {
        if self.cb() == BATTLE && self.r(0x2023bc8, 1) & 1 != 0 {
            self.r(0x3004fe0, 4)
        } else {
            0
        }
    }
    fn hp(&self, enemy: bool) -> u32 {
        self.r(MON + 88 * u32::from(enemy) + 40, 2)
    }
    pub(crate) fn actor(&self, i: u32) -> Actor {
        let a = MON + i * 88;
        Actor {
            stats: [44, 2, 4, 6, 8, 10].map(|x| self.r(a + x, 2)),
            types: [self.r(a + 33, 1) as u8, self.r(a + 34, 1) as u8],
            ability: self.r(a + 32, 1) as u8,
            level: self.r(a + 42, 1),
        }
    }
    pub fn tap(&mut self, k: u16) {
        self.frames(k, 1);
        self.frames(0, 1)
    }
    pub(crate) fn cursor(&mut self, addr: u32, target: u32) -> Result<()> {
        for _ in 0..12 {
            let k = self.r(addr, 1);
            if k == target {
                return Ok(());
            }
            self.tap(if (k ^ target) & 1 != 0 {
                if k & 1 == 0 { 128 } else { 64 }
            } else if k & 2 == 0 {
                32
            } else {
                16
            });
        }
        Err(format!("cursor {addr:x} not at {target}").into())
    }
    fn skip(&mut self) {
        // First prompt: decline learning. Second prompt: confirm giving up.
        let q = self.r(0x2023d74, 4);
        // Slot 0 is reserved for the level-up attack on each leg of seed 26281796.
        let pair = (self.r(MON, 2), self.r(0x2024022, 2));
        let learn = q == 0x081d8a9c
            && match &self.straight {
                Some(p) => p.learn.contains(&pair),
                None => matches!(pair, (131, 152) | (327, 323)),
            };
        let press = if q == 0x081d8aab || learn { A } else { B };
        self.frames(
            if self.inputs.last() == Some(&press) {
                0
            } else {
                press
            },
            1,
        )
    }
    fn turn(&mut self, limit: usize) -> Result<()> {
        let r = Rom::open(&self.cart)?;
        let me = self.actor(0);
        let enemy = self.actor(1);
        let mut ranking = vec![];
        for j in 0..4 {
            let id = self.r(MON + 12 + j * 2, 2);
            let pp = self.r(MON + 36 + j, 1);
            if id == 0 || pp == 0 {
                continue;
            }
            let m = r.attack(id as usize)?;
            if !m.usable()
                || (matches!(me.ability, 37 | 74) && m.kind <= 8)
                || matches!(m.id, 36 | 38 | 66 | 344 | 251 | 255)
                || (self.r(MON, 2) == 327 && !matches!(m.id, 53 | 56 | 242 | 323))
            {
                continue;
            }
            let mut dmg = me.hit(&m, &enemy, &r.chart, false);
            if matches!(id, 284 | 323) {
                dmg = dmg * self.hp(false) / me.stats[0].max(1)
            }
            if dmg == 0 {
                continue;
            }
            // On the League gauntlet conserve scarce Water attacks, unless a
            // low-HP Water Spout or a risky opponent dictates otherwise.
            let mut score = dmg.min(self.hp(true)) * 100 + pp * 2 + u32::from(!m.contact) * 10;
            if (1075..=1079).contains(&self.map()) {
                let foe = self.r(MON + 88, 2);
                let want = match foe {
                    300 | 49 | 369 | 279 | 168 | 214 | 336 | 294 => 53,
                    121 | 28 | 196 | 368 | 378 | 411 | 146 | 230 | 232 | 184 | 99 | 80 => 242,
                    305 | 217 | 31 | 213 | 164 | 250 => 323,
                    219 | 384 => 56,
                    _ => 0,
                };
                if id == want {
                    score += 100_000;
                }
            }
            ranking.push((std::cmp::Reverse(score), j, m.name));
        }
        ranking.sort();
        if ranking.is_empty() {
            return Err("no usable damaging move left".into());
        }
        let n = self.inputs.len();
        let start = self.c.snapshot()?;
        let h = self.hp(false);
        let opp = self.hp(true);
        let old_status = self.r(MON + 76, 4);
        let mut best = None;
        let mut tries = 0;
        let foe_id = self.r(MON + 88, 2);
        // Follow counterattacks through to the next decision. Against a KO, stop
        // immediately to avoid re-running the opponent change and level-up text.
        'moves: for (_, slot, label) in &ranking {
            self.c.restore(&start)?;
            self.inputs.truncate(n);
            self.cursor(0x2023ffc, *slot)?;
            let selected = self.c.snapshot()?;
            let pos = self.inputs.len();
            for delay in 0..=limit {
                if delay != 0 {
                    self.c.restore(&selected)?;
                    self.inputs.truncate(pos)
                }
                self.frames(0, delay);
                self.tap(A);
                tries += 1;
                for _ in 0..1250 {
                    if self.hp(true) == 0
                        || self.hp(false) == 0
                        || self.cb() != BATTLE
                        || ACTION.contains(&self.control())
                        || MOVE.contains(&self.control())
                    {
                        break;
                    }
                    self.skip();
                }
                // A mandatory flinch (e.g. first-turn Fake Out), sleep or a Protect turn
                // can be survivable even though no action damages the opponent yet.
                if self.hp(false) == 0
                    || self.cb() != BATTLE
                    || (self.hp(true) >= opp && !ACTION.contains(&self.control()))
                {
                    continue;
                }
                // Static and Rough Skin can resolve after the HP bar reaches zero.
                // Score their actual cost before picking a winning timing.
                if self.hp(true) == 0 && matches!(enemy.ability, 9 | 24 | 27 | 38 | 49 | 56) {
                    for _ in 0..75 {
                        if self.cb() != BATTLE || self.hp(true) > 0 || self.hp(false) == 0 {
                            break;
                        }
                        self.skip();
                    }
                }
                if self.hp(false) == 0 || self.hp(true) > enemy.stats[0] {
                    continue;
                }
                let remaining = self.hp(true);
                let dealt = opp.saturating_sub(remaining);
                let lost = h.saturating_sub(self.hp(false));
                let status = self.r(MON + 76, 4) != old_status || self.r(MON + 80, 4) & 7 != 0;
                let quality = dealt * 1000 / opp
                    + 800 * u32::from(dealt == opp)
                    + 200 * u32::from(self.r(MON + 88 + 76, 4) & 32 != 0);
                let score = quality as i32
                    - (lost * 1250 / h.max(1)) as i32
                    - 1500 * i32::from(status)
                    - remaining.saturating_sub(opp) as i32;
                if best.as_ref().is_none_or(|(s, _, _, _, _, _, _)| score > *s) {
                    best = Some((
                        score,
                        self.inputs[n..].to_vec(),
                        label.clone(),
                        delay,
                        dealt,
                        lost,
                        remaining,
                    ));
                }
                if dealt == opp && lost == 0 && !status
                    || (delay >= 4 && dealt * 2 >= opp && lost == 0 && !status && limit < 10)
                {
                    break 'moves;
                }
            }
        }
        self.c.restore(&start)?;
        self.inputs.truncate(n);
        let Some((_, inputs, label, delay, dealt, lost, remaining)) = best else {
            return Err(format!("no safe hit in {tries} trials").into());
        };
        for k in inputs {
            self.frames(k, 1)
        }
        if self.hp(true) != remaining {
            return Err("turn replay diverged".into());
        }
        if std::env::var_os("SKIM_TRACE").is_some() {
            println!(
                "{n} vs #{foe_id} L{} {label} wait={delay} damage={dealt}/{opp} lost={lost}/{h} trials={tries}",
                enemy.level
            );
        }
        Ok(())
    }
    pub(crate) fn trainer_text(&mut self, dialogue: &mut crate::dialogue::Dialogue) -> Result<()> {
        if self.is_blind()
            && self.cb() == BATTLE
            && let Some(text) = dialogue.line(&self.c)?
        {
            crate::coach::battle_event(text, self.hp(false));
            if text.contains(" STOLE FOE ") {
                let trainer = self.r(0x2022b4c, 4) & 8 != 0;
                self.blind_mut().trainer_item(text, trainer);
            }
            self.blind_mut().notes.record(text);
            if text.starts_with("FOE ")
                && (text.contains(" USED ")
                    || text.contains(" WITH ")
                    || text.contains(" ABSORB")
                    || text.contains("COLOR CHANGE"))
            {
                println!("display\t{}\t{text}", self.inputs.len());
            }
        }
        Ok(())
    }
    pub fn battle(&mut self, limit: usize) -> Result<()> {
        let start = self.inputs.len();
        let mut seen = false;
        let mut dialogue = crate::dialogue::Dialogue::default();
        let mut items = 0;
        let mut turns = 0;
        while self.inputs.len() - start < if self.is_blind() { 180000 } else { 40000 } {
            if self.cb() == BATTLE {
                self.trainer_text(&mut dialogue)?;
                seen = true;
                let ctrl = self.control();
                if ACTION.contains(&ctrl) {
                    let flags = self.r(0x2022b4c, 4);
                    if flags & 8 == 0 && !(self.map() == 1093 && flags & 0xa000 == 0xa000) {
                        return Err("not a trainer or the required Tower ghost".into());
                    }
                    if self.r(0x2023bce, 2) != 0 || self.r(0x2023bcc, 1) != 2 {
                        return Err("expected solo lead, singles".into());
                    }
                    if crate::coach::active() {
                        if self.coach_action(&mut dialogue)? {
                            items += 1;
                            continue;
                        }
                    } else if self.is_blind() && items < 8 && self.medicine(&mut dialogue)? {
                        items += 1;
                        continue;
                    }
                    self.cursor(0x2023ff8, 0)?;
                    self.tap(A);
                    continue;
                }
                if MOVE.contains(&ctrl) {
                    turns += 1;
                    if turns > if self.is_blind() { 320 } else { 50 } {
                        return Err("too many turns".into());
                    }
                    if crate::coach::active() {
                        self.coach_move()?
                    } else if self.is_blind() {
                        self.play_visible()?
                    } else if self.straight.as_ref().is_some_and(|p| p.planning) {
                        self.deliberate()?
                    } else if self.straight.is_some() {
                        self.choose()?
                    } else {
                        self.turn(limit)?
                    }
                    continue;
                }
                if turns > 0 && self.hp(false) == 0 {
                    return Err("lead fainted".into());
                }
            } else if seen && self.cb() == 0x80565c9 {
                let outcome = self.r(0x2023e8a, 1);
                if outcome != 1 {
                    return Err(format!("battle outcome {outcome}").into());
                }
                if self.is_blind() {
                    self.note_victory();
                    println!("{} won trainer in {turns} turns", self.inputs.len());
                } else {
                    println!(
                        "{} won trainer {} in {turns} turns",
                        self.inputs.len(),
                        self.r(0x20386ae, 2)
                    );
                }
                return Ok(());
            }
            if self.is_blind() && self.blind_learning()? {
                continue;
            }
            self.skip();
            if !seen && self.inputs.len() - start > 3000 {
                return Err("no trainer battle started".into());
            }
        }
        Err(format!(
            "battle timeout: cb={:x} ctrl={:x} script={:x}",
            self.cb(),
            self.control(),
            self.r(0x2023d74, 4)
        )
        .into())
    }
}
