//! Lower a linear loop to one host loop, with an exact safe-point exit at
//! *every* instruction. No cartridge addresses or opcodes are compiled in
//! here. The matcher works equally on artificial test instruction streams.
use super::{Result, burst, is_poll, next_pc};
use std::{collections::BTreeMap, fmt::Write};

// Thumb DATA transfers that cannot change instruction set, route to a PC
// register, or alias the instruction stream on the successful path.
struct Transfer {
    load: bool,
    size: u32,
    dst: u32,
    addr: String,
    signed: bool,
}
fn transfer(op: u32, pc: u32) -> Option<Transfer> {
    let dest = (op >> 8) & 7;
    let low = op & 7;
    let rn = (op >> 3) & 7;
    let imm5 = (op >> 6) & 31;
    let (load, size, dst, addr, signed) = match op {
        0x4800..=0x4fff => (
            true,
            4,
            dest,
            format!("{}u", ((pc + 4) & !3) + (op & 255) * 4),
            false,
        ),
        0x5000..=0x5fff => {
            let k = (op >> 9) & 7;
            let size = [4, 2, 1, 1, 4, 2, 1, 2][k as usize];
            (
                k >= 3,
                size,
                low,
                format!(
                    "(uint32_t)cpu->gprs[{rn}]+(uint32_t)cpu->gprs[{}]",
                    (op >> 6) & 7
                ),
                k == 3 || k == 7,
            )
        }
        0x6000..=0x8fff => {
            let size = match op >> 12 {
                6 => 4,
                7 => 1,
                _ => 2,
            };
            (
                op & 0x800 != 0,
                size,
                low,
                format!("(uint32_t)cpu->gprs[{rn}]+{}u", imm5 * size),
                false,
            )
        }
        0x9000..=0x9fff => (
            op & 0x800 != 0,
            4,
            dest,
            format!("(uint32_t)cpu->gprs[ARM_SP]+{}u", (op & 255) * 4),
            false,
        ),
        _ => return None,
    };
    Some(Transfer {
        load,
        size,
        dst,
        addr,
        signed,
    })
}

fn emit_mem(out: &mut String, t: &Transfer, pc: u32) -> Result<()> {
    let Transfer {
        load,
        size,
        dst,
        addr,
        signed,
    } = t;
    let bits = size * 8;
    let timing = bits.max(16);
    let fail = format!(
        "{{cpu->gprs[ARM_PC]=0x{:x}u;LOAD_16(cpu->prefetch[0],0x{:x}u,m->rom);LOAD_16(cpu->prefetch[1],0x{:x}u,m->rom);goto fallback;}}",
        pc + 2,
        pc & 0xffffff,
        (pc & 0xffffff) + 2
    );
    let cast = if *signed {
        format!("(int{bits}_t)")
    } else {
        String::new()
    };
    writeln!(out, "{{uint32_t a={addr},r=a>>24;uint8_t *p;")?;
    if *size != 1 {
        writeln!(out, "if(a&{}u){fail}", size - 1)?;
    }
    if *load {
        writeln!(
            out,
            "if(r==REGION_CART0 && (a&0xffffffu)+{size}u<=m->romSize){{p=(uint8_t*)m->rom+(a&0xffffffu);cpu->cycles+=3+nonseq+m->waitstatesNonseq{timing}[REGION_CART0];}}else"
        )?;
    }
    let base = if *load { 2 } else { 1 };
    // Model GBAMemoryStall for s=1 directly. Given a prefetch of n cycles,
    // up to n-1 halfwords can fill the available buffer, with a minimum of
    // one. This changes both the load's elapsed cycles and later overlaps.
    writeln!(out,"{{int wait={base};if(r==REGION_WORKING_IRAM){{p=(uint8_t*)m->iwram+(a&0x7fffu);}}
        else if(r==REGION_WORKING_RAM){{p=(uint8_t*)m->wram+(a&0x3ffffu);wait+=m->waitstatesNonseq{timing}[REGION_WORKING_RAM];}}
        else {fail}
        uint32_t d=m->lastPrefetchedPc-0x{:x}u;int old=d<16?d>>1:0;
        int count=wait<=2?1:wait-1;if(count>8-old)count=8-old;
        m->lastPrefetchedPc=0x{:x}u+2*(count+old-1);
        cpu->cycles+=wait>count+1?1+wait-count:2;}}",pc+4,pc+4)?;
    if *load {
        writeln!(
            out,
            "uint{bits}_t v;memcpy(&v,p,{size});cpu->gprs[{dst}]={cast}v;}}"
        )?;
    } else {
        writeln!(
            out,
            "uint{bits}_t v=cpu->gprs[{dst}];memcpy(p,&v,{size});}}"
        )?;
    }
    Ok(())
}

pub(super) fn thumb(out: &mut String, block: &BTreeMap<u32, u32>, start: u32) -> Result<bool> {
    if start >> 24 != 8 {
        return Ok(false);
    }
    let mut mem = 0;
    let mut end = start;
    let branch = loop {
        let Some(&op) = block.get(&end) else {
            return Ok(false);
        };
        if end - start > 80 {
            return Ok(false);
        }
        if next_pc(end, op, true) == Some(start) {
            break op;
        }
        if transfer(op, end).is_some() {
            mem += 1;
        } else if burst::thumb_cost(op).is_none() {
            return Ok(false);
        }
        end += 2;
    };
    if mem == 0 || end - start < 6 || is_poll(block, end, start) || end & 0xffffff > 0xfffff8 {
        return Ok(false);
    }
    let ops = (start..=end)
        .step_by(2)
        .map(|a| format!("0x{:x}u", block[&a]))
        .collect::<Vec<_>>()
        .join(",");
    let guard = block[&(start + 2)];
    let off = start & 0xffffff;
    let after = end + 2;
    let predicate = if branch >= 0xe000 {
        "1".to_string()
    } else {
        format!("ARMTestCondition(cpu,{})", (branch >> 8) & 15)
    };
    writeln!(
        out,
        r#"{{static const uint16_t hot[]={{{ops}}};
    struct GBA *g=(struct GBA*)cpu->master;struct GBAMemory *m=&g->memory;
    int nonseq=cpu->memory.activeNonseqCycles16;
    if(cpu->prefetch[1]==0x{guard:x}u && cpu->memory.activeSeqCycles16==1 && cpu->cpsr.t && m->prefetch &&
       m->activeRegion==REGION_CART0 && cpu->memory.activeRegion==m->rom &&
       (cpu->memory.activeMask&0xfffffe)==0xfffffe && m->romSize>={size}u &&
       g->idleOptimization<IDLE_LOOP_DETECT && (g->idleOptimization<IDLE_LOOP_REMOVE || g->idleLoop!=0x{start:x}u) &&
       cpu->memory.load8==GBALoad8 && cpu->memory.load16==GBALoad16 && cpu->memory.load32==GBALoad32 &&
       cpu->memory.store8==GBAStore8 && cpu->memory.store16==GBAStore16 && cpu->memory.store32==GBAStore32 &&
       !memcmp((const uint8_t*)m->rom+{off},hot,sizeof(hot))){{
        uint32_t exitPc;
        for(;;){{"#,
        size = (end & 0xffffff) + 6
    )?;
    // Every side exit reconstructs the two-stage pipeline from guarded,
    // immutable code. The only successful stores target work RAM.
    for addr in (start..end).step_by(2) {
        let op = block[&addr];
        if let Some(t) = transfer(op, addr) {
            emit_mem(out, &t, addr)?;
        } else {
            writeln!(out, "_thumbTable[{}](cpu,0x{op:x}u);", op >> 6)?;
        }
        writeln!(
            out,
            "if(cpu->cycles>=cpu->nextEvent){{exitPc=0x{:x}u;break;}}",
            addr + 2
        )?;
    }
    writeln!(
        out,
        r#"cpu->cycles+=2;
        if(!({predicate})){{exitPc=0x{after:x}u;break;}}
        cpu->cycles+=3+nonseq;g->lastJump=0x{start:x}u;m->lastPrefetchedPc=0;
        if(cpu->cycles>=cpu->nextEvent){{exitPc=0x{start:x}u;break;}}
        }}
        cpu->gprs[ARM_PC]=exitPc+2;
        LOAD_16(cpu->prefetch[0],exitPc-BASE_CART0,m->rom);
        LOAD_16(cpu->prefetch[1],exitPc+2-BASE_CART0,m->rom);
        return;
    }}}}"#
    )?;
    Ok(true)
}

include!("regions.rs");

#[test]
fn operand_shapes() {
    for op in 0..=65535 {
        if let Some(t) = transfer(op, 0x8000000) {
            assert!(t.dst < 8);
            assert!(matches!(t.size, 1 | 2 | 4));
            assert!(!t.signed || t.load);
            assert!(burst::thumb_cost(op).is_none());
        }
    }
}
