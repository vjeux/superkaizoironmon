//! Fast paths for the standalone GBA core. Do not use with debugger hooks,
//! interposition or other boards. Pinned mGBA callbacks handle everything
//! except aligned CPU data accesses to ordinary work RAM and in-bounds ROM.
use super::Result;
use std::fmt::Write;

const HEADER: &str = r#"
#include <mgba/internal/gba/gba.h>
// Same prefetch state transition as GBAMemoryStall. In the common one-cycle
// ROM setting the loop can be solved exactly: one halfword for each cycle
// after the first, capped by the unoccupied part of the 8-halfword buffer.
static inline int skimWait(struct ARMCore *c,struct GBAMemory *m,int n){
    if(m->activeRegion<REGION_CART0 || !m->prefetch)return n;
    if(c->memory.activeSeqCycles16!=1)return c->memory.stall(c,n);
    uint32_t pc=c->gprs[ARM_PC],distance=m->lastPrefetchedPc-pc;
    int outstanding=distance<16 ? (int)(distance>>1) : 0;
    int count=n>2?n-1:1;
    if(count>8-outstanding)count=8-outstanding;
    m->lastPrefetchedPc=pc+2*(outstanding+count-1);
    return (n>count+1?n-count:1)-(int)c->memory.activeNonseqCycles16;
}
"#;

pub fn specialize(source: &str) -> Result<String> {
    let mut s = source.to_owned();
    let mut helpers = HEADER.to_string();
    for bits in [8, 16, 32] {
        let width = bits / 8;
        let timing = bits.max(16);
        let align = width - 1;
        for load in [true, false] {
            let kind = if load { "load" } else { "store" };
            let action = format!("{kind}{bits}");
            let name = format!("skim_{action}");
            let needle = format!("cpu->memory.{action}(cpu,");
            if !s.contains(&needle) {
                return Err(format!("missing {needle}").into());
            }
            s = s.replace(&needle, &format!("{name}(cpu,"));
            let ret = if load { "uint32_t" } else { "void" };
            let arg = if load {
                String::new()
            } else {
                format!("int{bits}_t v,")
            };
            let extra = if load { 2 } else { 1 };
            let pass = if load { "" } else { "v," };
            let target = if load { "Load" } else { "Store" };
            writeln!(helpers,"static inline {ret} {name}(struct ARMCore *c,uint32_t a,{arg}int *cycles){{
                struct GBAMemory *m=&((struct GBA*)c->master)->memory;
                unsigned r=a>>24;
                if(c->memory.{action}==GBA{target}{bits} && !(a&{align}) && cycles){{
                if(r==REGION_WORKING_IRAM || r==REGION_WORKING_RAM){{
                    uint8_t *p; int n={extra};
                    if(r==REGION_WORKING_IRAM){{p=(uint8_t*)m->iwram+(a&(SIZE_WORKING_IRAM-1));}}
                    else{{p=(uint8_t*)m->wram+(a&(SIZE_WORKING_RAM-1));n+=m->waitstatesNonseq{timing}[REGION_WORKING_RAM];}}")?;
            if load {
                writeln!(
                    helpers,
                    "uint{bits}_t v;memcpy(&v,p,{width});*cycles+=skimWait(c,m,n);return v;"
                )?;
            } else {
                writeln!(
                    helpers,
                    "memcpy(p,&v,{width});*cycles+=skimWait(c,m,n);return;"
                )?;
            }
            helpers.push_str("}\n");
            if load {
                writeln!(
                    helpers,
                    "if(r==REGION_CART0 && (a&(SIZE_CART0-1))+{width}<=m->romSize){{
                    uint{bits}_t v;memcpy(&v,(const uint8_t*)m->rom+(a&(SIZE_CART0-1)),{width});
                    *cycles+=2+m->waitstatesNonseq{timing}[REGION_CART0];return v;}}"
                )?;
            }
            writeln!(helpers, "}}return c->memory.{action}(c,a,{pass}cycles);}}")?;
        }
    }
    // Put the helpers after the existing includes, before the first macro.
    let at = s.find("#define ").ok_or("no ISA macro definitions")?;
    s.insert_str(at, &helpers);
    Ok(s)
}

#[test]
fn one_cycle_prefetch_matches_bounded_loop() {
    for dist in 0..=32u32 {
        for wait in 1..=40i32 {
            for nonseq in 1..=8 {
                let existing = if dist < 16 { dist >> 1 } else { 0 } as i32;
                let slots = 8 - existing;
                let mut stall = 2;
                let mut loaded = 1;
                while stall < wait && loaded < slots {
                    stall += 1;
                    loaded += 1;
                }
                let reference = wait.max(stall) - nonseq - (stall - 1);
                let count = (wait - 1).clamp(1, slots);
                assert_eq!(loaded, count);
                assert_eq!(reference, (wait - count).max(1) - nonseq);
            }
        }
    }
}
