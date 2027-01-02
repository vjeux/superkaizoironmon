//! Use only medicine already picked up, never probe items at their map location.
//! Let the ordinary battle menu spend the action; do not count on a free heal.
use crate::{Result, play::Play};
const M: u32 = 0x2023be4;
fn return_key(i: usize) -> u16 {
    if i == 0 {
        256
    } else if i >= 101 && i % 2 == 1 {
        1
    } else {
        0
    }
}
#[test]
fn medicine_observation_does_not_change_buttons() {
    let mut expected = vec![256, 0];
    expected.extend([0; 99]);
    expected.extend([1, 0].repeat(100));
    assert_eq!(expected, (0..301).map(return_key).collect::<Vec<_>>());
}
/// Passive check: starting from a recorded item commitment, locate the lead
/// confirmation. Execute only existing masks, not an alternate menu path.
pub(crate) fn audit_return(game: &str, route: &str, from: usize) -> Result<()> {
    let keys = crate::tape::expand(&std::fs::read_to_string(route)?)?;
    let (mut c, _) = crate::start("./core.so", game)?;
    c.forward_only();
    let mut p = Play {
        c,
        inputs: Vec::new(),
        cart: vec![],
        straight: Some(crate::straight::Policy {
            blind: Some(Default::default()),
            ..Default::default()
        }),
    };
    let mut dialogue = crate::dialogue::Dialogue::default();
    for (i, &k) in keys.iter().enumerate() {
        if i >= from
            && i < from.saturating_add(800)
            && k == 256
            && p.cb() == 0x811ec19
            && p.r(0x203b0a9, 1) == 0
        {
            let recorded = keys.get(i..i + 301).ok_or("short tail")?;
            if !recorded.iter().copied().eq((0..301).map(return_key)) {
                return Err("not the recorded item tail".into());
            }
            let trainer = p.r(0x2022b4c, 4) & 8 != 0;
            for &mask in recorded {
                p.frames(mask, 1);
                p.observe_return(&mut dialogue, trainer)?;
            }
            println!(
                "checked unmodified medicine tail [{i},{}) trainer={trainer}",
                i + 301
            );
            return Ok(());
        }
        p.frames(k, 1);
        if i >= from && p.cb() == 0x8011115 {
            dialogue.line(&p.c)?;
        }
    }
    Err("lead medicine selection missing".into())
}
fn heal_value(i: u32) -> u32 {
    match i {
        13 | 44 => 20,
        19 | 20 => 999,
        21 => 200,
        22 | 26 | 30 => 50,
        27 => 60,
        28 => 80,
        29 => 100,
        31 => 200,
        _ => 0,
    }
}
fn cures(i: u32, status: u32) -> bool {
    match i {
        14 => status & 0x88 != 0,
        15 => status & 16 != 0,
        16 => status & 32 != 0,
        17 => status & 7 != 0,
        18 => status & 64 != 0,
        19 | 23 | 32 | 38 => status & 255 != 0,
        _ => false,
    }
}
pub(crate) fn choose(
    items: &[u32],
    max: u32,
    hp: u32,
    status: u32,
    expected: u32,
    bar: u32,
) -> Option<usize> {
    if hp == 0 || max == 0 || hp > max {
        return None;
    }
    let missing = max - hp;
    let urgent =
        hp * 100 <= max * 43 || hp <= expected + expected / 5 || status & 0x98 != 0 && hp * 2 < max;
    let compromised = status & 0x67 != 0 || status & 0x98 != 0 && bar >= 15;
    let mut best = None;
    for (j, &id) in items.iter().enumerate() {
        let size = heal_value(id);
        let real = size.min(missing);
        let fix = compromised && cures(id, status);
        let useful = urgent
            && real > 0
            && (real > expected || expected == 0 || real >= max / 2)
            && hp + real > expected;
        if !(useful || fix && hp + real > expected) {
            continue;
        }
        // Preserve a Full Restore for a status and HP emergency when a smaller
        // item covers the same job. Leave a turn to act after taking another hit.
        let score = (if fix { max * 2 } else { 0 }) + real;
        let key = (score, std::cmp::Reverse(size), std::cmp::Reverse(j));
        best = Some(best.map_or(key, |k| key.max(k)));
    }
    best.map(|(_, _, j)| j.0)
}
// FRLG removes the spent stack in place. The bag UI compacts the pocket
// when reopened. Never treat an empty slot as the end of the inventory.
fn compact(slots: impl IntoIterator<Item = u32>) -> Vec<u32> {
    slots.into_iter().filter(|&id| id != 0).collect()
}
#[test]
fn spent_middle_stack_does_not_hide_potion() {
    let bag = compact([192, 0, 13, 0]);
    assert_eq!(bag, [192, 13]);
    assert_eq!(choose(&bag, 45, 11, 0, 17, 30), Some(1));
}
pub(crate) fn audit_bag(game: &str, route: &str, from: usize) -> Result<()> {
    let keys = crate::tape::expand(&std::fs::read_to_string(route)?)?;
    let (mut c, _) = crate::start("./core.so", game)?;
    c.forward_only();
    let mut prev = Vec::new();
    for (i, k) in keys.into_iter().enumerate() {
        c.frame(k);
        if i + 1 < from {
            continue;
        }
        let sb = c.read(0x3005008, 4)?;
        if !(0x202552c..0x20255ac).contains(&sb) {
            continue;
        }
        let mut slots = Vec::new();
        for j in 0..42 {
            let a = sb + 0x310 + j * 4;
            assert!(crate::blind::permitted(a, 2, sb));
            slots.push(c.read(a, 2)?);
        }
        if slots != prev {
            let old: Vec<u32> = slots.iter().copied().take_while(|&id| id != 0).collect();
            println!(
                "{} original={old:?} compacted={:?}",
                i + 1,
                compact(slots.iter().copied())
            );
            prev = slots;
        }
    }
    Ok(())
}
// Passive end-of-tape diagnosis only. No action generator or game-state
// restore. Inventory includes only the three ordinary public bag lists.
pub(crate) fn audit_lock(game: &str, route: &str) -> Result<()> {
    let keys = crate::tape::expand(&std::fs::read_to_string(route)?)?;
    let (mut c, _) = crate::start("./core.so", game)?;
    c.forward_only();
    for key in &keys {
        c.frame(*key);
    }
    if c.read(0x30030f4, 4)? != 0x8011115 {
        return Err("not a battle endpoint".into());
    }
    let p = Play {
        c,
        inputs: keys,
        cart: vec![],
        straight: Some(crate::straight::Policy {
            blind: Some(Default::default()),
            ..Default::default()
        }),
    };
    if p.r(0x2022b4c, 4) & 8 != 0 {
        if p.control() != 0x802e44d || p.r(0x2024029, 1) != 1 || p.r(0x2023bce, 2) != 0 {
            return Err("not a solo lead trainer prompt".into());
        }
        println!("own lead ability ID {}", p.r(M + 32, 1));
    }
    println!(
        "frame={} map={} party={} HP={}/{} status={:02x} items={:?} medicine={:?} balls={:?}",
        p.inputs.len(),
        p.map(),
        p.r(0x2024029, 1),
        p.r(M + 40, 2),
        p.r(M + 44, 2),
        p.r(M + 76, 4) & 255,
        p.bag_contents(),
        p.medicine_actions(),
        p.ball_types()
    );
    Ok(())
}
impl Play {
    pub(crate) fn ball_types(&self) -> Vec<u32> {
        let ptr = self.sb() + 0x430;
        compact((0..13).map(|j| self.r(ptr + j * 4, 2)))
    }
    pub(crate) fn bag_contents(&self) -> Vec<u32> {
        let ptr = self.sb() + 0x310;
        compact((0..42).map(|j| self.r(ptr + j * 4, 2)))
    }
    pub(crate) fn sample(&mut self) -> Result<()> {
        if self.map() != 3019 {
            return Err("sample requires Route 1".into());
        }
        // Only the post-parcel route invokes this token. Oak has handed
        // the player the initial balls before the clerk is approached.
        if crate::coach::active() {
            self.blind_mut().route_balls = true;
        }
        self.walk("g7,28")?;
        for _ in 0..4 {
            let npc = (1..16)
                .find_map(|i| {
                    let a = 0x2036e38 + i * 36;
                    if self.r(a, 1) & 1 != 0 && self.r(a + 16, 2) == 13 {
                        let y = self.r(a + 18, 2).saturating_sub(7);
                        if (27..=29).contains(&y) {
                            return Some(y);
                        }
                    }
                    None
                })
                .ok_or("clerk not on screen")?;
            self.walk(&format!("g7,{npc}"))?;
            self.walk(&format!("t6,{npc}"))?;
            self.settle(false)?;
            if self.bag_contents().contains(&13) {
                println!("pickup\t{}\tRoute 1 sample", self.inputs.len());
                return Ok(());
            }
        }
        println!("clerk moved; continuing without sample");
        Ok(())
    }
    pub(crate) fn medicine(&mut self, dialogue: &mut crate::dialogue::Dialogue) -> Result<bool> {
        if self.blind_mut().lab {
            return Ok(false);
        }
        let hp = self.r(M + 40, 2);
        let max = self.r(M + 44, 2);
        let status = self.r(M + 76, 4) & 255;
        let seen = self.blind_mut().notes.previous;
        let prior = self.blind_mut().notes.incoming;
        let last = seen
            .filter(|(who, l, _, _, _)| {
                u32::from(*who) == self.r(M + 88, 2) && u32::from(*l) == self.r(M + 130, 1)
            })
            .map_or(0, |x| u32::from(x.4).saturating_sub(hp).max(prior));
        let items = self.bag_contents();
        let bar = self.bar()?;
        let basic = choose(&items, max, hp, status, last, bar);
        let j = if self.r(M + 42, 1) >= 15 && !basic.is_some_and(|j| cures(items[j], status)) {
            use crate::player::race::{Act, DEPLOY};
            if hp >= max {
                return Ok(false);
            }
            let Some((j, size)) = items
                .iter()
                .enumerate()
                .map(|(i, &item)| (i, heal_value(item)))
                .filter(|&(_, size)| size != 0)
                .max_by_key(|&(i, size)| {
                    (
                        size.min(max - hp),
                        std::cmp::Reverse(size),
                        std::cmp::Reverse(i),
                    )
                })
            else {
                return Ok(false);
            };
            let (view, chart) = self.visible()?;
            // Score on a copy. The actual observation advances only once.
            let mut notes = self.blind_mut().notes;
            if notes.race(&view, &chart, size, DEPLOY) != Some(Act::Heal) {
                return Ok(false);
            }
            self.blind_mut().notes = notes;
            j
        } else if let Some(j) = basic {
            j
        } else {
            return Ok(false);
        };
        self.spend_medicine(j, dialogue, true)
    }
    pub(crate) fn medicine_actions(&self) -> Vec<(usize, u32, u32)> {
        let status = self.r(M + 76, 4) & 255;
        self.bag_contents()
            .iter()
            .enumerate()
            .filter_map(|(j, &id)| {
                let value = heal_value(id);
                ((value > 0 && self.r(M + 40, 2) < self.r(M + 44, 2)) || cures(id, status))
                    .then_some((j, id, value))
            })
            .collect()
    }
    pub(crate) fn spend_medicine(
        &mut self,
        j: usize,
        dialogue: &mut crate::dialogue::Dialogue,
        trainer: bool,
    ) -> Result<bool> {
        let hp = self.r(M + 40, 2);
        let max = self.r(M + 44, 2);
        let status = self.r(M + 76, 4) & 255;
        let items = self.bag_contents();
        if !self.medicine_actions().iter().any(|x| x.0 == j)
            || (self.blind_mut().lab && !crate::coach::active())
        {
            return Err("not usable battle medicine".into());
        }
        println!(
            "medicine\t{}\titem={} hp={hp}/{max} status={status}",
            self.inputs.len(),
            items[j]
        );
        // This command cannot cause an attack or select a party member other
        // than the active lead. An X Speed is a separate no-target action.
        self.use_bag_row(j, items[j])?;
        self.frames(0, 135);
        if self.cb() != 0x811ec19 || self.r(0x203b0a9, 1) != 0 {
            return Err("expected party lead for medicine".into());
        }
        self.blind_mut().notes.previous = None;
        // Keep the exact same button sequence. The opponent can announce
        // a reply while the party menu is closing. Share the encounter's
        // decoder across that boundary, including its duplicate suppression.
        for i in 0..301 {
            self.frames(return_key(i), 1);
            self.observe_return(dialogue, trainer)?;
        }
        if self.cb() != 0x8011115 {
            return Err("could not return to battle after medicine".into());
        }
        Ok(true)
    }
    fn observe_return(
        &mut self,
        dialogue: &mut crate::dialogue::Dialogue,
        trainer: bool,
    ) -> Result<()> {
        if self.cb() != 0x8011115 {
            return Ok(());
        }
        if trainer {
            self.trainer_text(dialogue)?;
            if self.r(M + 40, 2) == 0 {
                return Err("lead fainted".into());
            }
        } else {
            self.watch_capture(dialogue)?;
        }
        Ok(())
    }
    fn use_bag_row(&mut self, j: usize, id: u32) -> Result<()> {
        self.cursor(0x2023ff8, 1)?;
        self.tap(256);
        self.frames(0, 100);
        if self.cb() != 0x8107f59 && self.control() == 0x802e44d {
            self.tap(256);
            self.frames(0, 100)
        }
        if self.cb() != 0x8107f59 {
            return Err(format!(
                "bag did not open, UI={:x} action={:x}",
                self.cb(),
                self.control()
            )
            .into());
        }
        self.open_item_row(j, id)?;
        self.tap(256);
        Ok(())
    }
    // Shared by battle medicine and field Repels. Leave the selection
    // menu open: each caller validates its own confirmation separately.
    pub(crate) fn open_item_row(&mut self, j: usize, id: u32) -> Result<()> {
        if self.cb() != 0x8107f59 {
            return Err("not in the bag".into());
        }
        for _ in 0..2 {
            if self.r(0x203ad02, 2) == 0 {
                break;
            }
            self.tap(64);
            self.frames(0, 40)
        }
        if self.r(0x203ad02, 2) != 0 {
            return Err("not in the items pocket".into());
        }
        let cursor = self.r(0x203ad04, 2) + self.r(0x203ad0a, 2);
        if cursor > 42 {
            return Err("bad bag cursor".into());
        }
        for _ in 0..cursor.abs_diff(j as u32) {
            self.tap(if cursor > j as u32 { 16 } else { 32 });
            self.frames(0, 9)
        }
        if self.r(0x203ad04, 2) + self.r(0x203ad0a, 2) != j as u32
            || self.r(self.sb() + 0x310 + 4 * j as u32, 2) != id
        {
            return Err("bag row changed before item use".into());
        }
        self.tap(256);
        self.frames(0, 34);
        Ok(())
    }
    // An opponent can still end its own encounter (e.g. Teleport). When
    // Block prevents escape and all balls failed, advance only with legal
    // in-battle items. No attacks, no PP-stalling against wilds, no retries.
    pub(crate) fn blocked_items(&mut self) -> Result<()> {
        if !crate::coach::active()
            || !self.blind_mut().permanent_block
            || self.blind_mut().rescue_throws != 5 + self.blind_mut().bought_balls
            || !self.ball_types().is_empty()
            || self.map() != 1000
            || self.r(0x2024029, 1) != 1
            || self.r(0x2022b4c, 4) & 8 != 0
            || self.r(self.sb() + 0xfe4, 1) != 0
        {
            return Err("not the locked pre-badge Forest encounter".into());
        }
        let mut text = crate::dialogue::Dialogue::default();
        for _ in 0..16 {
            if self.cb() != 0x8011115 || self.control() != 0x802e44d {
                return Err("blocked capture lost prompt".into());
            }
            self.watch_capture(&mut text)?;
            let hp = self.r(M + 40, 2);
            let max = self.r(M + 44, 2);
            let bag = self.bag_contents();
            let mut choices = self
                .medicine_actions()
                .into_iter()
                .filter(|x| x.2 > 0)
                .collect::<Vec<_>>();
            if let Some(j) = bag.iter().position(|&i| i == 77) {
                choices.push((j, 77, 0));
            }
            choices.sort_by_key(|&(_, _, h)| (std::cmp::Reverse(h.min(max - hp)), h));
            let Some(&(j, id, _)) = choices.first() else {
                return Err("technical lock: Block, no balls or usable recovery or X Speed, no wild fighting".into());
            };
            let mut prompt = format!(
                "wild blocked: HP {hp}/{max}; zero balls; only non-attacking items can advance a turn."
            );
            let mut opts = vec![];
            for &(k, item, h) in &choices {
                opts.push(format!("item{k}"));
                prompt.push_str(&format!("\nitem{k}: id={item} heal={h}"));
            }
            let action = crate::coach::safari_choice(
                self,
                &prompt,
                &opts,
                &format!("item{j}"),
                "No balls or escape. Use legal items to survive for a possible self-ending wild reply; X Speed itself cannot remove Block.",
            )?;
            if action != format!("item{j}") {
                return Err("unexpected item decision in Block".into());
            }
            if id == 77 {
                self.use_bag_row(j, id)?;
                self.frames(0, 38);
            } else {
                self.spend_medicine(j, &mut text, false)?;
            }
            for _ in 0..2100 {
                self.watch_capture(&mut text)?;
                if self.cb() == 0x80565c9 {
                    return Err("inspect wild exit after Block before continuing".into());
                }
                if self.cb() == 0x8011115 && self.control() == 0x802e44d {
                    break;
                }
                self.mash(1, 2);
            }
            if self.bag_contents() == bag {
                return Err("no item consumed under Block".into());
            }
        }
        Err("blocked item budget".into())
    }
}
#[test]
fn chooses_usable_medicine() {
    assert_eq!(choose(&[80, 13, 19], 44, 26, 0, 8, 48), None);
    assert_eq!(choose(&[80, 13, 19], 40, 20, 0, 19, 46), Some(1));
    assert_eq!(choose(&[13, 19], 60, 14, 64, 22, 35), Some(1));
    assert_eq!(choose(&[13], 80, 12, 0, 34, 42), None);
    assert_eq!(choose(&[18], 80, 80, 64, 5, 48), Some(0));
}
