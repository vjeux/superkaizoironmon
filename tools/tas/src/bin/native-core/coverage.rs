//! Aggregate eligibility estimates for future lowering passes. Does not emit
//! game addresses, instructions, data, or branch destinations. Counts on the
//! unfused reference trace are not estimates of elapsed time after compiling.
use super::{Result, next_pc};
use std::collections::BTreeMap;
fn class(op: u32, thumb: bool) -> &'static str {
    if thumb {
        match op {
            0..=0x43ff | 0x4400..=0x46ff | 0xa000..=0xb0ff => "integer",
            0x4800..=0x4fff => "literal",
            0x5000..=0x9fff => "memory",
            0xb400..=0xbdff | 0xc000..=0xcfff => "multi",
            0xd000..=0xddff | 0xe000..=0xe7ff => "branch",
            0xf000..=0xffff => "call",
            _ => "other",
        }
    } else if op & 0x0fc000f0 == 0x90 || op & 0x0f8000f0 == 0x00800090 {
        "multiply"
    } else if op & 0x0c000000 == 0x04000000 || op & 0x0e000090 == 0x90 {
        "memory"
    } else if op & 0x0e000000 == 0x08000000 {
        "multi"
    } else if op & 0x0e000000 == 0x0a000000 {
        "branch"
    } else if op & 0x0c000000 == 0 && (op & 0x0ffffff0) != 0x012fff10 {
        "integer"
    } else {
        "other"
    }
}

pub(super) fn report(rows: &[(u64, u32, u32)]) -> Result<()> {
    let mut all = BTreeMap::new();
    for &(count, tag, op) in rows {
        all.entry(tag).or_insert((op, count));
    }
    let mut grouped = BTreeMap::new();
    let mut loops = BTreeMap::new();
    let mut seen = std::collections::BTreeSet::new();
    let mut total = 0u64;
    let mut top = [0u64; 6];
    let mut rank = 0;
    for &(n, tag, op) in rows {
        let thumb = tag & 1 != 0;
        let pc = tag & !1;
        let step = if thumb { 2 } else { 4 };
        let mode = match (thumb, pc >> 24) {
            (true, 8) => "ROM Thumb",
            (false, 3) => "IWRAM ARM",
            (false, 8) => "ROM ARM",
            (true, 3) => "IWRAM Thumb",
            _ => "other",
        };
        // This pass excludes the already recognized five-stage poll.
        if thumb && (0x080008be..=0x080008c6).contains(&pc) {
            continue;
        }
        for (i, limit) in [100, 420, 1200, 2400, 4800, 9600].into_iter().enumerate() {
            if rank < limit {
                top[i] += n;
            }
        }
        rank += 1;
        total = total.checked_add(n).ok_or("profile count overflow")?;
        *grouped.entry((mode, class(op, thumb))).or_insert(0u64) += n;
        let Some(t) = next_pc(pc, op, thumb) else {
            continue;
        };
        if t >= pc || (pc - t) / step >= 128 {
            continue;
        }
        let mut members = vec![];
        let mut typ = "linear";
        for p in (t..=pc).step_by(step as usize) {
            let key = p | u32::from(thumb);
            let Some(&(x, c)) = all.get(&key) else {
                typ = "missing";
                break;
            };
            if p != pc {
                match class(x, thumb) {
                    "integer" | "multiply" | "memory" | "literal" => {}
                    _ => typ = "complex",
                }
            }
            members.push((key, c));
        }
        if typ == "missing" {
            continue;
        }
        let bucket = match members.len() {
            0..=6 => "1-6",
            7..=16 => "7-16",
            17..=32 => "17-32",
            _ => "33+",
        };
        let count = members
            .into_iter()
            .filter(|(k, _)| seen.insert(*k))
            .map(|(_, v)| v)
            .sum::<u64>();
        if count > 0 {
            *loops.entry((mode, typ, bucket)).or_insert(0u64) += count;
        }
    }
    if total == 0 {
        return Err("only wait instructions in sample".into());
    }
    let pct = |v: u64| 100. * v as f64 / total as f64;
    println!(
        "Non-poll trace, top 100/420/1200/2400/4800/9600: {:?}%",
        top.map(|n| pct(n).round())
    );
    for ((mode, kind), v) in grouped {
        if pct(v) >= 0.2 {
            println!("{mode} {kind} {:.2}%", pct(v));
        }
    }
    for ((mode, kind, range), v) in loops {
        if pct(v) >= 0.2 {
            println!("loop {mode} {kind} length {range}: {:.2}%", pct(v));
        }
    }
    Ok(())
}
