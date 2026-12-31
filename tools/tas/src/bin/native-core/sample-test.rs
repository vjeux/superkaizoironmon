//! Compare every byte of the sample and oscillator state through two
//! explicitly loaded, user-built libretro libraries. No game input.
use std::process::Command;
const HARNESS: &str = r#"
#define _GNU_SOURCE
#include <mgba/internal/gba/gba.h>
#include <dlfcn.h>
#include <sys/stat.h>
#include <stdio.h>
#include <time.h>
typedef void (*Sample)(struct GBAAudio*,int32_t);
static Sample load(const char *path){
 void *h=dlopen(path,RTLD_NOW|RTLD_LOCAL);if(!h){fprintf(stderr,"%s\n",dlerror());exit(1);}
 Sample f=(Sample)dlsym(h,"GBAAudioSample");struct stat x,y;Dl_info d;
 if(!f||!dladdr((void*)f,&d)||stat(path,&x)||stat(d.dli_fname,&y)||x.st_dev!=y.st_dev||x.st_ino!=y.st_ino)exit(2);
 return f;
}
static uint32_t randomWord=123;
static unsigned choose(unsigned lim){randomWord=1664525*randomWord+1013904223;return (randomWord>>8)%lim;}
static void setup(struct GBAAudio *a,unsigned i){
 memset(a,0,sizeof(*a));struct GBAudio *p=&a->psg;
 int res=i%4;
 a->soundbias=(res<<14)|choose(1024);a->sampleInterval=512>>res;
 a->lastSample=i%5?randomWord:0x7ffffe00;
 a->sampleIndex=i%3?0:choose(2<<res);
 a->volume=choose(4);a->masterVolume=256;
 a->volumeChA=choose(2);a->volumeChB=choose(2);
 a->chALeft=choose(2);a->chARight=choose(2);a->chBLeft=choose(2);a->chBRight=choose(2);
 a->forceDisableChA=choose(2);a->forceDisableChB=choose(2);a->externalMixing=choose(2);
 p->enable=choose(3)!=0;p->timingFactor=4;p->style=GB_AUDIO_GBA;
 p->playingCh1=choose(2);p->playingCh2=choose(2);p->playingCh3=choose(2);p->playingCh4=choose(2);
 p->ch1.control.frequency=choose(2048);p->ch2.control.frequency=choose(2048);
 p->ch1.lastUpdate=a->lastSample-choose(20000);p->ch2.lastUpdate=a->lastSample-choose(20000);
 p->ch3.nextUpdate=a->lastSample+choose(2048);p->ch3.rate=choose(2048);p->ch3.volume=choose(5);
 p->ch4.ratio=choose(8);p->ch4.frequency=choose(16);p->ch4.lastEvent=a->lastSample-choose(5000);p->ch4.lfsr=choose(32768);
 p->ch1.sample=choose(16);p->ch2.sample=choose(16);p->ch3.sample=choose(16);p->ch4.sample=choose(16);
 p->volumeLeft=choose(8);p->volumeRight=choose(8);
 p->ch1Left=choose(2);p->ch2Left=choose(2);p->ch3Left=choose(2);p->ch4Left=choose(2);
 p->ch1Right=choose(2);p->ch2Right=choose(2);p->ch3Right=choose(2);p->ch4Right=choose(2);
 for(unsigned k=0;k<4;k++)p->forceDisableCh[k]=choose(2);
 for(unsigned k=0;k<8;k++)p->ch3.wavedata32[k]=choose(0xffffff);
 for(int k=0;k<(2<<res);k++){a->chA.samples[k]=choose(256)-128;a->chB.samples[k]=choose(256)-128;}
}
int main(int argc,char **argv){
 if(argc!=3)return 1;Sample f[2]={load(argv[1]),load(argv[2])};if(f[0]==f[1])return 2;
 for(int i=0;i<500000;i++){
    struct GBAAudio a,b;setup(&a,i);memcpy(&b,&a,sizeof(a));
    int32_t timestamp=a.lastSample+(i%7?1024:choose(1200));
    f[0](&a,timestamp);f[1](&b,timestamp);
    if(memcmp(&a,&b,sizeof(a))){fprintf(stderr,"mismatch at case %d\n",i);return 3;}
 }
 puts("500000 complete audio states match");
 for(int k=0;k<6;k++){
    struct GBAAudio a;randomWord=123;setup(&a,1);a.psg.enable=1;
    a.psg.playingCh1=a.psg.playingCh2=a.psg.playingCh3=a.psg.playingCh4=false;
    a.externalMixing=false;a.chALeft=a.chBRight=true;a.sampleIndex=0;
    clock_t now=clock();int side=(k^(k>>1))&1;
    for(int i=0;i<2000000;i++){f[side](&a,a.lastSample+1024);}
    printf("%d 2M stable PSG batches: %.4f CPU s\n",side,(double)(clock()-now)/CLOCKS_PER_SEC);
 }
}
"#;
fn main() {
    let args = std::env::args().skip(1).collect::<Vec<_>>();
    assert_eq!(args.len(), 2);
    std::fs::write("sample-test.c", HARNESS).unwrap();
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
                "sample-test.c",
                "-ldl",
                "-o",
                "sample-test"
            ])
            .status()
            .unwrap()
            .success()
    );
    assert!(
        Command::new("./sample-test")
            .args(args)
            .status()
            .unwrap()
            .success()
    );
}
