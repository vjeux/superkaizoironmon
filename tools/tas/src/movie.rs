//! Route search is deliberately separate from movie verification.
use crate::{Result, core::Core};
use std::fmt::Write;

// Libretro joypad ids, NOT hardware bit numbers.
const KEYS: [(&str, u16); 10] = [
    ("A", 256),
    ("B", 1),
    ("Select", 4),
    ("Start", 8),
    ("Up", 16),
    ("Down", 32),
    ("Left", 64),
    ("Right", 128),
    ("L", 1024),
    ("R", 2048),
];
pub(crate) fn key(s: &str) -> Result<u16> {
    if s == "-" {
        return Ok(0);
    }
    let mut mask = 0;
    for k in s.split('+') {
        let bit = KEYS
            .iter()
            .find(|(name, _)| *name == k)
            .ok_or_else(|| format!("unknown key: {k}"))?
            .1;
        if mask & bit != 0 {
            return Err("duplicate key".into());
        }
        mask |= bit;
    }
    if mask & 48 == 48 || mask & 192 == 192 || mask & 269 == 269 {
        return Err("opposing directions or soft reset".into());
    }
    Ok(mask)
}
pub(crate) fn name(mask: u16) -> String {
    if mask == 0 {
        return "-".into();
    }
    KEYS.iter()
        .filter_map(|(s, b)| (mask & b != 0).then_some(*s))
        .collect::<Vec<_>>()
        .join("+")
}
fn num(s: &str) -> Result<u32> {
    Ok(if let Some(x) = s.strip_prefix("0x") {
        u32::from_str_radix(x, 16)?
    } else {
        s.parse()?
    })
}
fn count(s: &str) -> Result<u32> {
    let n = num(s)?;
    if n == 0 || n > 10_000_000 {
        return Err("frame count outside 1..=10000000".into());
    }
    Ok(n)
}
#[derive(Clone, Debug)]
struct Test {
    addr: u32,
    width: usize,
    mask: u32,
    op: String,
    val: u32,
}
impl Test {
    fn parse(fields: &[&str]) -> Result<Self> {
        let [a, op, v] = fields else {
            return Err("expected address:width[&mask] op value".into());
        };
        let (a, m) = a.split_once('&').unwrap_or((a, "0xffffffff"));
        let (a, w) = a.split_once(':').ok_or("missing width in bytes")?;
        if !matches!(*op, "=" | "!=" | ">=" | "<=" | ">" | "<") {
            return Err("bad comparison".into());
        }
        let t = Self {
            addr: num(a)?,
            width: w.parse()?,
            mask: num(m)?,
            op: (*op).into(),
            val: num(v)?,
        };
        let end = match t.addr >> 24 {
            2 => 0x2040000,
            3 => 0x3008000,
            _ => return Err("only work RAM can be observed".into()),
        };
        if !matches!(t.width, 1 | 2 | 4) || t.addr + t.width as u32 > end {
            return Err("bad read width or address".into());
        }
        Ok(t)
    }
    fn passes(&self, c: &Core) -> Result<bool> {
        let x = c.read(self.addr, self.width)? & self.mask;
        Ok(match self.op.as_str() {
            "=" => x == self.val,
            "!=" => x != self.val,
            "<" => x < self.val,
            ">" => x > self.val,
            ">=" => x >= self.val,
            "<=" => x <= self.val,
            _ => unreachable!(),
        })
    }
}
#[derive(Debug)]
enum Op {
    Run(u32, u16, bool),
    Until(u32, u16, Test),
    Check(Test),
    Guard(Test),
    Search(u32, Vec<u16>, Vec<Op>),
    Mark(String),
}
fn parse(text: &str) -> Result<Vec<Op>> {
    let mut ops = vec![];
    let mut search = None;
    for (line, raw) in text.lines().enumerate() {
        let row = raw
            .split('#')
            .next()
            .unwrap()
            .split_whitespace()
            .collect::<Vec<_>>();
        let op = match &row[..] {
            [] => continue,
            ["hold" | "mash", frames, k] => Op::Run(count(frames)?, key(k)?, row[0] == "mash"),
            ["until", frames, k, rest @ ..] => {
                Op::Until(count(frames)?, key(k)?, Test::parse(rest)?)
            }
            ["check", rest @ ..] => Op::Check(Test::parse(rest)?),
            ["guard", rest @ ..] if search.is_none() => Op::Guard(Test::parse(rest)?),
            ["mark", label] if search.is_none() => Op::Mark((*label).into()),
            ["search", delay, keys @ ..] if !keys.is_empty() && search.is_none() => {
                let d = num(delay)?;
                if d > 3600 {
                    return Err("search window too large".into());
                }
                search = Some((
                    d,
                    keys.iter().map(|s| key(s)).collect::<Result<Vec<_>>>()?,
                    ops.len(),
                ));
                continue;
            }
            ["end"] => {
                let (d, k, i) = search.take().ok_or("unmatched end")?;
                let inner = ops.split_off(i);
                if !inner
                    .iter()
                    .any(|o| matches!(o, Op::Check(_) | Op::Until(..)))
                {
                    return Err("search has no goal".into());
                }
                Op::Search(d, k, inner)
            }
            _ => return Err(format!("invalid route at line {}: {}", line + 1, raw).into()),
        };
        ops.push(op);
    }
    if search.is_some() {
        return Err("unclosed search".into());
    }
    Ok(ops)
}

#[derive(Default)]
struct Tape {
    keys: Vec<u16>,
    marks: Vec<(usize, String)>,
    guards: Vec<Test>,
    attempts: usize,
}
impl Tape {
    fn advance(&mut self, c: &mut Core, k: u16) -> Result<bool> {
        if self.keys.len() >= 10_000_000 {
            return Err("route exceeds frame limit".into());
        }
        c.frame(k);
        self.keys.push(k);
        if self.keys.len().is_multiple_of(600) {
            self.mark(c)
        }
        for g in &self.guards {
            if !g.passes(c)? {
                return Ok(false);
            }
        }
        Ok(true)
    }
    fn mark(&mut self, c: &Core) {
        if self.marks.last().map(|x| x.0) != Some(self.keys.len()) {
            self.marks.push((self.keys.len(), c.fingerprint()))
        }
    }
    fn execute(&mut self, c: &mut Core, ops: &[Op]) -> Result<bool> {
        for op in ops {
            let success = match op {
                Op::Run(n, k, mash) => {
                    for i in 0..*n {
                        if !self.advance(c, if *mash && i % 2 == 1 { 0 } else { *k })? {
                            return Ok(false);
                        }
                    }
                    true
                }
                Op::Until(n, k, t) => {
                    for i in 0..*n {
                        if t.passes(c)? {
                            break;
                        }
                        if !self.advance(c, if i % 2 == 1 { 0 } else { *k })? {
                            return Ok(false);
                        }
                    }
                    t.passes(c)?
                }
                Op::Check(t) => t.passes(c)?,
                Op::Guard(t) => {
                    self.guards.push(t.clone());
                    t.passes(c)?
                }
                Op::Mark(label) => {
                    self.mark(c);
                    println!("{label} frame={} {}", self.keys.len(), observe(c)?);
                    true
                }
                Op::Search(max, choices, body) => {
                    let start = self.keys.len();
                    let checkpoints = self.marks.len();
                    let state = c.snapshot()?;
                    let mut hit = false;
                    'outer: for d in 0..=*max {
                        for k in choices {
                            c.restore(&state)?;
                            self.keys.truncate(start);
                            self.marks.truncate(checkpoints);
                            self.attempts += 1;
                            for _ in 0..d {
                                if !self.advance(c, 0)? {
                                    break 'outer;
                                }
                            }
                            if self.advance(c, *k)? && self.execute(c, body)? {
                                println!("branch frame={start} wait={d} press={}", name(*k));
                                hit = true;
                                break 'outer;
                            }
                        }
                    }
                    hit
                }
            };
            if !success {
                if !self.guards.is_empty() && matches!(op, Op::Guard(_)) {
                    eprintln!("failed: {op:?}")
                }
                return Ok(false);
            }
        }
        Ok(true)
    }
    fn encode(&self, header: &str) -> String {
        let mut out = format!("{header}\n");
        let mut start = 0;
        for (end, hash) in &self.marks {
            while start < *end {
                let k = self.keys[start];
                let n = self.keys[start..*end]
                    .iter()
                    .take_while(|x| **x == k)
                    .count();
                writeln!(out, "{n} {}", name(k)).unwrap();
                start += n;
            }
            writeln!(out, "@ {end} {hash}").unwrap();
        }
        out
    }
}
pub fn observe(c: &Core) -> Result<String> {
    let p = c.read(0x03005008, 4)?;
    let loc = if (0x02000000..=0x0203f000).contains(&p) {
        format!(
            "map={}.{} xy={},{} badges={:02x}",
            c.read(p + 4, 1)?,
            c.read(p + 5, 1)?,
            c.read(p, 2)?,
            c.read(p + 2, 2)?,
            c.read(p + 0xfe4, 1)?
        )
    } else {
        "no map".to_string()
    };
    let mut s = format!(
        "{loc} party={} trainer={} outcome={}",
        c.read(0x02024029, 1)?,
        c.read(0x020386ae, 2)?,
        c.read(0x02023e8a, 1)?
    );
    for i in 0..2 {
        let a = 0x02023be4 + 88 * i;
        write!(
            s,
            " | slot{i} id={} lv={} hp={}/{} ability={} moves=",
            c.read(a, 2)?,
            c.read(a + 42, 1)?,
            c.read(a + 40, 2)?,
            c.read(a + 44, 2)?,
            c.read(a + 32, 1)?
        )
        .unwrap();
        for j in 0..4 {
            write!(
                s,
                "{}({}) ",
                c.read(a + 12 + j * 2, 2)?,
                c.read(a + 36 + j, 1)?
            )
            .unwrap()
        }
    }
    Ok(s)
}
pub fn search(c: &mut Core, header: &str, src: &str) -> Result<String> {
    let ops = parse(src)?;
    let mut t = Tape::default();
    for (index, op) in ops.iter().enumerate() {
        if !t.execute(c, std::slice::from_ref(op))? {
            return Err(format!(
                "route failed at instruction {} {op:?}, frame {}, {} trials: {}",
                index + 1,
                t.keys.len(),
                t.attempts,
                observe(c)?
            )
            .into());
        }
    }
    if t.keys.is_empty() {
        return Err("empty route".into());
    }
    t.mark(c);
    println!(
        "searched {} branches, {} movie frames",
        t.attempts,
        t.keys.len()
    );
    Ok(t.encode(header))
}
/// No serialization, branching, script engine, initial save or arbitrary memory writes here.
pub fn replay(
    c: &mut Core,
    header: &str,
    text: &str,
    mut audit: Option<&mut crate::audit::Audit>,
) -> Result<usize> {
    let mut lines = text.lines();
    if lines.next() != Some(header) {
        return Err("wrong movie version, cartridge or emulator SHA-256".into());
    }
    let mut frame = 0usize;
    let mut last = None;
    for l in lines {
        match &l.split_whitespace().collect::<Vec<_>>()[..] {
            ["@", n, h] => {
                if frame != n.parse::<usize>()? || *h != c.fingerprint() {
                    return Err(format!("desync at frame {frame}").into());
                }
                last = Some(frame)
            }
            [n, k] => {
                let k = key(k)?;
                let n = count(n)? as usize;
                if frame + n > 10_000_000 || frame + n > last.unwrap_or(0) + 600 {
                    return Err("frame limit or missing checkpoint".into());
                }
                for i in 0..n {
                    if let Some(checker) = audit.as_deref_mut() {
                        checker.tick(c, frame + i, k)?;
                    }
                    c.frame(k)
                }
                frame += n
            }
            _ => return Err(format!("bad movie row: {l}").into()),
        }
    }
    if frame == 0 || last != Some(frame) {
        return Err("missing final checkpoint".into());
    }
    Ok(frame)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn grammar() {
        for s in [
            "hold 0 A",
            "hold 2 Left+Right",
            "hold 2 Up+Down",
            "hold 1 A+B+Select+Start",
            "hold 1 A+A",
            "search 2 A\nend",
            "end",
            "search 3 B",
            "check 0x0203ffff:2 = 1",
            "check 0x08000000:2 = 1",
        ] {
            assert!(parse(s).is_err(), "{s}")
        }
    }
    #[test]
    fn masks() {
        for k in ["A+B", "Start+R+Up", "Select", "L+Right+B", "-"] {
            assert_eq!(key(&name(key(k).unwrap())).unwrap(), key(k).unwrap())
        }
    }
}
