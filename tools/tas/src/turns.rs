//! Read-only turn commentary for seed 26281796. The opponent's selected move
//! is not necessarily executed. Observe damage directly at HP changes rather
//! than substituting the seed planner's damage estimate.
use crate::{Result, core::Core, rom::Rom};
use std::fmt::Write;

const LEAD: u32 = 0x02023be4;
const FOE: u32 = LEAD + 88;

struct Turn {
    row: String,
    selected: u32,
    reply: u32,
    last: [u32; 2],
    damage: [u32; 2],
    crit: bool,
    ended: bool,
}

pub struct Turns {
    turn: Option<Turn>,
    last_key: u16,
    pub text: String,
    pub count: usize,
    pub crits: usize,
}
impl Turns {
    pub fn new() -> Self {
        Self {turn:None,last_key:0,text:"frame\ttrainer\tlead\tlevel\thp\tfoe\tenemy_level\tenemy_hp\tenemy_ability\tchosen\tpp_before\tenemy_choice\thp_lost\tenemy_hp_lost\tcritical_observed\n".into(),count:0,crits:0}
    }
    fn finish_turn(&mut self, rom: &Rom) -> Result<()> {
        if let Some(t) = self.turn.take() {
            let choice = match t.reply {
                1..=354 => rom.attack(t.reply as usize)?.name,
                _ => "-".to_owned(),
            };
            writeln!(
                self.text,
                "{}\t{}\t{}\t{}\t{}",
                t.row,
                choice,
                t.damage[0],
                t.damage[1],
                u8::from(t.crit)
            )?;
            self.count += 1;
            self.crits += usize::from(t.crit);
        }
        Ok(())
    }
    pub fn tick(&mut self, c: &Core, rom: &Rom, frame: usize, keys: u16) -> Result<()> {
        let r = |a, n| c.read(a, n).expect("US 1.1 address");
        let confirm = keys & 256 != 0 && self.last_key & 256 == 0;
        self.last_key = keys;
        if r(0x030030f4, 4) != 0x08011115 {
            return self.finish_turn(rom);
        }
        let ctrl = r(0x03004fe0, 4);
        let decision = r(0x02023bc8, 1) & 1 != 0;
        if decision && matches!(ctrl, 0x802e44d | 0x80e7651) {
            self.finish_turn(rom)?
        }
        if confirm && decision && matches!(ctrl, 0x802ea25 | 0x80e799d) {
            self.finish_turn(rom)?;
            let slot = r(0x02023ffc, 1);
            if slot >= 4 {
                return Err("move cursor outside grid".into());
            }
            let selected = r(LEAD + 12 + slot * 2, 2);
            let trainer = if r(0x2022b4c, 4) & 8 != 0 {
                r(0x020386ae, 2).to_string()
            } else {
                "ghost".to_owned()
            };
            let lead = rom.species(r(LEAD, 2) as usize)?.name;
            let foe = rom.species(r(FOE, 2) as usize)?.name;
            let ability = rom.ability(r(FOE + 32, 1) as u8)?;
            let attack = rom.attack(selected as usize)?.name;
            let hp = [r(LEAD + 40, 2), r(FOE + 40, 2)];
            let row = format!(
                "{frame}\t{trainer}\t{lead}\t{}\t{}/{}\t{foe}\t{}\t{}\t{ability}\t{attack}\t{}",
                r(LEAD + 42, 1),
                hp[0],
                r(LEAD + 44, 2),
                r(FOE + 42, 1),
                hp[1],
                r(LEAD + 36 + slot, 1)
            );
            self.turn = Some(Turn {
                row,
                selected,
                reply: r(0x02023dc6, 2),
                last: hp,
                damage: [0; 2],
                crit: false,
                ended: false,
            });
        }
        if let Some(t) = &mut self.turn {
            if t.reply == 0 {
                t.reply = r(0x02023dc6, 2);
            }
            let now = [r(LEAD + 40, 2), r(FOE + 40, 2)];
            if now[0] == 0 {
                return Err(format!("lead fainted at frame {frame}").into());
            }
            t.damage[0] += t.last[0].saturating_sub(now[0]);
            if !t.ended && now[1] < t.last[1] {
                t.damage[1] += t.last[1] - now[1];
                if r(0x02023d6b, 1) == 0
                    && r(0x02023d6c, 1) == 1
                    && r(0x02023d4a, 2) == t.selected
                    && r(0x02023d71, 1) == 2
                {
                    t.crit = true;
                }
            }
            t.ended |= now[1] == 0;
            t.last = now;
        }
        Ok(())
    }
}
