//! Optimizations for the pinned single-threaded GBA-only core. All products
//! containing profile data (even the emitted source) stay in private scratch.
use super::{Result, next_pc};
use std::{collections::BTreeMap, fmt::Write};

/// Specialize linear Thumb arithmetic, but keep the original ISA operations
/// (including flags). No load/store, PC, mode, multiply, or callback here.
pub(super) fn thumb_cost(op: u32) -> Option<u32> {
    match op {
        0..=0x3fff => Some(1),
        0x4000..=0x43ff => match (op >> 6) & 15 {
            13 => None,
            2..=4 | 7 => Some(2),
            _ => Some(1),
        },
        0x4400..=0x46ff if ((op >> 3) & 15) != 15 && (op & 7 | ((op >> 4) & 8)) != 15 => Some(1),
        0xa800..=0xb0ff => Some(1),
        _ => None,
    }
}

pub(super) fn thumb(out: &mut String, b: &BTreeMap<u32, u32>, pc: u32) -> Result<()> {
    if pc >> 24 != 8 || b.get(&(pc - 2)).is_some_and(|&op| thumb_cost(op).is_some()) {
        return Ok(());
    }
    let ops: Vec<_> = (0..10)
        .map_while(|i| {
            b.get(&(pc + 2 * i))
                .copied()
                .filter(|&op| thumb_cost(op).is_some())
        })
        .collect();
    let len = ops.len() as u32;
    let next = pc + len * 2;
    if len < 3 || !b.contains_key(&next) {
        return Ok(());
    }
    let extra = ops
        .iter()
        .map(|&op| thumb_cost(op).unwrap() - 1)
        .sum::<u32>();
    // The first word is checked at entry. The second is already in the
    // pipeline and can differ from the backing store. Check the remaining
    // bytes in one comparison, without spanning a mirror boundary.
    writeln!(
        out,
        "{{static const uint16_t ins[]={{ {} }};",
        ops[2..]
            .iter()
            .map(|o| format!("0x{o:x}"))
            .collect::<Vec<_>>()
            .join(",")
    )?;
    writeln!(
        out,
        "uint32_t mask=cpu->memory.activeMask, off=0x{pc:x}u&mask; if(mask>=0x1fe && (0x{:x}u&mask)==off+{} && cpu->prefetch[1]==0x{:x} && cpu->nextEvent-cpu->cycles>=(int)({len}*THUMB_PREFETCH_CYCLES+{extra}) && !memcmp((const uint8_t*)cpu->memory.activeRegion+off+4,ins,sizeof(ins))){{",
        next + 2,
        2 * len + 2,
        ops[1]
    )?;
    for op in ops {
        writeln!(out, "_thumbTable[{}](cpu,0x{op:x}u);", op >> 6)?;
    }
    writeln!(
        out,
        "cpu->gprs[ARM_PC]=0x{:x};LOAD_16(cpu->prefetch[0],off+{},cpu->memory.activeRegion);LOAD_16(cpu->prefetch[1],off+{},cpu->memory.activeRegion);goto p{next:x};}}}}",
        next + 2,
        2 * len,
        2 * len + 2
    )?;
    Ok(())
}

/// A page absent from the compiled set stays cold while executing *any*
/// instruction on that page. Only redispatch on a page crossing or event.
pub(super) fn dispatch(
    out: &mut String,
    thumb: bool,
    pages: impl Iterator<Item = u32>,
    phase: bool,
    threaded: bool,
) -> Result<()> {
    let entry = if phase {
        "if(skimWaitPhase(cpu))return;"
    } else {
        ""
    };
    let (mode, len) = if thumb { ("Thumb", 2) } else { ("Arm", 4) };
    writeln!(
        out,
        "void skim{mode}(struct ARMCore *cpu){{{entry}while(cpu->cycles<cpu->nextEvent){{uint32_t page=((uint32_t)cpu->gprs[ARM_PC]-{len}u)>>9;switch(page){{"
    )?;
    for page in pages {
        writeln!(out, "case {page}: jit_{mode}_{page:x}(cpu);break;")?;
    }
    if threaded {
        out.push_str("default: threadThumb(cpu,NULL);break;}}}\n");
        return Ok(());
    }
    writeln!(
        out,
        "default: do{{slow{mode}(cpu);}}while(cpu->cycles<cpu->nextEvent && (((uint32_t)cpu->gprs[ARM_PC]-{len}u)>>9)==page); break;}}}}}}"
    )?;
    Ok(())
}

/// IWRAM arithmetic is independent of the cartridge prefetch. Specialize
/// conditional operations too, retaining the ISA's exact S-bit definitions.
pub(super) fn arm_cost(op: u32) -> Option<u32> {
    if op >> 28 == 15 || op & 0x0c000000 != 0 {
        return None;
    }
    if op & 0x0ff0f0f0 == 0x90 && [0, 8, 16].iter().all(|s| (op >> s) & 15 != 15) {
        return Some(5);
    }
    if op & 0x0ff000f0 == 0x00200090 && [0, 8, 12, 16].iter().all(|s| (op >> s) & 15 != 15) {
        return Some(6);
    }
    let alu = (op >> 21) & 15;
    if ((8..=11).contains(&alu) && (op & (1 << 20) == 0 || op & 0xf000 != 0))
        || (op >> 12) & 15 == 15
        || (op >> 16) & 15 == 15
    {
        return None;
    }
    if op & 0x02000000 != 0 {
        return Some(1);
    }
    if op & 15 == 15 {
        return None;
    }
    if op & 0x10 == 0 {
        return Some(1);
    }
    if op & 0x80 == 0 && op >> 8 & 15 != 15 {
        return Some(2);
    }
    None
}

pub(super) fn arm(out: &mut String, b: &BTreeMap<u32, u32>, pc: u32) -> Result<()> {
    if pc >> 24 != 3 {
        return Ok(());
    }
    if b.get(&(pc - 4)).is_some_and(|&x| arm_cost(x).is_some())
        && !b.iter().any(|(&a, &o)| next_pc(a, o, false) == Some(pc))
    {
        return Ok(());
    }
    let ops = (0..20)
        .map_while(|i| {
            b.get(&(pc + 4 * i))
                .copied()
                .filter(|&op| arm_cost(op).is_some())
        })
        .collect::<Vec<_>>();
    let next = pc + ops.len() as u32 * 4;
    if ops.len() < 3
        || !b.contains_key(&next)
        || (next & 0x7fff) > 0x7ff8
        || (pc & 0x7fff) > (next & 0x7fff)
    {
        return Ok(());
    }
    let bound = ops.iter().map(|&o| arm_cost(o).unwrap()).sum::<u32>();
    writeln!(
        out,
        "{{static const uint32_t ins[]={{ {} }};",
        ops[2..]
            .iter()
            .map(|o| format!("0x{o:x}u"))
            .collect::<Vec<_>>()
            .join(",")
    )?;
    writeln!(
        out,
        "if(cpu->memory.activeMask==0x7ffc && cpu->memory.activeSeqCycles32==0 && cpu->memory.activeNonseqCycles32==0 && ((struct GBA*)cpu->master)->memory.activeRegion==REGION_WORKING_IRAM && cpu->nextEvent-cpu->cycles>={bound} && cpu->prefetch[1]==0x{:x}u && !memcmp((const uint8_t*)cpu->memory.activeRegion+{},ins,sizeof(ins))){{",
        ops[1],
        (pc & 0x7fff) + 8
    )?;
    for op in ops {
        let cond = op >> 28;
        if cond != 14 {
            writeln!(out, "if(ARMTestCondition(cpu,{cond})){{")?;
        }
        if matches!(arm_cost(op), Some(5 | 6)) {
            let accum = if op & 0x00200000 != 0 {
                format!("+(uint32_t)cpu->gprs[{}]", (op >> 12) & 15)
            } else {
                String::new()
            };
            writeln!(
                out,
                "{{uint32_t x=cpu->gprs[{}], t=x^(0u-(x>>31));cpu->cycles+={}+(t>255)+(t>65535)+(t>16777215);cpu->gprs[{}]=(uint32_t)cpu->gprs[{}]*x{accum};}}",
                (op >> 8) & 15,
                if accum.is_empty() { 2 } else { 3 },
                (op >> 16) & 15,
                op & 15
            )?;
        } else {
            let idx = ((op >> 16) & 4080) | ((op >> 4) & 15);
            writeln!(out, "_armTable[{idx}](cpu,0x{op:x}u);")?;
        }
        if cond != 14 {
            writeln!(out, "}}else ++cpu->cycles;")?;
        }
    }
    writeln!(
        out,
        "cpu->gprs[ARM_PC]=0x{:x};LOAD_32(cpu->prefetch[0],{},cpu->memory.activeRegion);LOAD_32(cpu->prefetch[1],{},cpu->memory.activeRegion);goto p{next:x};}}}}",
        next + 4,
        next & 0x7fff,
        (next + 4) & 0x7fff
    )?;
    Ok(())
}

#[test]
fn no_hidden_effects() {
    for op in [
        0x4340, 0x4770, 0x46f8, 0x4687, 0x4900, 0x6000, 0xc001, 0xd001, 0xdf00,
    ] {
        assert_eq!(thumb_cost(op), None);
    }
    for op in [
        0xe12fff10, 0xe121f000, 0xe10f0000, 0xe5923004, 0xe082f003, 0xe08f1003, 0xe0120193,
        0xe1a0f00e, 0xe1d100d0,
    ] {
        assert_eq!(arm_cost(op), None);
    }
    assert_eq!(arm_cost(0xe0020193), Some(5));
    assert_eq!(arm_cost(0xe0224193), Some(6));
    assert_eq!(arm_cost(0x10921003), Some(1));
}
