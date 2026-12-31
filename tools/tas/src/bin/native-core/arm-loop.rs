//! Whole-loop compiler for hot IWRAM. Machine state is materialized at every
//! event or unsupported operation, not continuously reloaded and decoded.
//! No profile-derived address, guest code, or RAM values are stored here.
use super::{Result, burst, next_pc};
use std::{
    collections::{BTreeMap, BTreeSet},
    fmt::Write,
};

#[derive(Debug)]
struct Transfer {
    base: u32,
    reg: u32,
    load: bool,
    width: u32,
    signed: bool,
    offset: String,
    pre: bool,
    update: bool,
}
fn decode(x: u32) -> Option<Transfer> {
    let base = x >> 16 & 15;
    let reg = x >> 12 & 15;
    let load = x >> 20 & 1 != 0;
    let pre = x >> 24 & 1 != 0;
    let writeback = x >> 21 & 1 != 0;
    let update = writeback || !pre;
    if base == 15 || reg == 15 || (!pre && writeback) || (reg == base && update) {
        return None;
    }
    let rm = x & 15;
    let (width, signed, off) = if x & 0x0c000000 == 0x04000000 {
        let width = if x >> 22 & 1 == 0 { 4 } else { 1 };
        let off = if x >> 25 & 1 == 0 {
            format!("{}u", x & 0xfff)
        } else {
            if x & 0x70 != 0 || rm == 15 {
                return None;
            }
            format!("((uint32_t)cpu->gprs[{rm}]<<{})", x >> 7 & 31)
        };
        (width, false, off)
    } else if x & 0x0e000090 == 0x90 {
        let (size, signed) = match x >> 5 & 3 {
            1 => (2, false),
            2 if load => (1, true),
            3 if load => (2, true),
            _ => return None,
        };
        let off = if x >> 22 & 1 != 0 {
            format!("{}u", (x >> 4 & 0xf0) | rm)
        } else {
            if rm == 15 || x & 0xf00 != 0 {
                return None;
            }
            format!("(uint32_t)cpu->gprs[{rm}]")
        };
        (size, signed, off)
    } else {
        return None;
    };
    let offset = if x >> 23 & 1 != 0 {
        format!("+{off}")
    } else {
        format!("-{off}")
    };
    Some(Transfer {
        base,
        reg,
        load,
        width,
        signed,
        offset,
        pre,
        update,
    })
}

fn mem(out: &mut String, t: Transfer, pc: u32) -> Result<()> {
    let Transfer {
        base,
        reg,
        load,
        width,
        signed,
        offset,
        pre,
        update,
    } = t;
    let bits = 8 * width;
    let wait = bits.max(16);
    let halt = format!("{{stop=0x{pc:x}u;goto materialize;}}");
    let next = if update || pre {
        format!("(uint32_t)cpu->gprs[{base}]{offset}")
    } else {
        "0".into()
    };
    let addr = if pre {
        "incremented".to_string()
    } else {
        format!("(uint32_t)cpu->gprs[{base}]")
    };
    writeln!(
        out,
        "{{uint32_t incremented={next},a={addr},region=a>>24; uint8_t *p; int wait=0;"
    )?;
    if width > 1 {
        writeln!(out, "if(a&{}u){halt}", width - 1)?;
    }
    writeln!(out, "if(region==REGION_WORKING_IRAM){{")?;
    // Exclude stores to the code interval and its two pipeline successors.
    if !load {
        writeln!(out, "if((a&0x7fff)>=lo && (a&0x7fff)<hi){halt}")?;
    }
    writeln!(
        out,
        "p=(uint8_t*)m->iwram+(a&0x7fff);}}else if(region==REGION_WORKING_RAM){{p=(uint8_t*)m->wram+(a&0x3ffff);wait=m->waitstatesNonseq{wait}[REGION_WORKING_RAM];}}"
    )?;
    if load {
        writeln!(
            out,
            "else if(region==REGION_CART0 && (a&0xffffffu)+{width}<=m->romSize){{p=(uint8_t*)m->rom+(a&0xffffff);wait=m->waitstatesNonseq{wait}[REGION_CART0];}}"
        )?;
    }
    writeln!(out, "else {halt}")?;
    if load {
        let ty = if signed { "int" } else { "uint" };
        writeln!(
            out,
            "{ty}{bits}_t v;memcpy(&v,p,{width});cpu->gprs[{reg}]=v;cpu->cycles+=3+wait;"
        )?;
    } else {
        writeln!(
            out,
            "uint{bits}_t v=cpu->gprs[{reg}];memcpy(p,&v,{width});cpu->cycles+=2+wait;"
        )?;
    }
    if update {
        writeln!(out, "cpu->gprs[{base}]=incremented;")?;
    }
    writeln!(out, "}}")?;
    Ok(())
}

#[path = "wide.rs"]
mod wide;
fn routine(
    out: &mut String,
    ops: &BTreeMap<u32, u32>,
    start: u32,
    end: u32,
    wide: bool,
) -> Result<()> {
    let array = (start..=end)
        .step_by(4)
        .map(|pc| format!("0x{:x}u", ops[&pc]))
        .collect::<Vec<_>>()
        .join(",");
    let inside = |a: u32| (start..=end).contains(&a);
    let destinations = ops
        .range(start..=end)
        .filter_map(|(&a, &op)| next_pc(a, op, false))
        .filter(|&t| inside(t))
        .collect::<BTreeSet<_>>();
    let low = start & 0x7fff;
    let high = (end & 0x7fff) + 12;
    let second = ops[&(start + 4)];
    writeln!(
        out,
        r#"
static bool loop_{start:x}(struct ARMCore *cpu) {{
    struct GBA *g=(struct GBA*)cpu->master;
    struct GBAMemory *m=&g->memory;
    enum {{lo={low},hi={high}}};
    static const uint32_t code[]={{{array}}};
    if(cpu->prefetch[1]!=0x{second:x}u || cpu->cpsr.t || cpu->memory.activeMask!=0x7ffc ||
       cpu->memory.activeRegion!=m->iwram || m->activeRegion!=REGION_WORKING_IRAM ||
       cpu->memory.activeSeqCycles32 || cpu->memory.activeNonseqCycles32 ||
       g->idleOptimization>=IDLE_LOOP_DETECT || (g->idleOptimization==IDLE_LOOP_REMOVE && (g->idleLoop-0x{start:x}u)<sizeof(code)) ||
       cpu->memory.load8!=GBALoad8 || cpu->memory.load16!=GBALoad16 || cpu->memory.load32!=GBALoad32 ||
       cpu->memory.store8!=GBAStore8 || cpu->memory.store16!=GBAStore16 || cpu->memory.store32!=GBAStore32 ||
       memcmp((const uint8_t*)m->iwram+lo,code,sizeof(code)))return false;
    uint32_t stop;int initial=cpu->cycles;
"#
    )?;
    if wide {
        wide::enter(out, ops, start, end)?;
    }
    for pc in (start..=end).step_by(4) {
        let op = ops[&pc];
        let cond = op >> 28;
        if destinations.contains(&pc) {
            writeln!(out, "step_{pc:x}:")?;
        }
        if !wide {
            writeln!(
                out,
                "if(cpu->cycles>=cpu->nextEvent){{stop=0x{pc:x}u;goto materialize;}}"
            )?;
        }
        if cond == 15 {
            writeln!(out, "++cpu->cycles;")?;
            continue;
        }
        if cond != 14 {
            writeln!(out, "if(ARMTestCondition(cpu,{cond})){{")?;
        }
        if let Some(t) = next_pc(pc, op, false).filter(|&a| inside(a)) {
            let horizon = if wide && t <= pc {
                format!("if(cpu->nextEvent-cpu->cycles<bound){{stop=0x{t:x}u;goto materialize;}}")
            } else {
                String::new()
            };
            writeln!(
                out,
                "g->lastJump=0x{t:x}u;m->lastPrefetchedPc=0;cpu->cycles+=3;{horizon}goto step_{t:x};"
            )?;
        } else if let Some(cost) = burst::arm_cost(op) {
            if cost >= 5 {
                let add = if cost == 6 {
                    format!("+(uint32_t)cpu->gprs[{}]", op >> 12 & 15)
                } else {
                    String::new()
                };
                writeln!(
                    out,
                    "{{uint32_t x=cpu->gprs[{}],z=x^(0u-(x>>31));cpu->cycles+={}+(z>255)+(z>65535)+(z>16777215);cpu->gprs[{}]=x*(uint32_t)cpu->gprs[{}]{add};}}",
                    op >> 8 & 15,
                    cost - 3,
                    op >> 16 & 15,
                    op & 15
                )?;
            } else if !wide || !wide::alu(out, op)? {
                let idx = ((op >> 16) & 4080) | ((op >> 4) & 15);
                writeln!(out, "_armTable[{idx}](cpu,0x{op:x}u);")?;
            }
        } else if let Some(t) = decode(op) {
            mem(out, t, pc)?;
        } else {
            writeln!(out, "stop=0x{pc:x}u;goto materialize;")?;
        }
        if cond != 14 {
            writeln!(out, "}}else ++cpu->cycles;")?;
        }
    }
    let flush = if wide { wide::EXIT } else { "" };
    writeln!(
        out,
        r#"stop=0x{:x}u;
materialize:
    {flush}
    cpu->gprs[ARM_PC]=stop+4;
    LOAD_32(cpu->prefetch[0],stop&0x7ffc,m->iwram);
    LOAD_32(cpu->prefetch[1],(stop+4)&0x7ffc,m->iwram);
    return cpu->cycles!=initial;
}}"#,
        end + 4
    )?;
    Ok(())
}

pub(super) fn emit(
    out: &mut String,
    pages: &BTreeMap<u32, BTreeMap<u32, u32>>,
    wide: bool,
) -> Result<BTreeSet<u32>> {
    let ops = pages
        .values()
        .flat_map(|b| b.iter())
        .filter(|&(&a, _)| a >> 24 == 3)
        .map(|(&a, &op)| (a, op))
        .collect::<BTreeMap<_, _>>();
    let mut ranges = BTreeMap::new();
    for (&pc, &op) in &ops {
        let Some(t) = next_pc(pc, op, false) else {
            continue;
        };
        if t >= pc
            || !(12..=224).contains(&(pc - t))
            || (t >> 15) != (pc >> 15)
            || (pc & 0x7fff) > 0x7ff4
            || pages.get(&(t >> 9)).is_none_or(|b| b.len() < 3)
        {
            continue;
        }
        if !(t..=pc).step_by(4).all(|i| ops.contains_key(&i)) {
            continue;
        }
        ranges.insert(t, pc);
    }
    for (&t, &pc) in &ranges {
        routine(out, &ops, t, pc, wide)?;
    }
    Ok(ranges.into_keys().collect())
}

#[test]
fn no_pc_unprivileged_or_swaps() {
    for op in [
        0xe592f000, 0xe59f0004, 0xe4922001, 0xe1020093, 0xe4b20004, 0xe79a010f,
    ] {
        assert!(decode(op).is_none());
    }
    assert!(decode(0xe1d200d0).unwrap().signed);
    assert!(decode(0xe4921004).unwrap().update);
}
