//! Read-only BPRE adapter. Offsets are for unexpanded ZX 4.6.0 US FireRed.
//! IDs here are game *internal* IDs; they are not necessarily National Dex numbers.
use crate::Result;
use std::collections::BTreeSet;

pub const GYMS: [usize; 8] = [414, 415, 416, 417, 418, 420, 419, 350];
pub const LAB: usize = 327; // VAR_STARTER_MON=1: the rival takes the Bulbasaur slot
pub const LEAGUE: [usize; 5] = [410, 411, 412, 413, 439];
const GIFT: [usize; 8] = [39, 3, 34, 19, 6, 4, 38, 26];
const WILD: [u8; 12] = [3, 0x48, 4, 0x80, 9, 0xe0, 0, 0, 255, 255, 0, 0];
pub type Chart = [[u8; 18]; 18];
#[derive(Clone, Debug, Default)]
pub struct Species {
    pub id: usize,
    pub name: String,
    pub base: [u8; 6],
    pub types: [u8; 2],
    pub abilities: [u8; 2],
    pub catch: u8,
    pub evolves: bool,
}
impl Species {
    pub fn eligible(&self) -> bool {
        !matches!(self.id,144..=146|149..=151|243..=245|248..=251|366|397|400..=410)
            && self.base.iter().map(|&v| v as u32).sum::<u32>() < 599
    }
    pub fn choices(&self) -> BTreeSet<u8> {
        // More conservative than the rules: avoid power restrictions and Truant altogether.
        self.abilities
            .into_iter()
            .filter(|a| !matches!(a, 0 | 4 | 25 | 37 | 54 | 74 | 75))
            .collect()
    }
}
#[derive(Debug, Default, Clone)]
pub struct Move {
    pub id: usize,
    pub name: String,
    pub power: u8,
    pub kind: u8,
    pub accuracy: u8,
    pub pp: u8,
    pub priority: i8,
    pub contact: bool,
    pub tm: Option<usize>,
}
impl Move {
    pub fn usable(&self) -> bool {
        // Only model ordinary, immediately damaging attacks. No HMs, self-KOs, charge,
        // recharge, sleep gates, counters, multi-turn locks or hard-to-model variable power.
        self.usable_at(self.power)
    }
    pub fn usable_at(&self, power: u8) -> bool {
        power > 1
            && self.pp > 0
            && !matches!(
                self.id,
                13 | 15
                    | 19
                    | 37
                    | 57
                    | 63
                    | 68
                    | 70
                    | 76
                    | 91
                    | 117
                    | 120
                    | 127
                    | 130
                    | 138
                    | 143
                    | 148
                    | 153
                    | 165
                    | 173
                    | 175
                    | 179
                    | 200
                    | 205
                    | 216
                    | 218
                    | 222
                    | 237
                    | 243
                    | 248
                    | 249
                    | 252
                    | 253
                    | 264
                    | 274
                    | 283
                    | 291
                    | 301
                    | 307
                    | 308
                    | 315
                    | 329
                    | 338
                    | 340
                    | 353
            )
    }
}
#[derive(Debug, Clone)]
pub struct Foe {
    pub trainer: usize,
    pub species: Species,
    pub level: u32,
    pub iv: u32,
    pub moves: Vec<Move>,
    pub item: usize,
}
#[derive(Debug, Clone, Ord, PartialOrd, Eq, PartialEq)]
pub struct Slot {
    pub id: usize,
    pub level: u32,
    pub map: u8,
    pub slot: usize,
}
pub struct Rom<'a> {
    pub(crate) bytes: &'a [u8],
    delta: usize,
    pub chart: Chart,
}
impl<'a> Rom<'a> {
    pub fn open(bytes: &'a [u8]) -> Result<Self> {
        if bytes.len() != 1 << 24 || &bytes[0xac..0xb0] != b"BPRE" || bytes[0xbc] > 1 {
            return Err("expected 16 MiB US FireRed".into());
        }
        let delta = bytes[0xbc] as usize * 0x70;
        let mut chart = [[10; 18]; 18];
        let mut end = false;
        for t in bytes[0x24f050 + delta..].chunks_exact(3).take(256) {
            match t[0] {
                255 => {
                    end = true;
                    break;
                }
                254 => continue,
                _ => (),
            }
            if t[0] >= 18 || t[1] >= 18 || !matches!(t[2], 0 | 5 | 10 | 20) {
                return Err("malformed type chart".into());
            }
            chart[t[0] as usize][t[1] as usize] = t[2];
        }
        if !end || chart[0][7] != 0 || chart[13][2] != 20 {
            return Err("expected Gen III type chart including Ghost immunity".into());
        }
        Ok(Self {
            bytes,
            delta,
            chart,
        })
    }
    fn data(&self, offset: usize, len: usize) -> Result<&'a [u8]> {
        self.bytes
            .get(offset..offset + len)
            .ok_or_else(|| format!("bad ROM range {offset:x}+{len}").into())
    }
    fn word(&self, offset: usize) -> Result<usize> {
        Ok(u16::from_le_bytes(self.data(offset, 2)?.try_into()?) as usize)
    }
    fn ptr(&self, offset: usize) -> Result<usize> {
        let addr = u32::from_le_bytes(self.data(offset, 4)?.try_into()?);
        if !(0x08000000..0x09000000).contains(&addr) {
            return Err(format!("invalid pointer {addr:x} at {offset:x}").into());
        }
        Ok((addr - 0x08000000) as usize)
    }
    fn name(&self, table: usize, id: usize, len: usize) -> Result<String> {
        Ok(self
            .data(self.ptr(table)? + id * len, len)?
            .iter()
            .take_while(|&&b| b != 255)
            .map(|&b| match b {
                0 => ' ',
                0xa1..=0xaa => (b - 0xa1 + b'0') as char,
                0xbb..=0xd4 => (b - 0xbb + b'A') as char,
                0xd5..=0xee => (b - 0xd5 + b'a') as char,
                0xad => '.',
                0xae => '-',
                0xb4 => '\'',
                0xb5 => '♂',
                0xb6 => '♀',
                0xba => '/',
                _ => '?',
            })
            .collect())
    }
    pub fn ability(&self, id: u8) -> Result<String> {
        self.name(0x1c0, id as usize, 13)
    }
    /// Public base EXP on the verified, unrandomized reference only.
    pub(crate) fn exp_yield(&self, id: usize) -> Result<u8> {
        if !matches!(id,1..=251|277..=411) {
            return Err("unknown reference species".into());
        }
        Ok(self.data(self.ptr(0x1bc)? + id * 28, 28)?[9])
    }
    pub fn species(&self, id: usize) -> Result<Species> {
        if !matches!(id,1..=251|277..=411) {
            return Err(format!("unknown species {id}").into());
        }
        let r = self.data(self.ptr(0x1bc)? + id * 28, 28)?;
        if r[6] >= 18 || r[7] >= 18 || r[0..6].contains(&0) || r[22] > 77 || r[23] > 77 {
            return Err("bad species data".into());
        }
        Ok(Species {
            id,
            name: self.name(0x144, id, 11)?,
            base: r[..6].try_into()?,
            types: [r[6], r[7]],
            abilities: [r[22], r[23]],
            catch: r[8],
            evolves: self.word(0x259754 + self.delta + id * 40)? != 0,
        })
    }
    pub fn middle(&self) -> Result<Species> {
        let start = if self.delta == 0 { 0x169bb5 } else { 0x169c2d };
        let id = self.word(start + 461)?;
        if self.word(start + 520)? != id {
            return Err("inconsistent middle ball".into());
        }
        self.species(id)
    }
    pub fn attack(&self, id: usize) -> Result<Move> {
        if !(1..=354).contains(&id) {
            return Err(format!("unknown move {id}").into());
        }
        let m = self.data(self.ptr(0x1cc)? + id * 12, 12)?;
        if m[2] >= 18 || m[3] > 100 {
            return Err("invalid move record".into());
        }
        Ok(Move {
            id,
            name: self.name(0x148, id, 13)?,
            power: m[1],
            kind: m[2],
            accuracy: m[3],
            pp: m[4],
            priority: m[7] as i8,
            contact: m[8] & 1 != 0,
            tm: None,
        })
    }
    fn learn(&self, id: usize) -> Result<Vec<(u32, usize)>> {
        let table = self.ptr(0x25d7b4 + self.delta + id * 4)?;
        let mut out = vec![];
        for i in 0..128 {
            let pair = self.word(table + 2 * i)?;
            if pair == 65535 {
                return Ok(out);
            }
            let level = (pair >> 9) as u32;
            let m = pair & 511;
            if !(1..=100).contains(&level) || !(1..=354).contains(&m) {
                return Err("bad learnset".into());
            }
            out.push((level, m));
        }
        Err("unterminated learnset".into())
    }
    pub fn pool(&self, id: usize, arrival: u32, target: u32, gifts: usize) -> Result<Vec<Move>> {
        if arrival > target || gifts > 8 {
            return Err("invalid move window".into());
        }
        let list = self.learn(id)?;
        let mut ids = vec![];
        for &(lv, m) in &list {
            if lv <= arrival && !ids.contains(&m) {
                ids.push(m);
                if ids.len() > 4 {
                    ids.remove(0);
                }
            }
        }
        for &(lv, m) in &list {
            if lv > arrival && lv <= target && !ids.contains(&m) {
                ids.push(m)
            }
        }
        let mut out: Vec<_> = ids
            .into_iter()
            .map(|i| self.attack(i))
            .collect::<Result<_>>()?;
        for &tm in &GIFT[..gifts] {
            let compat = self.data(0x252bc8 + self.delta + id * 8, 8)?;
            if compat[(tm - 1) / 8] & (1 << ((tm - 1) % 8)) == 0 {
                continue;
            }
            let table = if self.delta == 0 { 0x45a5a4 } else { 0x45a604 };
            let mid = self.word(table + (tm - 1) * 2)?;
            if !out.iter().any(|m| m.id == mid) {
                let mut m = self.attack(mid)?;
                m.tm = Some(tm);
                out.push(m)
            }
        }
        Ok(out)
    }
    pub fn supplies(&self) -> Result<()> {
        if self.delta == 0 {
            return Err("supply locator needs US 1.1".into());
        }
        for row in include_str!("../../waypoints/maps.tsv").lines() {
            let (pair, name) = row.split_once('\t').ok_or("bad map manifest")?;
            let (bank, id) = pair.split_once('.').ok_or("bad map id")?;
            let offset = self
                .ptr(self.ptr(0x352718 + bank.parse::<usize>()? * 4)? + id.parse::<usize>()? * 4)?;
            if self.word(offset + 6)? == 0 {
                continue;
            }
            let events = self.ptr(offset + 4)?;
            let count = self.bytes[events] as usize;
            if count == 0 {
                continue;
            }
            let list = self.ptr(events + 4)?;
            for i in 0..count {
                let a = list + i * 24;
                if self.data(a, 24)?[1] != 92 {
                    continue;
                }
                let s = self.ptr(a + 16)?;
                let data = self.data(s, 12)?;
                if data[..3] != [0x1a, 0, 0x80] || data[5..8] != [0x1a, 1, 0x80] || data[10] != 9 {
                    continue;
                }
                let item = self.word(s + 3)?;
                if matches!(item,19..=21|34..=37|69|71|138|141) {
                    println!(
                        "{pair} {name} {},{} item={item} flag={:x}",
                        self.word(a + 4)?,
                        self.word(a + 6)?,
                        self.word(a + 20)?
                    )
                }
            }
        }
        Ok(())
    }
    pub fn team(&self, id: usize) -> Result<Vec<Foe>> {
        if !(1..=742).contains(&id) {
            return Err("invalid trainer".into());
        }
        let start = 0x23eac8 + self.delta + 40 * id;
        let row = self.data(start, 40)?;
        let size = row[32] as usize;
        if row[28] & 7 != 7 || row[0] > 3 || !(1..=6).contains(&size) {
            return Err(format!("trainer {id}: expected Smart AI and a valid team").into());
        }
        if (GYMS.contains(&id) || LEAGUE.contains(&id)) && size != 6 {
            return Err(format!("trainer {id}: expected six opponents, got {size}").into());
        }
        let items = row[0] & 2 != 0;
        let custom = row[0] & 1 != 0;
        let team = self.ptr(start + 36)?;
        let mut out = vec![];
        for i in 0..size {
            let a = team + i * if custom { 16 } else { 8 };
            let level = self.word(a + 2)? as u32;
            if !(1..=100).contains(&level) {
                return Err("bad trainer level".into());
            }
            let species = self.species(self.word(a + 4)?)?;
            let moves = if custom {
                let mut ms = vec![];
                for s in 0..4 {
                    let m = self.word(a + 6 + 2 * usize::from(items) + s * 2)?;
                    if m != 0 {
                        ms.push(self.attack(m)?)
                    }
                }
                ms
            } else {
                self.pool(species.id, level, level, 0)?
            };
            out.push(Foe {
                trainer: id,
                species,
                level,
                iv: (self.word(a)? as u32 & 255) * 31 / 255,
                moves,
                item: if items { self.word(a + 6)? } else { 0 },
            })
        }
        Ok(out)
    }
    pub fn safari(&self, lead: u32) -> Result<Vec<Slot>> {
        let p = self
            .bytes
            .windows(WILD.len())
            .position(|w| w == WILD)
            .ok_or("wild table locator not found")?;
        let table = self.ptr(p + 12)?;
        let mut found = BTreeSet::new();
        let mut out = vec![];
        for index in 0..1024 {
            let a = table + index * 20;
            let row = self.data(a, 20)?;
            if row[..2] == [255, 255] {
                if found.len() != 4 {
                    return Err("incomplete Safari table".into());
                }
                return Ok(out);
            }
            let map = row[1];
            if row[0] != 1 || !(63..=66).contains(&map) {
                continue;
            }
            if !found.insert(map) {
                return Err("duplicate Safari map".into());
            }
            let grass = self.ptr(a + 4)?;
            let list = self.ptr(grass + 4)?;
            for slot in 0..12 {
                let off = list + slot * 4;
                let levels = self.data(off, 2)?;
                let id = self.word(off + 2)?;
                if levels[0] == 0 || levels[1] > 100 || levels[1] < levels[0] {
                    return Err("bad encounter levels".into());
                }
                for level in levels[0] as u32..=(levels[1] as u32).min(lead + 4) {
                    out.push(Slot {
                        id,
                        level,
                        map,
                        slot,
                    })
                }
            }
        }
        Err("unterminated encounter table".into())
    }
}
