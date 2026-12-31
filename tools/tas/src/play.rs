//! Private scratch checkpoints for authoring. Only the unrolled .route leaves the workspace.
use crate::{
    Result,
    core::{Core, Snapshot},
    digest,
    movie::{key, name, observe},
    new_file, start,
};
use std::fs;
pub struct Play {
    pub c: Core,
    pub inputs: Vec<u16>,
    pub cart: Vec<u8>,
    pub straight: Option<crate::straight::Policy>,
}
impl Play {
    pub fn frames(&mut self, k: u16, n: usize) {
        for _ in 0..n {
            self.c.frame(k);
            self.inputs.push(k);
            if self.inputs.len().is_multiple_of(128) {
                crate::speed::mirror::send(&self.inputs);
            }
        }
    }
    pub fn mash(&mut self, k: u16, n: usize) {
        for i in 0..n {
            self.frames(if i % 2 == 0 { k } else { 0 }, 1)
        }
    }
    fn route(&self) -> String {
        crate::tape::encode(&self.inputs)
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
    fn catch(&mut self, max: usize) -> Result<()> {
        let state = self.c.snapshot()?;
        let pos = self.inputs.len();
        let initial = self.r(0x2024029, 1);
        for delay in 0..=max {
            self.c.restore(&state)?;
            self.inputs.truncate(pos);
            self.frames(0, delay);
            self.tap(256);
            for i in 0..2600 {
                self.frames(if i % 2 == 0 { 1 } else { 0 }, 1);
                if i > 50 && self.control() == 0x802e44d {
                    break;
                }
                if self.r(0x2024029, 1) == initial + 1
                    && self.cb() == 0x80565c9
                    && self.r(0x2023e8a, 1) == 7
                {
                    self.mash(1, 90);
                    println!("capture at delay {delay}");
                    return Ok(());
                }
            }
        }
        self.c.restore(&state)?;
        self.inputs.truncate(pos);
        Err("no catch in timing window".into())
    }
    pub(crate) fn token(&mut self, t: &str) -> Result<()> {
        if let Some(policy) = self.straight.as_mut() {
            if [
                "starter:", "gap:", "retime:", "align:", "tune:", "segment:", "clip:", "catch:",
                "hunt:", "fight:", "@",
            ]
            .iter()
            .any(|x| t.starts_with(x))
            {
                return Err("not available in straight mode".into());
            }
            if let Some(learn) = t.strip_prefix("learn:") {
                let (a, b) = learn.split_once(':').ok_or("learn:species:move")?;
                policy.learn.push((a.parse()?, b.parse()?));
                return Ok(());
            }
            if t == "think" {
                policy.planning = true;
                return Ok(());
            }
            if t == "fight" {
                return self.battle(0);
            }
            if t == "sample" && policy.blind.is_some() {
                return self.sample();
            }
            if t == "helper" {
                return self.helper();
            }
            if t == "switches" {
                return self.switches();
            }
            if t == "rest3" {
                if self.map() != 3021 {
                    return Err("not Route 3".into());
                }
                if self.r(0x20242da, 2) * 10 < self.r(0x20242dc, 2) * 9
                    || self.r(0x20242d4, 4) != 0
                    || self.low()
                {
                    for op in ["g0,12", "w", "v17,25", "heal", "g46,22", "e"] {
                        self.token(op)?;
                    }
                }
                return Ok(());
            }
            if t == "relieve" {
                if self.r(0x20242da, 2) * 10 < self.r(0x20242dc, 2) * 9
                    || self.r(0x20242d4, 4) != 0
                    || self.low()
                {
                    let seq = match self.map() {
                        1000 => "v29,62 v7,10 s v26,26 heal n v5,51 v7,1",
                        3043 => "s v22,19 heal n",
                        3044 => "w s v22,19 heal n e",
                        _ => return Err("not a retreat area".into()),
                    };
                    for op in seq.split_whitespace() {
                        self.token(op)?;
                    }
                }
                return Ok(());
            }
            if t == "learn-auto" {
                return self.plan_learn();
            }
        }
        if let Some(args) = t.strip_prefix("retime:") {
            // Move a block of menu inputs into neighboring idle frames. No
            // additional emulated frames, and never load the older game state.
            let fields = args.split(':').collect::<Vec<_>>();
            let [file, from, to, target, lo, hi, window] = fields[..] else {
                return Err("retime:prefix:from:to:target:first:last:window".into());
            };
            let (from, to, lo, hi, window) = (
                from.parse::<usize>()?,
                to.parse::<usize>()?,
                lo.parse::<usize>()?,
                hi.parse::<usize>()?,
                window.parse::<usize>()?.min(1000),
            );
            let keys = crate::tape::expand(&fs::read_to_string(format!("{file}.route"))?)?;
            let target = u32::from_str_radix(target, 16)?;
            if !(from <= lo && lo < hi && hi <= to && to <= keys.len()) {
                return Err("bad input span".into());
            }
            let left = lo.saturating_sub(window).max(from);
            for &k in &keys[from..left] {
                self.frames(k, 1)
            }
            let state = self.c.snapshot()?;
            let begin = self.inputs.len();
            for d in 0..=window * 2 {
                let delta = if d % 2 == 1 {
                    -((d as isize + 1) / 2)
                } else {
                    d as isize / 2
                };
                let first = lo.saturating_add_signed(delta);
                let last = hi.saturating_add_signed(delta);
                if first < left
                    || last > to
                    || keys[first.min(lo)..lo]
                        .iter()
                        .chain(&keys[hi..last.max(hi)])
                        .any(|k| *k != 0)
                {
                    continue;
                }
                self.c.restore(&state)?;
                self.inputs.truncate(begin);
                for i in left..to {
                    let k = if (first..last).contains(&i) {
                        keys[lo + (i - first)]
                    } else if (lo..hi).contains(&i) {
                        0
                    } else {
                        keys[i]
                    };
                    self.frames(k, 1);
                }
                if self.r(0x3005000, 4) == target {
                    println!("input {lo}..{hi} shifted {delta} frames");
                    return Ok(());
                }
            }
            self.c.restore(&state)?;
            self.inputs.truncate(begin);
            return Err("no matching timing".into());
        }
        // Search timing before an input segment and then idle up to a target
        // gameplay draw. Match audio DMA / mixer phase too: a single missed
        // VBlank during a later send-out can change every subsequent roll.
        if let Some(args) = t.strip_prefix("tune:") {
            let fields = args.split(':').collect::<Vec<_>>();
            let [file, from, to, target, audio, sub, first, count, step] = fields[..] else {
                return Err("tune:prefix:from:to:rng:dma:mixer:first:count:step".into());
            };
            let (from, to) = (from.parse::<usize>()?, to.parse::<usize>()?);
            let inputs = crate::tape::expand(&fs::read_to_string(format!("{file}.route"))?)?;
            let chunk = inputs.get(from..to).ok_or("bad replay interval")?;
            let target = u32::from_str_radix(target, 16)?;
            let dma = audio.parse::<u32>()?;
            let mixer = sub.parse::<u32>()?;
            let first = first.parse::<usize>()?;
            let step = step.parse::<usize>()?;
            let state = self.c.snapshot()?;
            let begin = self.inputs.len();
            let mut seen = std::collections::BTreeSet::new();
            for i in 0..count.parse::<usize>()?.min(1000) {
                let d = i
                    .checked_mul(step)
                    .and_then(|n| first.checked_add(n))
                    .filter(|n| *n <= 100_000)
                    .ok_or("delay out of range")?;
                self.c.restore(&state)?;
                self.inputs.truncate(begin);
                self.frames(0, d);
                for k in chunk {
                    self.frames(*k, 1)
                }
                if self.map() != 24000 || self.pos() != (11, 6) {
                    continue;
                }
                let mut x = self.r(0x3005000, 4);
                let Some(gap) = (0..=10000).find(|_| {
                    let same = x == target;
                    x = x.wrapping_mul(1103515245).wrapping_add(24691);
                    same
                }) else {
                    continue;
                };
                if gap % 2 != 0 || gap < 34 {
                    continue;
                }
                self.frames(0, gap / 2);
                if self.r(0x3005000, 4) != target {
                    continue;
                }
                let a = self.r(0x3005f54, 1);
                let b = self.r(0x3005f5a, 1);
                if seen.insert((a, b)) {
                    println!(
                        "delay={d} frame={} wait={} sound={a},{b}",
                        self.inputs.len(),
                        gap / 2
                    );
                }
                if (dma == 0 || a == dma) && (mixer == 99 || b == mixer) {
                    return Ok(());
                }
            }
            self.c.restore(&state)?;
            self.inputs.truncate(begin);
            return Err("no matching gate timing".into());
        }
        if let Some(arg) = t.strip_prefix("gap:") {
            // Compare positions within a short window of FireRed's gameplay PRNG.
            // The next output is only a scheduling hint: VBlank, NPCs and other
            // game systems can all consume draws. Never write an RNG value.
            let target = u32::from_str_radix(arg, 16)?;
            let here = self.r(0x3005000, 4);
            let next = |s: u32| s.wrapping_mul(1103515245).wrapping_add(24691);
            let (mut a, mut b) = (here, target);
            for gap in 0..=100_000 {
                if a == target || b == here {
                    println!(
                        "{} gameplay draws to {target:08x}: {}",
                        self.inputs.len(),
                        if a == target { gap } else { -gap }
                    );
                    return Ok(());
                }
                a = next(a);
                b = next(b);
            }
            return Err("outside comparison window".into());
        }
        if let Some(target) = t.strip_prefix("align:") {
            // Only wait at the controller. Stop if the desired timing was missed.
            let target = u32::from_str_radix(target, 16)?;
            for delay in 0..=20000 {
                if self.r(0x3005000, 4) == target {
                    println!(
                        "{}: waited {delay} frames for {target:08x}",
                        self.inputs.len()
                    );
                    return Ok(());
                }
                self.frames(0, 1);
            }
            return Err("did not reach requested timing within 20000 frames".into());
        }
        if let Some(s) = t.strip_prefix("clip:") {
            let fields: Vec<_> = s.rsplitn(3, ':').collect();
            let [to, from, file] = fields[..] else {
                return Err("clip:FILE.route:start:end".into());
            };
            let keys = crate::tape::expand(&fs::read_to_string(file)?)?;
            for &k in keys
                .get(from.parse::<usize>()?..to.parse::<usize>()?)
                .ok_or("bad frame interval")?
            {
                self.frames(k, 1)
            }
            return Ok(());
        }
        if let Some(s) = t.strip_prefix("segment:") {
            let fields: Vec<_> = s.split(':').collect();
            let [file, from, to] = fields[..] else {
                return Err("segment:prefix:start:end".into());
            };
            let data = fs::read(format!("{file}.keys"))?;
            let from = from.parse::<usize>()?;
            let to = to.parse::<usize>()?;
            if from >= to || to > data.len() / 2 {
                return Err("bad controller interval".into());
            }
            for bytes in data[2 * from..2 * to].chunks_exact(2) {
                let k = u16::from_le_bytes([bytes[0], bytes[1]]);
                if key(&name(k))? != k {
                    return Err("bad input mask".into());
                }
                self.frames(k, 1);
            }
            return Ok(());
        }
        if let Some(push) = t.strip_prefix("push:") {
            return self.push(push);
        }
        if let Some(n) = t.strip_prefix("hunt:") {
            let (off, count) = n.split_once(':').ok_or("hunt:offset:count")?;
            return self.hunt(off.parse()?, count.parse()?);
        }
        if let Some(n) = t.strip_prefix("catch:") {
            return self.catch(n.parse()?);
        }
        if t == "heal" {
            for op in ["t7,3", "yes", "g7,8", "Down:12", "-:120", "done"] {
                self.token(op)?;
            }
            if self.r(0x20242da, 2) != self.r(0x20242dc, 2) || self.r(0x20242d4, 4) != 0 {
                return Err("center did not heal".into());
            }
            self.note_heal();
            return Ok(());
        }
        if t == "items" {
            for (name, offset, count) in [
                ("items", 0x310, 42),
                ("key", 0x3b8, 30),
                ("balls", 0x430, 13),
                ("machines", 0x464, 58),
                ("berries", 0x54c, 43),
            ] {
                print!("{name}:");
                for i in 0..count {
                    let id = self.r(self.sb() + offset + i * 4, 2);
                    if id != 0 {
                        print!(" {id}")
                    }
                }
                println!();
            }
            return Ok(());
        }
        if let Some(id) = t.strip_prefix("flag:") {
            let id = u32::from_str_radix(id, 16)?;
            let val = self.r(self.sb() + 0xee0 + id / 8, 1) >> (id % 8) & 1;
            println!("flag {id:x}={val}");
            return Ok(());
        }
        if let Some(id) = t.strip_prefix("var:") {
            let id = u32::from_str_radix(id, 16)?;
            let val = self.r(self.sb() + 0x1000 + (id - 0x4000) * 2, 2);
            println!("var {id:x}={val}");
            return Ok(());
        }
        if let Some(map) = t.strip_prefix("map:") {
            let (g, n) = map.split_once('.').ok_or("bad map id")?;
            if self.map() != g.parse::<u32>()? * 1000 + n.parse::<u32>()? {
                return Err(format!("expected map {map}").into());
            }
            return Ok(());
        }
        if let Some(id) = t.strip_prefix("badge:") {
            let b = u32::from_str_radix(id, 16)?;
            if self.r(self.sb() + 0xfe4, 1) != b {
                return Err("badge mask mismatch".into());
            }
            return Ok(());
        }
        if let Some(id) = t.strip_prefix("need:") {
            let f = u32::from_str_radix(id, 16)?;
            if self.r(self.sb() + 0xee0 + f / 8, 1) >> (f % 8) & 1 == 0 {
                return Err(format!("missing flag {id}").into());
            }
            return Ok(());
        }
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
pub fn drive(rom: &str, from: &str, out: &str, steps: &[&str], straight: bool) -> Result<()> {
    let (c, h) = start("./core.so", rom)?;
    let mut p = Play {
        c,
        inputs: Vec::new(),
        cart: fs::read(rom)?,
        straight: straight.then(crate::straight::Policy::default),
    };
    if let Some(prefix) = from.strip_prefix('+') {
        let (prefix, limit) = if let Some((file, n)) = prefix.split_once(':') {
            (file, n.parse::<usize>()?)
        } else {
            (prefix, usize::MAX)
        };
        let raw = fs::read(format!("{prefix}.keys"))?;
        if limit != usize::MAX && limit > raw.len() / 2 {
            return Err("prefix is too short".into());
        }
        for x in raw.chunks_exact(2).take(limit) {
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
    if straight {
        p.c.forward_only();
        println!("forward-only start={} restore=disabled", p.inputs.len());
    }
    let prev = p.inputs.len();
    let mut failure = None;
    let mut expanded = Vec::new();
    for &step in steps {
        if let Some(file) = step.strip_prefix("path:") {
            for line in fs::read_to_string(file)?.lines() {
                expanded.extend(
                    line.split('#')
                        .next()
                        .unwrap()
                        .split_whitespace()
                        .map(str::to_string),
                );
            }
        } else {
            expanded.push(step.to_string())
        }
    }
    for t in &expanded {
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
        p.c.screenshot(&std::path::PathBuf::from(if out == "-" {
            "view.png".to_owned()
        } else {
            format!("{out}.png")
        }))?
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
