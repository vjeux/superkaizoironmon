//! Use only medicine already picked up, never probe items at their map location.
//! Let the ordinary battle menu spend the action; do not count on a free heal.
use crate::{Result, play::Play};
const M: u32 = 0x2023be4;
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
fn choose(items: &[u32], max: u32, hp: u32, status: u32, expected: u32, bar: u32) -> Option<usize> {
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
impl Play {
    pub(crate) fn bag_contents(&self) -> Vec<u32> {
        let ptr = self.sb() + 0x310;
        (0..42)
            .map(|j| self.r(ptr + j * 4, 2))
            .take_while(|&x| x != 0)
            .collect()
    }
    pub(crate) fn sample(&mut self) -> Result<()> {
        if self.map() != 3019 {
            return Err("sample requires Route 1".into());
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
    pub(crate) fn medicine(&mut self) -> Result<bool> {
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
        self.spend_medicine(j)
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
    pub(crate) fn spend_medicine(&mut self, j: usize) -> Result<bool> {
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
        self.tap(256);
        self.frames(0, 34);
        self.tap(256);
        self.frames(0, 135);
        if self.cb() != 0x811ec19 || self.r(0x203b0a9, 1) != 0 {
            return Err("expected party lead for medicine".into());
        }
        self.tap(256);
        self.frames(0, 99);
        self.mash(1, 200);
        if self.cb() != 0x8011115 {
            return Err("could not return to battle after medicine".into());
        }
        self.blind_mut().notes.previous = None;
        Ok(true)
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
