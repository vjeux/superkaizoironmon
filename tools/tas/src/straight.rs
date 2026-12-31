//! Online controller. Exactly one move selection, before any frames on that move.
//! Inputs never depend on emulated future states, RNG memory, turn order rolls or enemy intentions.
use crate::{Result, play::Play, rom::Rom, scout::Actor};
const MON: u32 = 0x2023be4;
#[derive(Clone, Default)]
pub struct Policy {
    pub learn: Vec<(u32, u32)>,
    pub blind: Option<crate::blind::Blind>,
    pub planning: bool,
    pub turns: usize,
}
fn adjust(x: u32, stage: u32) -> u32 {
    let s = stage.clamp(0, 12);
    if s >= 6 {
        x * (2 + s - 6) / 2
    } else {
        x * 2 / (2 + 6 - s)
    }
}
impl Play {
    pub(crate) fn plan_learn(&mut self) -> Result<()> {
        let cart = Rom::open(&self.cart)?;
        let lead = cart.middle()?;
        let known = cart.pool(lead.id, 5, 5, 0)?;
        let list = cart.pool(lead.id, 5, 58, 0)?;
        let value = |m: &crate::rom::Move| -> u32 {
            if !m.usable()
                || matches!(
                    m.id,
                    36 | 38 | 66 | 80 | 99 | 206 | 251 | 255 | 265 | 276 | 311 | 344 | 354
                )
            {
                return 0;
            }
            let off = lead.base[if m.kind <= 8 { 1 } else { 4 }];
            let acc = if m.accuracy == 0 { 100 } else { m.accuracy };
            let mut v = off as u32 * u32::from(acc).pow(2) * u32::from(m.power) / 10000;
            if lead.types.contains(&m.kind) {
                v = v * 3 / 2
            }
            if known
                .iter()
                .skip(1)
                .any(|o| o.kind == m.kind && o.power >= m.power && o.usable())
            {
                v /= 3
            }
            v
        };
        let mut current = value(&known[0]);
        for m in list.iter().skip(4) {
            let v = value(m);
            if v > current.max(3200) {
                current = v;
                self.straight
                    .as_mut()
                    .unwrap()
                    .learn
                    .push((lead.id as u32, m.id as u32));
                println!("plan {} learn {} over slot one", lead.name, m.name)
            }
        }
        Ok(())
    }
    pub(crate) fn observed(&self, i: u32) -> Actor {
        let mut a = self.actor(i);
        let badges = if i == 0 {
            self.r(self.sb() + 0xfe4, 1)
        } else {
            0
        };
        for (j, stat) in a.stats.iter_mut().enumerate().skip(1) {
            let stage = self.r(MON + i * 88 + 24 + j as u32, 1);
            *stat = adjust(*stat, stage);
            if badges & [0, 1, 16, 4, 64, 64][j] != 0 {
                *stat = *stat * 11 / 10
            }
        }
        let status = self.r(MON + i * 88 + 76, 4);
        if status & 16 != 0 && a.ability != 62 {
            a.stats[1] /= 2
        }
        if status & 64 != 0 {
            a.stats[3] /= 4
        }
        a
    }
    pub(crate) fn choose(&mut self) -> Result<()> {
        let r = Rom::open(&self.cart)?;
        let a = self.observed(0);
        let e = self.observed(1);
        let hp = self.r(MON + 40, 2);
        let foe_hp = self.r(MON + 128, 2);
        let trainer = self.r(0x20386ae, 2);
        let mut options = Vec::new();
        for slot in 0..4 {
            let mid = self.r(MON + 12 + slot * 2, 2) as usize;
            let pp = self.r(MON + 36 + slot, 1);
            if pp == 0 || mid == 0 {
                continue;
            }
            let mut m = r.attack(mid)?;
            if (!m.usable() && mid != 216)
                || matches!(
                    mid,
                    36 | 38 | 66 | 80 | 99 | 206 | 251 | 255 | 265 | 276 | 311 | 344 | 354
                )
                || a.ability == 55 && m.kind <= 8 && m.accuracy != 0 && m.accuracy <= 75
                || matches!(a.ability, 37 | 74) && m.kind <= 8
            {
                continue;
            }
            m.power = match mid {
                216 => (self.r(MON + 43, 1) * 2 / 5).max(1) as u8,
                284 | 323 => (150 * hp / a.stats[0].max(1)).max(1) as u8,
                24 | 41 | 155 | 3 | 4 | 31 | 42 | 131 | 140 | 154 | 198 | 292 | 331 | 333 | 350 => {
                    m.power.saturating_mul(2)
                }
                67 => 50,
                _ => m.power,
            };
            let low = a.hit(&m, &e, &r.chart, false);
            if low == 0 {
                continue;
            }
            let mut hit = match m.accuracy {
                0 => 100,
                n => n as u32,
            };
            if a.ability == 14 {
                hit = (hit * 13 / 10).min(100)
            }
            if a.ability == 55 && m.kind <= 8 && m.accuracy != 0 {
                hit = hit * 4 / 5
            }
            let contact = m.contact && matches!(e.ability, 9 | 24 | 27 | 38 | 49 | 56);
            let guaranteed = low >= foe_hp;
            let fast = m.priority > 0 && a.stats[3] <= e.stats[3];
            let drain = matches!(mid, 71 | 72 | 141 | 202) && e.ability != 64;
            let score = hit as i64
                * ((low.min(foe_hp) * 1000 / foe_hp.max(1)) as i64
                    + if guaranteed { 50 } else { 0 })
                + if guaranteed && fast { 18000 } else { 0 }
                + if drain && hp < a.stats[0] { 12500 } else { 0 }
                - if contact { 12500 } else { 0 }
                + i64::from(pp.min(25)) * 140
                + if m.accuracy == 0 { 800 } else { 0 }
                + if !m.contact { 350 } else { 0 };
            options.push((score, low, slot, mid, m.name, pp));
        }
        options.sort_by_key(|v| (v.0, std::cmp::Reverse(v.2)));
        let (score, low, slot, mid, name, pp) = options.pop().ok_or("no legal attack remaining")?;
        let who = self.r(MON, 2);
        let foe = self.r(MON + 88, 2);
        println!(
            "turn\t{}\t{trainer}\t{who} L{} {hp}/{} vs {foe} L{} {foe_hp} ab={} use #{mid} {name} pp={pp} low={low} score={score}",
            self.inputs.len(),
            a.level,
            a.stats[0],
            e.level,
            e.ability
        );
        self.straight.as_mut().unwrap().turns += 1;
        self.cursor(0x2023ffc, slot)?;
        self.tap(256);
        Ok(())
    }
}
#[test]
fn stages() {
    assert_eq!(adjust(60, 4), 30);
    assert_eq!(adjust(60, 6), 60);
    assert_eq!(adjust(60, 7), 90);
}
