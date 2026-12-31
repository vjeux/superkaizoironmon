//! Turn a proven five-stage, read-only wait loop into a closed-form state
//! transition between *individual* hardware events. No jumping over IRQs,
//! no assumption that two hardware events see the same RAM or ROM.
use super::{Result, is_poll};
use std::{collections::BTreeMap, fmt::Write};

/// Return a helper only if the selected page contains a recognized back edge.
/// `is_poll` validates the full opcode classes, operands and branch target.
pub(super) fn generate(pages: &BTreeMap<u32, BTreeMap<u32, u32>>) -> Result<Option<String>> {
    let mut out = String::new();
    for block in pages.values() {
        for &t in block.keys() {
            if !is_poll(block, t + 8, t) {
                continue;
            }
            let tmp = block[&t] & 7;
            let dst = block[&(t + 2)] & 7;
            let ins = (0..5)
                .map(|i| format!("0x{:x}u", block[&(t + 2 * i)]))
                .collect::<Vec<_>>()
                .join(",");
            writeln!(
                out,
                r#"
static inline bool skimWaitPhase(struct ARMCore *c) {{
    const unsigned start=0x{t:x}u;
    unsigned address=(uint32_t)c->gprs[ARM_PC]-2;
    if(address-start>8 || (address&1) || c->gprs[2]!=0x030030f0 || c->gprs[3]!=1)return false;
    struct GBA *g=(struct GBA*)c->master;
    struct GBAMemory *m=&g->memory;
    if(!c->cpsr.t || m->activeRegion!=REGION_CART0 || c->memory.activeRegion!=m->rom ||
       (c->memory.activeMask & 0xffe)!=0xffe || (start-BASE_CART0+12)>m->romSize ||
       g->idleOptimization>=IDLE_LOOP_DETECT || (g->idleOptimization>=IDLE_LOOP_REMOVE && g->idleLoop==start) ||
       c->memory.load16!=GBALoad16)return false;
    static const uint16_t ops[5]={{{ins}}};
    const uint8_t *code=(const uint8_t*)m->rom+(start-BASE_CART0);
    uint16_t pair[2];memcpy(pair,code+(address-start),4);
    if(pair[0]!=c->prefetch[0] || pair[1]!=c->prefetch[1] || memcmp(code,ops,sizeof(ops)))return false;
    unsigned phase=(address-start)/2;
    uint32_t value;LOAD_16(value,((unsigned)c->gprs[2]+28)&(SIZE_WORKING_IRAM-2),m->iwram);
    // Check the *previous* iteration's pending predicate if we resumed in
    // the middle. In particular an IRQ may have changed the tested flag.
    if((value&1) || (phase && c->gprs[{tmp}]!=(int32_t)value) ||
       (phase==2 && c->gprs[{dst}]!=1) || (phase>=3 && c->gprs[{dst}]!=0) ||
       (phase==4 && !c->cpsr.z)) return false;
    const int s=c->memory.activeSeqCycles16,n=c->memory.activeNonseqCycles16;
    if(s<1 || s>8 || n<1 || n>8)return false;
    const int step=1+s,load=m->prefetch?step:3+n;
    const int period=load+4*step+2+s+n;
    const int gap=c->nextEvent-c->cycles;
    if(gap<2*period || gap>INT_MAX-2*period)return false;
    int end=(gap+(phase?load+((int)phase-1)*step:0))%period;
    // The event handler sees the first instruction boundary at or after
    // the deadline. At least one full loop has reset arithmetic flags.
    int limit=0;unsigned k=0;
    if(end>0){{
        if(end<=load){{limit=load;k=1;}}
        else if(end<=load+step){{limit=load+step;k=2;}}
        else if(end<=load+2*step){{limit=load+2*step;k=3;}}
        else if(end<=load+3*step){{limit=load+3*step;k=4;}}
        else limit=period;
    }}
    c->cycles=c->nextEvent+(limit-end);
    g->lastJump=start;
    m->lastPrefetchedPc=(m->prefetch && k)?start+4:0;
    c->gprs[{tmp}]=value;c->gprs[{dst}]=k==2;
    c->cpsr.flags=k==2?0:k==3?0x40:0x60;
    c->gprs[ARM_PC]=start+2*k+2;
    c->prefetch[0]=ops[k];LOAD_16(c->prefetch[1],2*k+2,code);
    return true;
}}
"#
            )?;
            return Ok(Some(out));
        }
    }
    Ok(None)
}

#[test]
fn backwards_and_forwards_rounding() {
    for s in [1, 2, 4, 8] {
        for n in [2, 3, 4, 8] {
            for load in [s + 1, n + 3] {
                let steps = [load, s + 1, s + 1, s + 1, 3 + 2 * s + n];
                let period = steps.iter().sum::<i32>();
                for phase in 0..5 {
                    for gap in 2 * period..=4 * period {
                        let (mut p, mut elapsed) = (phase, 0);
                        while elapsed < gap {
                            elapsed += steps[p];
                            p = (p + 1) % 5;
                        }
                        let end = (steps[..phase].iter().sum::<i32>() + gap) % period;
                        let mut bound = 0;
                        let mut count = 0;
                        while bound < end {
                            bound += steps[count];
                            count += 1;
                        }
                        assert_eq!((p, elapsed - gap), (count % 5, bound - end));
                    }
                }
            }
        }
    }
}
