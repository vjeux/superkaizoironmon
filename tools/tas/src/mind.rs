//! Single-battle AI forecast. Interpret trainer programs directly from the
//! player's patched BPRE 1.1 cartridge. No links to the emulator, no access to
//! commands it has queued. Samples are a fixed, reproducible integration grid,
//! not an attempt to synchronize to the cartridge's random stream.
use crate::{
    Result,
    rom::{Foe, Move, Rom},
    scout::Actor,
};
const TRAINER: usize = 0x23eb38;
const TABLE: usize = 0x1d9c64;
fn word(b: &[u8], p: usize) -> u32 {
    u32::from_le_bytes(b[p..p + 4].try_into().unwrap())
}
fn ptr(b: &[u8], p: usize) -> Result<usize> {
    let x = word(b, p);
    if !(0x08000000..0x08fffff0).contains(&x) {
        return Err(format!("bad AI pointer {x:x} @ {p:x}").into());
    }
    Ok((x - 0x08000000) as usize)
}
pub fn flags(r: &Rom, id: usize) -> u32 {
    word(r.bytes, TRAINER + 40 * id + 28)
}
pub fn bag(r: &Rom, id: usize) -> [u16; 4] {
    std::array::from_fn(|i| {
        let a = TRAINER + 40 * id + 16 + i * 2;
        u16::from_le_bytes([r.bytes[a], r.bytes[a + 1]])
    })
}
fn sum(b: &[u8]) -> u32 {
    b.iter()
        .take_while(|&&x| x != 255)
        .map(|&x| u32::from(x))
        .sum()
}
/// Name bytes are accumulated across the party, not reset for each slot.
pub fn squad(r: &Rom, id: usize) -> Result<Vec<(Foe, Actor)>> {
    if r.bytes[0xbc] != 1 {
        return Err("trainer model requires BPRE 1.1".into());
    }
    let a = TRAINER + id * 40;
    let low = if r.bytes[a + 24] == 1 {
        128
    } else if r.bytes[a + 2] & 128 != 0 {
        120
    } else {
        136
    };
    let names = ptr(r.bytes, 0x144)?;
    let mut acc = 0;
    let mut v = vec![];
    for f in r.team(id)? {
        let p = names + 11 * f.species.id;
        acc += sum(&r.bytes[a + 4..a + 16]) + sum(&r.bytes[p..p + 11]);
        let nature = ((acc * 256 + low) % 25) as usize;
        let mut e = Actor::new(&f.species, f.level, f.iv, f.species.abilities[0]);
        if nature / 5 != nature % 5 {
            let boost = nature / 5 + 1;
            let drop = nature % 5 + 1;
            e.stats[boost] = e.stats[boost] * 110 / 100;
            e.stats[drop] = e.stats[drop] * 90 / 100;
        }
        v.push((f, e));
    }
    Ok(v)
}
pub fn exp(r: &Rom, foe: &Foe) -> u32 {
    let base = r.bytes[0x2547f4 + 28 * foe.species.id + 9] as u32;
    (base * foe.level / 7).max(1) * 3 / 2
}
pub fn threshold(r: &Rom, id: usize, level: u32) -> u32 {
    let curve = r.bytes[0x2547f4 + 28 * id + 19] as usize;
    word(r.bytes, 0x253b54 + 4 * (curve * 101 + level as usize))
}
fn metadata(b: &[u8], id: usize, n: usize) -> u32 {
    u32::from(b[0x250c74 + 12 * if id <= 354 { id } else { 0 } + n])
}
fn effect(b: &[u8], m: usize) -> u32 {
    metadata(b, m, 0)
}
// Scores exclude the following effects from the 'most powerful' comparison,
// but not necessarily from the separate KO test.
fn ordinary(b: &[u8], m: &Move) -> bool {
    m.power > 1
        && !matches!(
            effect(b, m.id),
            7 | 8 | 39 | 75 | 80 | 145 | 151 | 161 | 170 | 182 | 190 | 204
        )
}
#[derive(Clone, Copy)]
pub struct Info {
    pub mon: Actor,
    pub hp: u32,
    pub stages: [u32; 8],
    pub status: [u32; 4],
    pub last: usize,
    pub seen: [usize; 4],
    pub disabled: [usize; 2],
    pub first: u32,
    pub taunt: u32,
    pub reserves: u32,
    pub hold: u32,
    pub gender: u32,
    pub stock: u32,
    pub protect: u32,
    pub possibilities: [u8; 2],
}
impl Info {
    pub fn fresh(mon: Actor) -> Self {
        Self {
            mon,
            hp: mon.stats[0],
            stages: [6; 8],
            status: [0; 4],
            last: 0,
            seen: [0; 4],
            disabled: [0; 2],
            first: 1,
            taunt: 0,
            reserves: 0,
            hold: 0,
            gender: 255,
            stock: 0,
            protect: 0,
            possibilities: [mon.ability, 0],
        }
    }
}
pub struct Context<'a> {
    pub side: [Info; 2],
    pub moves: &'a [Move],
    pub pp: [u32; 4],
    pub ai: u32,
    pub turn: u32,
    pub weather: u32,
}
// An independent quadrature point. A given slot gets the same simulated
// damage throughout all script passes for this scenario. Byte tests and
// unknown ability guesses get independent coordinates.
struct Grid(u64);
impl Grid {
    fn byte(&mut self) -> u32 {
        self.0 = self
            .0
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        (self.0 >> 56) as u32
    }
}
fn cmp(op: u8, a: u32, b: u32) -> bool {
    match op {
        0 => a < b,
        1 => a > b,
        2 => a == b,
        _ => a != b,
    }
}
fn eff(r: &Rom, m: &Move, e: Actor, t: Actor) -> u32 {
    let mut d = 40;
    if m.id != 165 && e.types.contains(&m.kind) {
        d = 60
    }
    for (i, ty) in t.types.iter().enumerate() {
        if i == 1 && t.types[0] == t.types[1] {
            break;
        }
        d = d * r.chart[m.kind as usize][*ty as usize] as u32 / 10;
    }
    if (t.ability == 26 && m.kind == 4) || (t.ability == 25 && d <= 60 && m.power != 0) {
        return 0;
    }
    match d {
        120 => 80,
        240 => 160,
        30 => 20,
        15 => 10,
        _ => d,
    }
}
struct Trial<'a> {
    ctx: &'a Context<'a>,
    eff: [u32; 4],
    power: [u32; 4],
    damage: [u32; 4],
    grid: Grid,
}
impl Trial<'_> {
    fn execute(&mut self, b: &[u8], slot: usize, script: usize, score: &mut i32) -> Result<()> {
        let c = self.ctx;
        let [p, e] = c.side;
        let m = &c.moves[slot];
        let mut pc = ptr(b, TABLE + script * 4)?;
        let mut stack = vec![];
        let mut reg = 0u32;
        for _ in 0..1024 {
            let a = pc;
            let op = b[a];
            let v = u32::from(b[a + 1]);
            let w = u32::from(b[a + 2]);
            let s = if v == 1 { e } else { p };
            let mut jump = None;
            pc += 1;
            match op {
                0..=3 => jump = Some((2, cmp(op, self.grid.byte(), v))),
                4 => {
                    *score = (*score + i32::from(b[a + 1] as i8)).max(0);
                    pc += 1;
                }
                5..=8 => jump = Some((3, cmp(op - 5, s.hp * 100 / s.mon.stats[0].max(1), w))),
                9..=16 => {
                    jump = Some((
                        6,
                        (s.status[((op - 9) / 2) as usize] & word(b, a + 2) != 0) == (op % 2 == 1),
                    ))
                }
                0x11..=0x14 | 0x26 | 0x27 => {
                    jump = Some((
                        2,
                        cmp(if op < 0x20 { op - 0x11 } else { op - 0x24 }, reg, v),
                    ))
                }
                0x15..=0x18 => jump = Some((5, cmp(op - 0x15, reg, u32::from(b[ptr(b, a + 1)?])))),
                0x19 | 0x1a => jump = Some((3, (m.id == (v + w * 256) as usize) == (op == 0x19))),
                0x1b..=0x1e => {
                    let mut at = ptr(b, a + 1)?;
                    let mut yes = false;
                    for _ in 0..1024 {
                        let x = b[at] as u32;
                        at += 1;
                        let y = if op >= 0x1d {
                            at += 1;
                            b[at - 1] as u32
                        } else {
                            0
                        };
                        let id = x + y * 256;
                        if id == if op >= 0x1d { 65535 } else { 255 } {
                            break;
                        }
                        if id == reg {
                            yes = true;
                            break;
                        }
                    }
                    jump = Some((5, yes == (op % 2 == 1)))
                }
                0x1f | 0x20 => {
                    jump = Some((1, c.moves.iter().any(|m| m.power != 0) == (op == 0x1f)))
                }
                0x21 => reg = c.turn,
                0x22 => {
                    reg = match v {
                        0..=3 => c.side[v as usize % 2].mon.types[v as usize / 2] as u32,
                        _ => m.kind as u32,
                    };
                    pc += 1;
                }
                0x23 => reg = m.power as u32,
                0x24 => reg = self.power[slot],
                0x25 => {
                    reg = s.last as u32;
                    pc += 1;
                }
                0x28 | 0x29 => {
                    let t = match e.mon.stats[3].cmp(&p.mon.stats[3]) {
                        std::cmp::Ordering::Less => 1,
                        std::cmp::Ordering::Greater => 0,
                        _ => self.grid.byte() % 2,
                    };
                    jump = Some((2, (t == v) == (op == 0x28)))
                }
                0x2c => {
                    reg = s.reserves;
                    pc += 1
                }
                0x2d => reg = m.id as u32,
                0x2e => reg = effect(b, m.id),
                0x2f => {
                    reg = if v == 0
                        && s.possibilities[1] != 0
                        && !matches!(s.mon.ability, 23 | 42 | 71)
                    {
                        s.possibilities[(self.grid.byte() & 1) as usize]
                    } else {
                        s.mon.ability
                    } as u32;
                    pc += 1;
                }
                0x30 => reg = *self.eff.iter().max().unwrap(),
                0x31 => jump = Some((2, self.eff[slot] == v)),
                0x34 | 0x35 => jump = Some((6, (s.status[0] == word(b, a + 2)) == (op == 0x34))),
                0x36 => {
                    if c.weather != 0 {
                        reg = if c.weather & 7 != 0 {
                            1
                        } else if c.weather & 24 != 0 {
                            2
                        } else if c.weather & 96 != 0 {
                            0
                        } else {
                            3
                        }
                    }
                }
                0x37 | 0x38 => jump = Some((2, (effect(b, m.id) == v) == (op == 0x37))),
                0x39..=0x3c => {
                    jump = Some((4, cmp(op - 0x39, s.stages[w as usize], u32::from(b[a + 3]))))
                }
                0x3d | 0x3e => {
                    jump = Some((
                        1,
                        m.power > 1
                            && if op == 0x3d {
                                self.damage[slot].max(1) >= p.hp
                            } else {
                                self.damage[slot] < p.hp
                            },
                    ))
                }
                0x3f..=0x42 => {
                    let select = |i: usize| {
                        i != 0
                            && if op < 0x41 {
                                i == w as usize + 256 * b[a + 3] as usize
                            } else {
                                effect(b, i) == w
                            }
                    };
                    let has = if v == 1 {
                        c.moves.iter().any(|x| select(x.id))
                    } else {
                        p.seen.into_iter().any(select)
                    };
                    jump = Some((if op < 0x41 { 4 } else { 3 }, has == (op % 2 == 1)))
                }
                0x43 => jump = Some((3, s.disabled.get(w as usize).is_some_and(|&x| x != 0))),
                0x44 => jump = Some((2, e.disabled.get(v as usize) == Some(&m.id))),
                0x48..=0x4b | 0x4d | 0x51 => {
                    reg = match op {
                        0x48 => s.hold,
                        0x49 => s.gender,
                        0x4a => s.first,
                        0x4b => s.stock,
                        0x51 => s.protect,
                        _ => 0,
                    };
                    pc += 1
                }
                0x4c => reg = 0,
                0x4e..=0x50 => reg = metadata(b, reg as usize, (0x50 - op) as usize),
                0x58 => {
                    stack.push(a + 5);
                    pc = ptr(b, a + 1)?
                }
                0x59 => pc = ptr(b, a + 1)?,
                0x5a => {
                    if let Some(r) = stack.pop() {
                        pc = r
                    } else {
                        return Ok(());
                    }
                }
                0x5b => {
                    jump = Some((
                        2,
                        cmp(
                            match v {
                                0 => 1,
                                1 => 0,
                                _ => 2,
                            },
                            e.mon.level,
                            p.mon.level,
                        ),
                    ))
                }
                0x5c | 0x5d => jump = Some((1, (p.taunt != 0) == (op == 0x5c))),
                _ => return Err(format!("unknown trainer script opcode {op:x} at {a:x}").into()),
            }
            if let Some((n, cond)) = jump {
                pc = if cond { ptr(b, a + n)? } else { a + n + 4 }
            }
        }
        Err("AI script step limit".into())
    }
}
/// Relative move weights conditional on not switching or using a bag item.
/// Preserve the game's double insertion of a new winner when slot 0 loses.
fn votes(scores: [i32; 4]) -> [u32; 4] {
    let mut v = [1, 0, 0, 0];
    let mut max = scores[0];
    for i in 1..4 {
        if scores[i] > max {
            max = scores[i];
            v = [0; 4];
            v[i] = 1
        }
        if scores[i] == max {
            v[i] += 1
        }
    }
    v
}
pub fn forecast(r: &Rom, c: &Context, n: u32) -> Result<[f64; 4]> {
    let [p, e] = c.side;
    let mut out = [0.; 4];
    let mut base = [0; 4];
    let mut mult = [0; 4];
    let mut normal = [false; 4];
    if c.moves.is_empty() || c.moves.len() > 4 || n == 0 {
        return Err("no moves or integration points".into());
    }
    for (i, m) in c.moves.iter().enumerate() {
        base[i] = e.mon.full_hit(m, &p.mon, &r.chart);
        mult[i] = eff(r, m, e.mon, p.mon);
        normal[i] = ordinary(r.bytes, m);
    }
    for k in 0..n {
        let mut t = Trial {
            ctx: c,
            eff: mult,
            power: [0; 4],
            damage: [0; 4],
            grid: Grid((k as u64 + 1).wrapping_mul(0x9e3779b97f4a7c15)),
        };
        let mut top = 0;
        for i in 0..4 {
            let percent = 85 + if i == 0 { k % 16 } else { t.grid.byte() % 16 };
            t.damage[i] = base[i] * percent / 100;
            if normal[i] {
                top = top.max(t.damage[i].max(1))
            }
        }
        let mut scores = [-1; 4];
        for (i, m) in c.moves.iter().enumerate() {
            if c.pp[i] == 0
                || m.id == e.disabled[0]
                || (e.disabled[1] != 0 && m.id != e.disabled[1])
                || e.taunt > 0 && m.power == 0
            {
                continue;
            }
            t.power[i] = if !normal[i] {
                0
            } else {
                1 + u32::from(t.damage[i].max(1) == top)
            };
            scores[i] = 100;
            let mut flags = c.ai;
            while flags != 0 {
                let script = flags.trailing_zeros();
                flags &= flags - 1;
                t.execute(r.bytes, i, script as usize, &mut scores[i])?;
            }
        }
        if scores.iter().all(|&x| x < 0) {
            return Ok([0.; 4]);
        }
        let vs = votes(scores);
        let total = vs.iter().sum::<u32>() as f64;
        for i in 0..4 {
            out[i] += f64::from(vs[i]) / total / f64::from(n)
        }
    }
    Ok(out)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn actual_tie_rule() {
        assert_eq!(votes([100; 4]), [1; 4]);
        assert_eq!(votes([99, 100, 100, 100]), [0, 2, 1, 1]);
        assert_eq!(votes([99, 100, 105, 100]), [0, 0, 2, 0]);
    }
}
