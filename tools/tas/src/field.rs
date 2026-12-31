//! Deterministic field tasks. These routines advance one live game; every failed
//! capture consumes a real ball and every incorrect can is left in the tape.
use crate::{Result, play::Play};
impl Play {
    pub(crate) fn helper(&mut self) -> Result<()> {
        if self.map() != 3024 || self.r(0x2024029, 1) != 1 || self.pos() != (14, 29) {
            return Err("expect solo lead at Route 6 grass".into());
        }
        for _ in 0..1600 {
            if self.control() == 0x802e44d && self.r(0x2022b4c, 4) & 8 == 0 {
                break;
            }
            let (_, y) = self.pos();
            if self.cb() == 0x80565c9 && self.r(0x3000f9c, 1) == 0 {
                self.frames(
                    if y >= 33 {
                        16
                    } else if y <= 29 {
                        32
                    } else {
                        match self.r(0x2036e50, 1) & 15 {
                            2 => 16,
                            _ => 32,
                        }
                    },
                    1,
                )
            } else {
                self.mash(1, 2)
            }
        }
        for i in 0..5 {
            if self.control() != 0x802e44d
                || self.r(0x2022b4c, 4) & 8 != 0
                || self.r(0x2023c66, 1) > self.r(0x20242d8, 1) + 4
            {
                return Err("not an eligible wild encounter".into());
            }
            println!("helper\t{}\tball {}", self.inputs.len(), i + 1);
            self.cursor(0x2023ff8, 1)?;
            self.tap(256);
            self.frames(0, 89);
            if i == 0 {
                self.tap(128);
                self.frames(0, 35);
                self.tap(128);
                self.frames(0, 35)
            }
            self.tap(256);
            self.frames(0, 29);
            self.tap(256);
            for _ in 0..1800 {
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
        }
        Err("five starter balls spent".into())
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
