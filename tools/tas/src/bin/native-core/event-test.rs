//! Cost of mGBA hardware deadlines with zero guest instructions. Synthetic
//! only: no cartridge, BIOS, replay, observer, or emulator state input.
//! Linux, same standalone build layout and ABI as described in FAST.md.
use std::{env, fs, io::Write, path::Path, process::Command};

type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;
const FRAMES: u64 = 20_000;
const NAMES: [&str; 5] = [
    "video",
    "video+idle_audio",
    "video+timer",
    "video+timer+stereo_dma",
    "video+timer+stereo_dma+vblank_copy",
];
// Compile against the user's actual pinned headers. Use dladdr rather than
// trusting loader search path order. Each experiment is a fresh process.
const PROBE: &str = r#"
#define _GNU_SOURCE
#include <mgba/internal/gba/gba.h>
#include <mgba/internal/gba/io.h>
#include <mgba/internal/gba/timer.h>
#include <dlfcn.h>
#include <sys/stat.h>
#include <stdio.h>
#include <time.h>
static struct GBA g;
static struct ARMCore cpu;
static struct GBAVideoRenderer dummy;
static int step(void) {
    int d=mTimingNextEvent(&g.timing);
    if(d<0 || d>2048)exit(3);
    cpu.nextEvent=INT_MAX;
    mTimingTick(&g.timing,d);
    return d;
}
int main(int argc,char**argv){
    if(argc!=4)return 1;
    void *symbol=dlsym(RTLD_DEFAULT,"GBAVideoInit");
    struct stat requested,actual;Dl_info info;
    if(!symbol || !dladdr(symbol,&info) || stat(info.dli_fname,&actual) || stat(argv[1],&requested) ||
       actual.st_dev!=requested.st_dev || actual.st_ino!=requested.st_ino)return 2;
    int mode=atoi(argv[2]);uint32_t frames=atoi(argv[3]);
    g.cpu=&cpu;cpu.master=(struct mCPUComponent*)&g;g.video.p=&g;g.audio.p=&g;
    mTimingInit(&g.timing,&cpu.cycles,&cpu.nextEvent);
    GBAMemoryInit(&g);GBADMAReset(&g);
    GBAVideoInit(&g.video);GBAVideoDummyRendererCreate(&dummy);
    GBAVideoAssociateRenderer(&g.video,&dummy);GBAVideoReset(&g.video);
    if(mode>=1){GBAAudioInit(&g.audio,2048);GBAAudioReset(&g.audio);}
    if(mode>=2){
        g.audio.psg.enable=true;g.audio.enable=true;
        g.audio.chALeft=true;g.audio.chBRight=true;
        GBATimerInit(&g);
        // 16,384 Hz; timer starts two cycles after arming.
        GBATimerWriteTMCNT_LO(&g,0,65536-1024);GBATimerWriteTMCNT_HI(&g,0,128);
    }
    if(mode>=3){
        for(int i=1;i<=2;i++){
            GBADMAWriteSAD(&g,i,BASE_WORKING_RAM+4096*i);
            GBADMAWriteDAD(&g,i,BASE_IO+(i==1?REG_FIFO_A_LO:REG_FIFO_B_LO));
            GBADMAWriteCNT_LO(&g,i,4);
            // Special timing, repeat, 32-bit words, fixed FIFO destination.
            GBADMAWriteCNT_HI(&g,i,0xb640);
        }
    }
    if(mode>=4){
        g.memory.iwram[0]=0x11223344u;
        GBADMAWriteSAD(&g,3,BASE_WORKING_IRAM);
        GBADMAWriteDAD(&g,3,BASE_VRAM);
        GBADMAWriteCNT_LO(&g,3,512);
        // One constant 2 KiB fill per VBlank; reset destination on completion.
        GBADMAWriteCNT_HI(&g,3,0x9760);
    }
    unsigned warmup=0;
    while(!g.video.frameCounter){if(++warmup>5000)return 3;step();}
    uint64_t ticks=0,total=0;
    clock_t start=clock();
    while(g.video.frameCounter<=frames){
        g.earlyExit=false;
        if(++ticks>5000ull*frames)return 4;
        total+=step();
    }
    double seconds=(double)(clock()-start)/CLOCKS_PER_SEC;
    if(total!=(uint64_t)frames*VIDEO_TOTAL_LENGTH || (mode==0 && ticks!=456ull*frames))return 5;
    if(mode>=2 && !g.timers[0].lastEvent)return 6;
    if(mode>=3){
        for(int i=1;i<=2;i++){
            uint32_t bytes=g.memory.dma[i].nextSource-(BASE_WORKING_RAM+4096*i);
            if(bytes<total/1024 || bytes>total/1024+1024)return 7;
        }
    }
    if(mode>=4 && g.video.vram[1023]!=0x1122)return 8;
    printf("%llu %llu %.9f\n",(unsigned long long)total,(unsigned long long)ticks,seconds);
    if(mode)GBAAudioDeinit(&g.audio);
    GBAVideoDeinit(&g.video);
    return 0;
}
"#;

fn measure(lib: &Path, program: &Path, mode: usize) -> Result<(u64, f64)> {
    let output = Command::new(program)
        .env("LD_LIBRARY_PATH", lib.parent().ok_or("library path")?)
        .arg(lib)
        .arg(mode.to_string())
        .arg(FRAMES.to_string())
        .output()?;
    if !output.status.success() {
        return Err(format!(
            "{}: {} {}",
            NAMES[mode],
            output.status,
            String::from_utf8_lossy(&output.stderr)
        )
        .into());
    }
    let text = std::str::from_utf8(&output.stdout)?;
    let line = text.lines().last().ok_or("no timing result")?;
    let mut vals = line.split_whitespace();
    let cycles = vals.next().ok_or("missing cycles")?.parse::<u64>()?;
    let deadlines = vals.next().ok_or("missing deadlines")?.parse::<u64>()?;
    let seconds = vals.next().ok_or("missing time")?.parse::<f64>()?;
    if cycles != FRAMES * 280896 || seconds <= 0. || !seconds.is_finite() || vals.next().is_some() {
        return Err("invalid event result".into());
    }
    Ok((deadlines, seconds * 1e6 / FRAMES as f64))
}
fn main() -> Result<()> {
    let lib = fs::canonicalize(
        env::args_os()
            .nth(1)
            .ok_or("usage: event-driver PATH_TO_mgba_libretro.so")?,
    )?;
    let mut cc = Command::new("cc")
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
            "-x",
            "c",
            "-",
            "-x",
            "none",
        ])
        .arg(&lib)
        .args(["-ldl", "-o", "event-test"])
        .stdin(std::process::Stdio::piped())
        .spawn()?;
    cc.stdin
        .take()
        .ok_or("missing compiler input")?
        .write_all(PROBE.as_bytes())?;
    if !cc.wait()?.success() {
        return Err("failed to compile event test".into());
    }
    let mut timings = [[0.; 3]; NAMES.len()];
    let mut ticks = [0; NAMES.len()];
    for trial in 0..3 {
        for j in 0..NAMES.len() {
            let i = if trial == 1 { NAMES.len() - 1 - j } else { j };
            let (n, t) = measure(&lib, Path::new("./event-test"), i)?;
            if trial > 0 && ticks[i] != n {
                return Err("inconsistent scheduler count".into());
            }
            ticks[i] = n;
            timings[i][trial] = t;
        }
    }
    println!("case\tframes\tcycles\tdeadlines\tcpu_us_1\tcpu_us_2\tcpu_us_3\tmedian_us_per_frame");
    for ((name, n), mut ts) in NAMES.into_iter().zip(ticks).zip(timings) {
        let [a, b, c] = ts;
        ts.sort_by(f64::total_cmp);
        println!(
            "{name}\t{FRAMES}\t{}\t{n}\t{a:.3}\t{b:.3}\t{c:.3}\t{:.3}",
            FRAMES * 280896,
            ts[1]
        );
    }
    Ok(())
}
