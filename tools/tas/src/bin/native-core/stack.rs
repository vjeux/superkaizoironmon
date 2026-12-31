//! Pin common subroutine mechanics to the standalone mGBA GBA backend.
//! Avoid a full region switch on intra-bank calls, and specialize multiple
//! register transfers when the entire frame is inside internal work RAM.
use super::Result;

const FAST: &str = r#"
#include <mgba/internal/gba/gba.h>
static inline int32_t localThumbJump(struct ARMCore *c){
    struct GBA *g=(struct GBA*)c->master;
    struct GBAMemory *m=&g->memory;
    uint32_t a=(uint32_t)c->gprs[ARM_PC]&~1u;
    // Same observable bookkeeping as a same-bank GBASetActiveRegion.
    // If idle tracking could be invoked let the original handler do it.
    if((a>>24)==REGION_CART0 && m->activeRegion==REGION_CART0 &&
       (a-BASE_CART0)<m->romSize && c->cpsr.t &&
       g->idleOptimization<IDLE_LOOP_DETECT &&
       (g->idleOptimization<IDLE_LOOP_REMOVE || a!=g->idleLoop)){
        g->lastJump=a;m->lastPrefetchedPc=0;
        c->memory.activeMask|=2;
        LOAD_16(c->prefetch[0],a&c->memory.activeMask,c->memory.activeRegion);
        LOAD_16(c->prefetch[1],(a+2)&c->memory.activeMask,c->memory.activeRegion);
        c->gprs[ARM_PC]=a+2;
        return 2+c->memory.activeNonseqCycles16+c->memory.activeSeqCycles16;
    }
    return ThumbWritePC(c);
}
static inline uint32_t localStack(struct ARMCore *c,uint32_t base,unsigned mask,enum LSMDirection dir,int *cost,bool load){
    struct GBAMemory *m=&((struct GBA*)c->master)->memory;
    unsigned count=__builtin_popcount(mask);
    unsigned bytes=count*4;
    uint32_t start=dir==LSM_DB?base-bytes:base;
    if(mask && !(start&3) && start-BASE_WORKING_IRAM<=SIZE_WORKING_IRAM-bytes &&
       (dir==LSM_DB||dir==LSM_IA) && (load || !(mask&(1u<<ARM_PC))) &&
       c->memory.loadMultiple==GBALoadMultiple && c->memory.storeMultiple==GBAStoreMultiple &&
       m->waitstatesSeq32[REGION_WORKING_IRAM]==m->waitstatesNonseq32[REGION_WORKING_IRAM]){
        uint32_t *words=m->iwram+((start-BASE_WORKING_IRAM)>>2);
        for(unsigned bits=mask;bits;bits&=bits-1){
            unsigned reg=__builtin_ctz(bits);
            if(load)c->gprs[reg]=*words++;else *words++=c->gprs[reg];
        }
        // Loads including PC must call stall after the loaded value is visible.
        *cost+=c->memory.stall(c,count+load);
        return dir==LSM_DB?start:base+bytes;
    }
    return load ? c->memory.loadMultiple(c,base,mask,dir,cost)
                : c->memory.storeMultiple(c,base,mask,dir,cost);
}
#define skim_loadMultiple(C,A,M,D,W) localStack(C,A,M,D,W,true)
#define skim_storeMultiple(C,A,M,D,W) localStack(C,A,M,D,W,false)
"#;
pub(super) fn prepare(s: &str) -> Result<String> {
    let needle = "cpu->memory. LS ## Multiple(cpu,";
    if s.matches(needle).count() != 1 || !s.contains("ThumbWritePC(cpu)") {
        return Err("different Thumb memory macros".into());
    }
    let mut s = s
        .replace(needle, "skim_ ## LS ## Multiple(cpu,")
        .replace("ThumbWritePC(cpu)", "localThumbJump(cpu)");
    let at = s
        .find("#define THUMB_ADDITION_S")
        .ok_or("missing Thumb ISA body")?;
    s.insert_str(at, FAST);
    Ok(s)
}
