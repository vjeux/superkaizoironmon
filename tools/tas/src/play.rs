//! Private scratch checkpoints for authoring. Only the unrolled .route leaves the workspace.
use crate::{
    Result,
    core::{Core, Snapshot},
    digest,
    movie::{key, name, observe},
    new_file, start,
};
use std::{fmt::Write, fs, path::Path};
pub struct Play {
    pub c: Core,
    pub inputs: Vec<u16>,
    pub cart: Vec<u8>,
}
impl Play {
    pub fn frames(&mut self, k: u16, n: usize) {
        for _ in 0..n {
            self.c.frame(k);
            self.inputs.push(k)
        }
    }
    pub fn mash(&mut self, k: u16, n: usize) {
        for i in 0..n {
            self.frames(if i % 2 == 0 { k } else { 0 }, 1)
        }
    }
    fn route(&self) -> String {
        let mut text = String::new();
        let mut i = 0;
        while i < self.inputs.len() {
            let k = self.inputs[i];
            let rest = &self.inputs[i..];
            let reps = rest.iter().take_while(|&&x| x == k).count();
            let taps = if k == 0 || reps > 1 {
                0
            } else {
                rest.iter()
                    .enumerate()
                    .take_while(|&(j, &x)| x == if j % 2 == 0 { k } else { 0 })
                    .count()
            };
            let (op, n) = if taps >= 4 {
                ("mash", taps)
            } else {
                ("hold", reps)
            };
            writeln!(text, "{op} {n} {}", name(k)).unwrap();
            i += n;
        }
        text
    }
    fn starter(&mut self, max: usize) -> Result<()> {
        let before = self.c.snapshot()?;
        let pos = self.inputs.len();
        let mut best = None;
        for wait in 0..=max {
            self.c.restore(&before)?;
            self.inputs.truncate(pos);
            self.frames(0, wait);
            for i in 0..160 {
                self.frames(if i % 2 == 0 { 256 } else { 0 }, 1);
                if self.r(0x2024029, 1) == 1 {
                    break;
                }
            }
            if self.r(0x2024029, 1) != 1 {
                return Err("starter not received".into());
            }
            let stats = [88, 90, 92, 94, 96, 98].map(|j| self.r(0x2024284 + j, 2));
            let nature = self.r(0x2024284, 4) % 25;
            let score = stats[3] * 12
                + stats[4] * 12
                + stats[0]
                + stats[2]
                + stats[5]
                + u32::from(matches!(nature, 10 | 15)) * 6;
            if best.as_ref().is_none_or(|(s, _, _, _, _)| score > *s) {
                best = Some((score, wait, nature, stats, self.inputs[pos..].to_vec()))
            }
        }
        let (_, wait, nature, stats, keys) = best.unwrap();
        self.c.restore(&before)?;
        self.inputs.truncate(pos);
        for k in keys {
            self.frames(k, 1)
        }
        println!("starter wait={wait} nature={nature} stats={stats:?}");
        self.mash(1, 600);
        Ok(())
    }
    fn token(&mut self, t: &str) -> Result<()> {
        if let Some(n) = t.strip_prefix("starter:") {
            return self.starter(n.parse()?);
        }
        if t == "yes" || t == "done" {
            return self.settle(t == "yes");
        }
        if matches!(t, "grid" | "n" | "s" | "e" | "w")
            || (t.contains(',') && t.starts_with(['g', 'v', 't', 'f']))
        {
            return self.walk(t);
        }
        if let Some(n) = t.strip_prefix("fight:") {
            return self.battle(n.parse()?);
        }
        if t == "?" {
            println!("{} {}", self.inputs.len(), observe(&self.c)?);
            return Ok(());
        }
        if let Some(slice) = t.strip_prefix('@') {
            let (a, n) = slice.split_once(':').unwrap_or((slice, "16"));
            let a = u32::from_str_radix(a, 16)?;
            print!("{a:08x}:");
            for i in 0..n.parse::<u32>()? {
                print!(" {:02x}", self.c.read(a + i, 1)?)
            }
            println!();
            return Ok(());
        }
        let (k, n) = t.split_once(':').unwrap_or((t, "1"));
        let n = n.parse::<usize>()?;
        if n == 0 || n > 100_000 {
            return Err("invalid frame count".into());
        }
        if let Some(k) = k.strip_prefix('*') {
            self.mash(key(k)?, n)
        } else {
            self.frames(key(k)?, n)
        }
        Ok(())
    }
}
pub fn drive(rom: &str, from: &str, out: &str, steps: &[&str]) -> Result<()> {
    let (c, h) = start("./core.so", rom)?;
    let mut p = Play {
        c,
        inputs: Vec::new(),
        cart: fs::read(rom)?,
    };
    if let Some(prefix) = from.strip_prefix('+') {
        let raw = fs::read(format!("{prefix}.keys"))?;
        for x in raw.chunks_exact(2) {
            p.frames(u16::from_le_bytes([x[0], x[1]]), 1)
        }
    } else if from != "-" {
        let raw = fs::read(format!("{from}.keys"))?;
        let state = fs::read(format!("{from}.state"))?;
        if fs::read_to_string(format!("{from}.id"))?
            != format!("{h} {} {}", digest(&raw), digest(&state))
            || raw.len() % 2 != 0
        {
            return Err("wrong scratch checkpoint".into());
        }
        p.inputs = raw
            .chunks_exact(2)
            .map(|x| u16::from_le_bytes([x[0], x[1]]))
            .collect();
        p.c.restore(&Snapshot(state))?;
    }
    let prev = p.inputs.len();
    let mut failure = None;
    for t in steps {
        if let Err(e) = p.token(t) {
            failure = Some(format!("stopped at {t}: {e}"));
            break;
        }
    }
    println!(
        "frame={} (+{}) {}",
        p.inputs.len(),
        p.inputs.len() - prev,
        observe(&p.c)?
    );
    if p.inputs.len() > prev {
        p.c.screenshot(Path::new("view.png"))?
    }
    if out != "-" {
        let state = p.c.snapshot()?.0;
        let raw: Vec<_> = p.inputs.iter().flat_map(|x| x.to_le_bytes()).collect();
        new_file(
            format!("{out}.id"),
            format!("{h} {} {}", digest(&raw), digest(&state)).as_bytes(),
        )?;
        new_file(format!("{out}.state"), &state)?;
        new_file(format!("{out}.keys"), &raw)?;
        new_file(format!("{out}.route"), p.route().as_bytes())?;
    }
    if let Some(e) = failure {
        return Err(e.into());
    }
    Ok(())
}
