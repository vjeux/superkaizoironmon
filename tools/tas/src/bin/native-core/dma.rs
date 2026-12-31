//! Coalesce the unobservable interior of a DMA transfer into the next
//! service call. Retain the first (nonsequential) and final beats and all
//! callbacks that can race a transfer. Never batch FIFO or device I/O.
use super::{Result, save, source};
use std::path::Path;

const TEST_RENDERER: &str = r#"
// No side effects from palette/VRAM/OAM writes in this renderer only.
bool skimDummyVideo(const struct GBAVideoRenderer *r) {
    return r && !r->cache && r->writeVRAM == GBAVideoDummyRendererWriteVRAM
        && r->writePalette == GBAVideoDummyRendererWritePalette
        && r->writeOAM == GBAVideoDummyRendererWriteOAM;
}
"#;
const BODY: &str = r#"
extern bool skimDummyVideo(const struct GBAVideoRenderer *);
static inline void skimCoalesce(struct GBA *g, struct GBADMA *d, struct mTiming *t){
    // Only after the first beat, with the guest already blocked and no
    // other pending channel. A tie with any other event belongs to mTiming.
    if(d->nextCount < 4 || d->nextCount >= d->count || !g->cpuBlocked || g->earlyExit ||
       !t->root || t->reroot || *t->relativeCycles || t->masterCycles!=d->when)return;
    unsigned w=2u<<GBADMARegisterGetWidth(d->reg);
    uint32_t src=d->nextSource, dst=d->nextDest, sr=src>>24, dr=dst>>24;
    if(((src|dst)&(w-1)) || (dr!=REGION_VRAM && dr!=REGION_PALETTE_RAM && dr!=REGION_OAM))return;
    unsigned step=GBADMARegisterGetSrcControl(d->reg), out=GBADMARegisterGetDestControl(d->reg);
    if((out!=GBA_DMA_INCREMENT && out!=GBA_DMA_INCREMENT_RELOAD) ||
       (step!=GBA_DMA_INCREMENT && step!=GBA_DMA_FIXED))return;
    struct ARMCore *cpu=g->cpu;
    if(w==4 ? (cpu->memory.load32!=GBALoad32 || cpu->memory.store32!=GBAStore32)
            : (cpu->memory.load16!=GBALoad16 || cpu->memory.store16!=GBAStore16))return;
    struct GBAMemory *m=&g->memory;
    for(int i=0;i<4;i++)if(&m->dma[i]!=d && m->dma[i].nextCount && GBADMARegisterIsEnable(m->dma[i].reg))return;
    if(!skimDummyVideo(g->video.renderer))return;
    const uint8_t *from; unsigned srcEnd;
    switch(sr){
    case REGION_WORKING_RAM:from=(uint8_t*)m->wram;srcEnd=SIZE_WORKING_RAM;break;
    case REGION_WORKING_IRAM:from=(uint8_t*)m->iwram;srcEnd=SIZE_WORKING_IRAM;break;
    case REGION_CART0:from=(uint8_t*)m->rom;srcEnd=m->romSize;step=GBA_DMA_INCREMENT;break;
    default:return;
    }
    uint8_t *to; unsigned dstEnd;
    switch(dr){
    case REGION_VRAM:to=(uint8_t*)g->video.vram;dstEnd=SIZE_VRAM;break;
    case REGION_OAM:to=(uint8_t*)g->video.oam.raw;dstEnd=SIZE_OAM;break;
    default:to=(uint8_t*)g->video.palette;dstEnd=SIZE_PALETTE_RAM;break;
    }
    const char *seq=w==4?m->waitstatesSeq32:m->waitstatesSeq16;
    int period=2+seq[sr]+seq[dr];
    int32_t gap=(int32_t)(t->root->when-d->when);
    if(period<=0 || gap<=period*2)return;
    unsigned n=(gap-1)/period;
    if(n>=(unsigned)d->nextCount)n=d->nextCount-1;
    // Include the next (ordinary) transfer in the range proof. Its bus
    // effects replace those of the elided beats before anything observes it.
    unsigned bytes=w*n, a=src&0xffffff, b=dst&0xffffff;
    if(b+bytes+w>dstEnd || a+(step==GBA_DMA_FIXED?0:bytes)+w>srcEnd || a+bytes+w>0x1000000)return;
    if(step==GBA_DMA_FIXED){
        if(w==4){uint32_t v;memcpy(&v,from+a,4);for(unsigned i=0;i<n;i++)memcpy(to+b+4*i,&v,4);}
        else{uint16_t v;memcpy(&v,from+a,2);for(unsigned i=0;i<n;i++)memcpy(to+b+2*i,&v,2);}
    }else{
        memcpy(to+b,from+a,bytes);d->nextSource+=bytes;
    }
    d->nextDest+=bytes;d->nextCount-=n;d->when+=n*period;
}
"#;

pub(super) fn prepare(p: &Path, enabled: bool) -> Result<()> {
    let file = "src/gba/video.c";
    let mut video = source(p, file)?;
    if enabled {
        video.push_str(TEST_RENDERER);
    }
    save(p, file, &video)?;
    let file = "src/gba/dma.c";
    let mut dma = source(p, file)?;
    if enabled {
        let pos = dma
            .find("void _dmaEvent(struct mTiming* timing, void* context, uint32_t cyclesLate) {")
            .ok_or("missing DMA callback")?;
        dma.insert_str(pos, BODY);
        let gate = "\t\tGBADMAService(gba, memory->activeDMA, dma);";
        let pos = dma.find(gate).ok_or("missing DMA service")?;
        dma.insert_str(
            pos,
            "\t\tif (!cyclesLate) skimCoalesce(gba, dma, timing);\n",
        );
    }
    save(p, file, &dma)
}

#[test]
fn horizon_excludes_competitors() {
    for period in 2..=30 {
        for gap in 1..=256 {
            for left in [4, 5, 16, 48, 256, 65536] {
                let n = ((gap - 1) / period).min(left - 1);
                assert!(n * period < gap && n < left);
                assert!(n + 1 == left || (n + 1) * period >= gap);
            }
        }
    }
}
