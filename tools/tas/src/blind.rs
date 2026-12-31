//! Player-information adapter. Only the emulator is handed a randomized ROM.
//! All map geometry and public species/move lookups use verified stock FireRed.
use crate::{
    Result, digest, new_file,
    play::Play,
    player::{self, Notes, View},
    rom::{Move, Rom},
    start,
    straight::Policy,
};
use std::fs;
/// Deny by default. Map/game UI synchronization is separate from strategy.
/// The only reads allowed from any opponent battler are species and level.
pub(crate) fn permitted(a: u32, n: usize, sb: u32) -> bool {
    if !(1..=4).contains(&n) {
        return false;
    }
    let end = a.saturating_add(n as u32 - 1);
    if matches!((a, n), (0x2023c3c, 2) | (0x2023c66, 1)) {
        return true;
    }
    if (0x202552c..0x20255ac).contains(&sb) && a >= sb {
        if n == 2 && (0x310..0x3b8).contains(&(a - sb)) && (a - sb - 0x310).is_multiple_of(4) {
            return true;
        }
        match (a - sb, n) {
            (0 | 2 | 0x1004, 2) | (4 | 5 | 0xfe4 | 0xee0 | 0xf2c, 1) => return true,
            _ => (),
        }
    }
    if matches!(
        (a, n),
        (0x203ad02 | 0x203ad04 | 0x203ad0a, 2) | (0x203b0a9, 1)
    ) {
        return true;
    }
    if a >= MY && end < MY + 88 {
        return matches!((a-MY,n),(0|2|4|6|8|10|12|14|16|18|40|44,2)|(25..=34|36..=39|42,1)|(76|80,4));
    }
    if (0x2031dfc..0x2036dfc).contains(&a) && end < 0x2036dfc && n == 2 {
        return true;
    }
    if (0x2036e38..0x2037078).contains(&a) {
        return matches!(((a - 0x2036e38) % 36, n), (0 | 24, 1) | (16 | 18, 2));
    }
    if (0x3005090..0x3005310).contains(&a) {
        return matches!(((a - 0x3005090) % 40, n), (0, 4) | (4, 1));
    }
    matches!(
        (a, n),
        (
            0x3005008
                | 0x30030f4
                | 0x3004fe0
                | 0x3005040
                | 0x3005044
                | 0x2036dfc
                | 0x2022b4c
                | 0x2023d74
                | 0x20242d4,
            4
        ) | (
            0x3000f9c
                | 0x2037abf
                | 0x2037078
                | 0x203707b
                | 0x2024029
                | 0x2023bc8
                | 0x2023bcc
                | 0x2023ff8
                | 0x2023ffc
                | 0x2023e8a
                | 0x203b16d
                | 0x20242d8,
            1
        ) | (
            0x2023bce | 0x20242da | 0x20242dc | 0x2024022 | 0x2023e10 | 0x2023d98,
            2
        )
    )
}
#[test]
fn denies_hidden_state() {
    let saved = 0x2025530;
    for a in [
        0x3005000,
        0x2023dc6,
        0x2023c64,
        0x2023c68,
        0x2023c5c,
        0x2023c48,
        0x2023c3e,
        0x202402c,
        0x2024284,
        0x2023ff4,
        0x2023fe8,
        0x20386ae,
        saved + 0x1000,
        saved + 0x1002,
    ] {
        for n in [1, 2, 4] {
            assert!(!permitted(a, n, saved), "{a:x}");
        }
    }
    assert!(permitted(MY + 88, 2, saved));
    assert!(permitted(MY + 130, 1, saved));
    assert!(!permitted(MY + 88, 4, saved));
}
const STOCK: &str = "729041b940afe031302d630fdbe57c0c145f3f7b6d9b8eca5e98678d0ca4d059";
const MY: u32 = 0x2023be4;
const INTRO: &str = include_str!("../../../routes/blind/intro.inputs");
const ROAD: &str = include_str!("../../../routes/blind/brock.inputs");
#[derive(Default, Clone)]
pub struct Blind {
    pub notes: Notes,
    pub lab: bool,
    pub slot: Option<usize>,
    pub retired: bool,
    pub pp_low: bool,
    pub wins: usize,
}
impl Play {
    pub(crate) fn is_blind(&self) -> bool {
        self.straight.as_ref().is_some_and(|p| p.blind.is_some())
    }
    pub(crate) fn blind_mut(&mut self) -> &mut Blind {
        self.straight.as_mut().unwrap().blind.as_mut().unwrap()
    }
    fn fixed(&mut self, path: &str) -> Result<()> {
        for line in path.lines() {
            for t in line.split('#').next().unwrap().split_whitespace() {
                if t == "retire" {
                    if self.blind_mut().retired {
                        return Err("retired after lab".into());
                    }
                    continue;
                }
                if t.starts_with([char::from(64), '?'])
                    || ["think", "var:", "flag:", "learn", "clip:", "hunt:", "tune:"]
                        .iter()
                        .any(|s| t.starts_with(s))
                {
                    return Err("private command in fixed route".into());
                }
                self.token(t).map_err(|e| format!("{t}: {e}"))?;
            }
        }
        Ok(())
    }
    fn starter_blind(&mut self, order: &str) -> Result<()> {
        for ball in order.bytes() {
            let x = 8 + u32::from(ball - b'1');
            self.walk(&format!("g{x},5"))?;
            self.walk(&format!("t{x},4"))?;
            self.frames(0, 65);
            // The name and sprite of this ball are now on screen. No other ball read.
            let id = self.r(self.sb() + 0x1004, 2) as usize;
            let mon = Rom::open(&self.cart)?.species(id)?;
            println!("preview\t{}\t{}\t{}", self.inputs.len(), x - 7, mon.name);
            if !mon.eligible() {
                self.mash(1, 150);
                continue;
            }
            self.mash(256, 105);
            self.mash(1, 600);
            if self.r(0x2024029, 1) != 1 {
                return Err("lab choice UI".into());
            }
            self.walk("g6,7")?;
            self.frames(32, 22);
            self.battle(0)?;
            self.blind_mut().lab = false;
            return Ok(());
        }
        Err("all three starters banned".into())
    }
    fn my_set(&self, r: &Rom) -> Result<[Move; 4]> {
        let mut moves = std::array::from_fn(|_| Move::default());
        for (j, m) in moves.iter_mut().enumerate() {
            let id = self.r(MY + 12 + 2 * j as u32, 2);
            if id != 0 {
                *m = r.attack(id as usize)?
            }
        }
        Ok(moves)
    }
    /// The foe bar is 48 colored columns in the singles HUD. Never read the
    /// opponent's HP/max HP, even to round it for presentation.
    pub(crate) fn bar(&self) -> Result<u32> {
        let mut bytes = Vec::new();
        self.c.pixels(&mut bytes)?;
        let fmt = self.c.video_format()?;
        let mut count = 0;
        for x in 52..100 {
            let k = 34 * 240 + x;
            let (red, green, blue) = if fmt == "bgr0" {
                (
                    bytes[4 * k + 2] as i32,
                    bytes[4 * k + 1] as i32,
                    bytes[4 * k] as i32,
                )
            } else {
                let col = u16::from_le_bytes([bytes[2 * k], bytes[2 * k + 1]]) as i32;
                let bits = if fmt == "rgb565le" { 6 } else { 5 };
                (
                    ((col >> (bits + 5)) & 31) * 8,
                    ((col >> 5) & ((1 << bits) - 1)) << (8 - bits),
                    (col & 31) * 8,
                )
            };
            if green - red > 30 || red - blue > 55 || red - green > 45 {
                count += 1
            } else {
                break;
            }
        }
        Ok(if count == 0 { 48 } else { count })
    }
    pub(crate) fn play_visible(&mut self) -> Result<()> {
        let lab = self.blind_mut().lab;
        let r = Rom::open(&self.cart)?;
        let mine = self.observed(0);
        if !lab && matches!(mine.ability, 4 | 53 | 75) {
            return Err("retired: restricted ability or Pickup".into());
        }
        let hp = self.r(MY + 40, 2);
        let moves = self.my_set(&r)?;
        let pp = std::array::from_fn(|i| self.r(MY + 36 + i as u32, 1));
        let pixels = self.bar()?;
        let foe = r.species(self.r(MY + 88, 2) as usize)?;
        let level = self.r(MY + 88 + 42, 1);
        let v = View {
            mine,
            hp,
            moves,
            pp,
            foe,
            level,
            pixels,
            lab,
            disabled: self.r(0x2023e10, 2) as usize,
            last_forbidden: if self.r(MY + 80, 4) & 0x80000000 != 0 {
                self.r(0x2023d98, 2) as usize
            } else {
                0
            },
            long_window: matches!(self.map(), 1001..=1199 | 6002 | 7005 | 9006 | 10016),
        };
        let chart = r.chart;
        let name = r.species(self.r(MY, 2) as usize)?.name;
        let pick = self.blind_mut().notes.decide(&v, &chart).ok_or_else(|| {
            format!(
                "no permitted modeled move: {:?}",
                v.moves
                    .iter()
                    .zip(v.pp)
                    .map(|(m, n)| (&m.name, n))
                    .collect::<Vec<_>>()
            )
        })?;
        let m = &v.moves[pick];
        println!(
            "choice\t{}\t{} L{} {}/{} vs {} L{level} bar={pixels}/48 {} pp={}",
            self.inputs.len(),
            name,
            mine.level,
            hp,
            mine.stats[0],
            v.foe.name,
            m.name,
            pp[pick]
        );
        let b = self.blind_mut();
        b.pp_low |= pp[pick] <= 3;
        if lab {
            b.retired = matches!(mine.ability, 4 | 25 | 37 | 54 | 74 | 75)
                || mine.stats[1].max(mine.stats[4]) < 13
                || mine.stats[3] < 10
                || mine.stats[0] < 19
                || !v
                    .moves
                    .iter()
                    .any(|m| m.usable() && m.power >= 55 && m.accuracy >= 75)
        }
        self.cursor(0x2023ffc, pick as u32)?;
        self.tap(256);
        Ok(())
    }
    pub(crate) fn blind_learning(&mut self) -> Result<bool> {
        if self.cb() == 0x08137f61 && self.blind_mut().slot.is_some() {
            let wanted = self.blind_mut().slot.unwrap();
            let pos = self.r(0x203b16d, 1) as usize;
            self.tap(if pos == wanted {
                256
            } else if pos < wanted {
                32
            } else {
                16
            });
            return Ok(true);
        }
        if self.cb() != 0x8011115 {
            return Ok(false);
        }
        let q = self.r(0x2023d74, 4);
        if q != 0x081d8a9c {
            if q != 0x081d8aab {
                self.blind_mut().slot = None
            }
            return Ok(false);
        }
        let id = self.r(0x2024022, 2) as usize;
        let r = Rom::open(&self.cart)?;
        let set = self.my_set(&r)?;
        let new = r.attack(id)?;
        let choice = player::learn(self.actor(0), &set, &new, &r.chart);
        if choice.is_some() && self.blind_mut().slot.is_none() {
            println!("offer\t{}\t{} slot={choice:?}", self.inputs.len(), new.name)
        }
        self.blind_mut().slot = choice;
        self.tap(if choice.is_some() { 256 } else { 1 });
        Ok(true)
    }
    pub(crate) fn note_victory(&mut self) {
        let b = self.blind_mut();
        b.wins += 1;
        b.notes = Notes::default();
        b.slot = None;
    }
    pub(crate) fn note_heal(&mut self) {
        if self.is_blind() {
            self.blind_mut().pp_low = false;
        }
    }
    pub(crate) fn low(&self) -> bool {
        if let Some(b) = self.straight.as_ref().and_then(|p| p.blind.as_ref()) {
            return b.pp_low;
        }
        self.r(0x2023c08, 1).min(self.r(0x2023c09, 1)) < 2
    }
}
pub fn finish_lab(clean: &str, game: &str, old: &str, out: &str) -> Result<()> {
    let result = fs::read_to_string(format!("{old}.result"))?;
    if !result.ends_with("wins=0 status=no modeled legal move")
        && !result.ends_with("wins=0 status=too many turns")
    {
        return Err("only an unfinished lab menu can be continued".into());
    }
    let inputs = crate::tape::expand(&fs::read_to_string(format!("{old}.route"))?)?;
    if !result.starts_with(&format!("frames={} ", inputs.len())) {
        return Err("wrong prefix length".into());
    }
    let cart = fs::read(clean)?;
    if digest(&cart) != STOCK {
        return Err("not stock".into());
    }
    new_file(format!("{out}.start"), b"finish unfinished lab only")?;
    let (mut c, _) = start("./core.so", game)?;
    c.forward_only();
    let mut prior_dialogue = crate::dialogue::Dialogue::default();
    let mut prior_notes = Notes::default();
    for &k in &inputs {
        c.frame(k);
        if c.read(0x30030f4, 4)? == 0x8011115
            && let Some(line) = prior_dialogue.line(&c)?
        {
            prior_notes.record(line);
        }
    }
    let mut p = Play {
        c,
        inputs,
        cart,
        straight: Some(Policy {
            blind: Some(Blind {
                lab: true,
                notes: prior_notes,
                ..Blind::default()
            }),
            ..Policy::default()
        }),
    };
    if p.map() != 4003 || !matches!(p.control(), 0x802ea25 | 0x80e799d) || p.r(MY + 40, 2) == 0 {
        return Err("not an unfinished, live lab choice".into());
    }
    println!(
        "immutable prefix {} frames; continuing on open Fight menu",
        p.inputs.len()
    );
    let status = match p.battle(0) {
        Ok(()) => "retire after lab".to_string(),
        Err(e) => e.to_string(),
    };
    new_file(
        format!("{out}.route"),
        crate::tape::encode(&p.inputs).as_bytes(),
    )?;
    println!("frames={} status={status}", p.inputs.len());
    Ok(())
}
pub fn run(clean: &str, game: &str, order: &str, out: &str) -> Result<()> {
    if !matches!(order, "123" | "132" | "213" | "231" | "312" | "321") {
        return Err("expected a precommitted ball order".into());
    }
    if std::env::var_os("SKIM_RUN").is_some() {
        return Err("fixed movement required".into());
    }
    let cart = fs::read(clean)?;
    if digest(&cart) != STOCK {
        return Err("public reference must be clean 1.1".into());
    }
    new_file(format!("{out}.start"), order.as_bytes())?;
    let (mut c, _) = start("./core.so", game)?;
    c.forward_only();
    let mut p = Play {
        c,
        inputs: vec![],
        cart,
        straight: Some(Policy {
            blind: Some(Blind {
                lab: true,
                ..Blind::default()
            }),
            ..Policy::default()
        }),
    };
    let res = (|| -> Result<()> {
        p.fixed(INTRO)?;
        p.starter_blind(order)?;
        p.fixed(ROAD)?;
        println!("badge\tBrock\t{}", p.inputs.len());
        p.fixed(include_str!("../../../routes/blind/ship.inputs"))?;
        println!("stage\tAnne\t{}", p.inputs.len());
        p.fixed(include_str!("../../../routes/blind/erika.inputs"))?;
        println!("stage\tErika\t{}", p.inputs.len());
        Ok(())
    })();
    let wins = p.blind_mut().wins;
    let status = match res {
        Ok(()) => "stage complete".to_string(),
        Err(e) => e.to_string(),
    };
    let line = format!("frames={} wins={wins} status={status}", p.inputs.len());
    println!("{line}");
    new_file(
        format!("{out}.route"),
        crate::tape::encode(&p.inputs).as_bytes(),
    )?;
    new_file(format!("{out}.result"), line.as_bytes())?;
    Ok(())
}
