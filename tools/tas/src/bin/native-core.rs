//! Prepares a disposable pinned mGBA worktree. The guest program stays local.
//! Build the resulting native library with the toolchain in FAST.md.
use std::{env, fs, path::Path, process::Command};
type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;
const REV: &str = "26b7884bc25a5933960f3cdcd98bac1ae14d42e2";
fn source(p: &Path, f: &str) -> Result<String> {
    let out = Command::new("git")
        .current_dir(p)
        .args(["show", &format!("{REV}:{f}")])
        .output()?;
    if !out.status.success() {
        return Err("missing mGBA source".into());
    }
    Ok(String::from_utf8(out.stdout)?)
}
fn splice(s: &mut String, a: &str, b: &str, new: &str) {
    let i = s.find(a).unwrap_or_else(|| panic!("missing {a}"));
    let j = i + s[i..].find(b).unwrap_or_else(|| panic!("missing {b}"));
    s.replace_range(i..j, new)
}
fn save(p: &Path, name: &str, data: &str) -> Result<()> {
    let file = p.join(name);
    if fs::read_to_string(&file).ok().as_deref() != Some(data) {
        fs::write(file, data)?
    }
    Ok(())
}
const PROFILE: &str = r#"
#include <stdio.h>
#include <stdlib.h>
// Private profiling core only. Record execution frequencies and opcodes, not
// guest data or condition registers. Tag Thumb addresses with a low one.
struct HotEntry {uint32_t pc, insn; uint64_t count;};
static struct HotEntry hot[1<<20];
static inline void observePC(uint32_t pc, uint32_t insn) {
    uint32_t k=((pc*2654435761u) >> 12), start=k;
    while(hot[k].count && (hot[k].pc!=pc || hot[k].insn!=insn)) {
        k=(k+1)&0xfffff;
        if(k==start)abort();
    }
    hot[k].pc=pc; hot[k].insn=insn; ++hot[k].count;
}
__attribute__((destructor)) static void flushPC(void){
    const char *p=getenv("SKIM_PC_PROFILE"); if(!p)return;
    FILE *f=fopen(p,"wbx");if(!f)abort();
    for(size_t i=0;i<1<<20;i++) if(hot[i].count) fwrite(&hot[i],sizeof(hot[i]),1,f);
    if(fclose(f))abort();
}
"#;
fn prepare(p: &Path, mode: &str) -> Result<()> {
    let rev = Command::new("git")
        .current_dir(p)
        .args(["rev-parse", "HEAD"])
        .output()?;
    if String::from_utf8(rev.stdout)?.trim() != REV {
        return Err("wrong mGBA revision".into());
    }
    let marker = p.join(".skim-throwaway");
    if !marker.exists() {
        if !Command::new("git")
            .current_dir(p)
            .args(["status", "--porcelain"])
            .output()?
            .stdout
            .is_empty()
        {
            return Err("needs a clean disposable mGBA checkout".into());
        }
        let mut f = fs::File::create_new(&marker)?;
        std::io::Write::write_all(&mut f, REV.as_bytes())?;
    } else if fs::read_to_string(marker)? != REV {
        return Err("unexpected worktree marker".into());
    }
    dma::prepare(
        p,
        matches!(
            mode,
            "dma"
                | "stream"
                | "pipeline"
                | "phase"
                | "loops"
                | "wide"
                | "thread"
                | "turbo"
                | "regions"
        ),
    )?;
    if matches!(mode, "headless" | "profile") {
        for file in ["src/arm/isa-thumb.c", "src/arm/isa-arm.c"] {
            save(p, file, &source(p, file)?)?;
        }
    }
    let retro = "src/platform/libretro/libretro.c";
    let mut s = source(p, retro)?;
    splice(
        &mut s,
        "\toutputBuffer = malloc(VIDEO_BUFF_SIZE);",
        "\t#ifdef M_CORE_GBA",
        "\t/* Retain the hardware model, not the software framebuffer. */\n\toutputBuffer = NULL;\n",
    );
    splice(
        &mut s,
        "\tcore->runFrame(core);\n\tunsigned width",
        "\tif (rumbleCallback)",
        "\tcore->runFrame(core);\n",
    );
    save(p, retro, &s)?;
    let audio = "src/gba/audio.c";
    let mut s = source(p, audio)?;
    splice(
        &mut s,
        "\tmCoreSyncLockAudio(audio->p->sync);\n\tunsigned produced;",
        "\tmTimingSchedule(timing, &audio->sampleEvent, SAMPLE_INTERVAL - cyclesLate);",
        "\t/* No resampling to the host. FIFO/timer/DMA events remain. */\n",
    );
    save(p, audio, &s)?;
    let arm = "src/arm/arm.c";
    let mut s = source(p, arm)?;
    if mode == "profile" {
        s=s.replace("static inline void ARMStep(struct ARMCore* cpu) {",&format!("{PROFILE}\nstatic inline void ARMStep(struct ARMCore* cpu) {{\n\tobservePC(cpu->gprs[ARM_PC]-4,cpu->prefetch[0]);")).replace("static inline void ThumbStep(struct ARMCore* cpu) {","static inline void ThumbStep(struct ARMCore* cpu) {\n\tobservePC(cpu->gprs[ARM_PC]-1,cpu->prefetch[0]);");
    }
    save(p, arm, &s)?;
    Ok(())
}
fn load(files: &[String]) -> Result<Vec<(u64, u32, u32)>> {
    // Input can be truncated on an interrupted replay. Never turn a partial
    // trace into a successful training run.
    if files.is_empty() {
        return Err("no profiles".into());
    }
    let mut map = std::collections::BTreeMap::new();
    for file in files {
        let bytes = fs::read(file)?;
        if bytes.is_empty() || !bytes.len().is_multiple_of(16) {
            return Err("empty or truncated profile".into());
        }
        for x in bytes.chunks_exact(16) {
            let op = u32::from_le_bytes(x[4..8].try_into()?);
            let pc = u32::from_le_bytes(x[..4].try_into()?);
            let n = u64::from_le_bytes(x[8..].try_into()?);
            if n == 0 || pc & 1 != 0 && op > u16::MAX as u32 || pc & 3 == 2 {
                return Err("invalid tagged instruction".into());
            }
            let total = map.entry((pc, op)).or_insert(0u64);
            *total = total.checked_add(n).ok_or("profile count overflow")?;
        }
    }
    let mut rows = map
        .into_iter()
        .map(|((pc, op), n)| (n, pc, op))
        .collect::<Vec<_>>();
    rows.sort_unstable_by(|a, b| b.cmp(a));
    Ok(rows)
}
#[path = "native-core/audio.rs"]
mod audio;
#[path = "native-core/bus.rs"]
mod bus;
#[path = "native-core/dma.rs"]
mod dma;
#[path = "native-core/stack.rs"]
mod stack;
#[path = "native-core/translate.rs"]
mod translate;
fn compile(p: &Path, limit: usize, files: &[String], mode: &str) -> Result<()> {
    let channels = mode == "channels";
    let sprint = mode == "sprint" || channels;
    let mode = if sprint { "turbo" } else { mode };
    let fast = !matches!(mode, "aot" | "dma");
    if files.is_empty() || !(8..=16384).contains(&limit) {
        return Err("need one or more local profiles, budget 8..16384".into());
    }
    let rows = load(files)?;
    prepare(p, mode)?;
    if channels {
        let file = "src/gba/audio.c";
        let mut s = fs::read_to_string(p.join(file))?;
        audio::prepare(&mut s)?;
        save(p, file, &s)?;
    }
    for (name, thumb) in [("src/arm/isa-thumb.c", true), ("src/arm/isa-arm.c", false)] {
        let mut s = source(p, name)?;
        if thumb && sprint {
            s = stack::prepare(&s)?;
        }
        if matches!(mode, "bus" | "pipeline") {
            s = bus::specialize(&s)?;
        }
        s.push_str(if thumb {
            translate::SLOW_THUMB
        } else {
            translate::SLOW_ARM
        });
        if thumb && matches!(mode, "thread" | "turbo" | "regions") {
            s.push_str(&translate::thread::threaded(&source(
                p,
                "include/mgba/internal/arm/emitter-thumb.h",
            )?)?);
        }
        let budget = if thumb { limit } else { limit.min(420) };
        if fast {
            s.push_str("\n#include <mgba/internal/gba/gba.h>\n");
            s.push_str(&translate::generate_mode(
                &rows, thumb, budget, true, true, mode,
            )?);
        } else {
            s.push_str(&translate::generate(&rows, thumb, budget, true)?);
        }
        save(p, name, &s)?;
    }
    let name = "src/arm/arm.c";
    let mut s = source(p, name)?;
    splice(
        &mut s,
        "void ARMRunLoop(",
        "void ARMRunFake(",
        translate::RUN,
    );
    save(p, name, &s)?;
    Ok(())
}
fn main() -> Result<()> {
    let args = env::args().skip(1).collect::<Vec<_>>();
    match args.first().map(String::as_str) {
        Some("aot" | "burst" | "bus" | "dma" | "stream" | "pipeline" | "phase" | "loops" | "wide" | "thread" | "turbo" | "regions" | "sprint" | "channels") if args.len()>=4 => compile(Path::new(&args[1]), args[2].parse()?, &args[3..],&args[0]),
        Some("headless" | "profile") if args.len()==2 => prepare(Path::new(&args[1]), &args[0]),
        Some("coverage") if args.len()>1 => translate::coverage(&load(&args[1..])?),
        Some("top") if args.len()>1 => {
            let rows = load(&args[1..])?;
            let total: u64 = rows.iter().map(|x| x.0).sum();
            println!("{total} guest instructions, {} distinct", rows.len());
            let mut sum = 0;
            for (i, (n, pc, _)) in rows.iter().enumerate() {
                sum += n;
                if i < 20 || [49, 99, 249, 499, 999, 1999, 4999].contains(&i) {
                    println!(
                        "{} {pc:08x} {n} {:.2}% cumulative {:.2}%",
                        i + 1,
                        *n as f64 * 100. / total as f64,
                        sum as f64 * 100. / total as f64
                    )
                }
            }
            Ok(())
        }
        _ => Err("native-core profile|headless MGBA_WORKTREE; aot|burst|bus|dma|stream|pipeline|phase|loops|wide|thread|turbo|regions|sprint|channels MGBA_WORKTREE LIMIT PROFILE...; coverage|top PROFILE...".into()),
    }
}
