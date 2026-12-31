//! ROM-free differential test on two already-built libretro cores. Pass
//! the directory with the reference and the directory with the new core.
//! Each must contain an unstripped mgba_libretro.so from FAST.md.
use std::{env, process::Command};
const TEST: &str = r#"
#include <mgba/internal/gba/gba.h>
#include <mgba/core/timing.h>
#include <stdio.h>
#include <time.h>
static struct GBA g;
static struct ARMCore cpu;
static struct GBAVideoRenderer renderer;
static uint32_t ram[65536], iram[8192], cart[65536],vram[24576];
static uint32_t seed=123;
static uint32_t varied(void){seed=1664525*seed+1013904223;return seed;}
static int timed;
static void checkpoint(struct mTiming *t,void *ctx,uint32_t late){
    (void)ctx;
    if(timed)return;
    struct GBADMA *d=&g.memory.dma[3];
    uint32_t state[]={t->masterCycles,late,d->nextSource,d->nextDest,d->nextCount,d->when,g.bus,g.memory.dmaTransferRegister,g.dmaPC,g.cpuBlocked,d->reg};
    fwrite(state,sizeof(state),1,stdout);
    fwrite(vram,1024,1,stdout);fwrite(g.video.oam.raw,1024,1,stdout);fwrite(g.video.palette,1024,1,stdout);
}
int main(int argc,char **argv){
    (void)argv;timed=argc>1;
    cpu.master=(struct mCPUComponent*)&g; g.cpu=&cpu;
    GBAMemoryInit(&g);
    g.memory.wram=ram;g.memory.iwram=iram;g.memory.rom=cart;g.memory.romSize=sizeof(cart);g.video.vram=(uint16_t*)vram;
    GBAVideoDummyRendererCreate(&renderer);g.video.renderer=&renderer;
    GBADMAInit(&g);
    for(int i=0;i<65536;i++){ram[i]=varied();iram[i%8192]=varied();cart[i]=varied();}
    clock_t now=clock();
    for(int i=0;i<(timed?100000:5000);i++){
        struct mTiming *t=&g.timing;
        cpu.cycles=0;cpu.nextEvent=INT_MAX;
        mTimingInit(t,&cpu.cycles,&cpu.nextEvent);t->masterCycles=i%4?varied():UINT32_MAX-80;
        GBADMAReset(&g);g.cpuBlocked=false;
        struct GBADMA *d=&g.memory.dma[3];
        int width=i%2?4:2;
        d->reg=0x8000|(i%2<<10)|((i/2)%2<<8)|((i/4)%2?0:3<<5);
        d->count=d->nextCount=timed?256:4+varied()%240;
        d->nextSource=(i%3==0?BASE_WORKING_RAM:i%3==1?BASE_WORKING_IRAM:BASE_CART0)+(varied()&0x3ffc);
        d->nextDest=timed?BASE_VRAM:((i/3)%3==0?BASE_PALETTE_RAM:(i/3)%3==1?BASE_OAM:BASE_VRAM);
        d->when=t->masterCycles+3;
        for(int k=0;k<10;k++){
            g.memory.waitstatesSeq16[k]=varied()%3;g.memory.waitstatesSeq32[k]=varied()%6;
            g.memory.waitstatesNonseq16[k]=varied()%4;g.memory.waitstatesNonseq32[k]=varied()%8;
        }
        struct mTimingEvent marker={.callback=checkpoint,.priority=(i%2)?0x30:0x50};
        mTimingSchedule(t,&marker,timed?1024:1+varied()%1000);
        GBADMAUpdate(&g);
        while(t->root){int delta=mTimingNextEvent(t);cpu.nextEvent=INT_MAX;mTimingTick(t,delta);}
        checkpoint(t,NULL,0);
    }
    if(ferror(stdout))return 1;
    if(timed)fprintf(stderr,"100k synthetic transfers: %.4fs\n",(double)(clock()-now)/CLOCKS_PER_SEC);
    return 0;
}
"#;
fn main() {
    let dirs = env::args().skip(1).collect::<Vec<_>>();
    assert_eq!(dirs.len(), 2);
    std::fs::write("dma-test.c", TEST).unwrap();
    assert!(
        Command::new("cc")
            .args([
                "-O3",
                "-fwrapv",
                "-fno-strict-aliasing",
                "-DDISABLE_THREADING",
                "-DM_CORE_GBA",
                "-DMINIMAL_CORE=2",
                "-DCOLOR_16_BIT",
                "-DCOLOR_5_6_5",
                "-D__LIBRETRO__",
                "-Ibuild/include",
                "-Imgba/include",
                "-Imgba/src",
                "dma-test.c",
                "./build/mgba_libretro.so",
                "-o",
                "dma-test"
            ])
            .status()
            .unwrap()
            .success()
    );
    let run = |d: &str| {
        let mut c = Command::new("./dma-test");
        c.env("LD_LIBRARY_PATH", d);
        c
    };
    let snapshots = dirs
        .iter()
        .map(|d| {
            let output = run(d).output().unwrap();
            assert!(output.status.success());
            assert_eq!(output.stdout.len(), 10000 * (44 + 3 * 1024));
            output.stdout
        })
        .collect::<Vec<_>>();
    if let Some(index) = snapshots[0]
        .iter()
        .zip(&snapshots[1])
        .position(|(a, b)| a != b)
    {
        panic!("mismatch in case {} byte {}", index / 6232, index % 6232);
    }
    println!("5000 DMA cases matched, including interfering event and completion");
    for i in [0, 1, 1, 0, 0, 1] {
        eprint!("{}: ", dirs[i]);
        assert!(run(&dirs[i]).arg("time").status().unwrap().success());
    }
}
