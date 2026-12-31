//! Local AOT specialization of the hot guest program. Input = retired-run
//! instruction counts; output = private C compiled against mGBA's real ISA
//! implementations. Never distribute generated code or instruction traces.
use super::Result;
use std::{collections::BTreeMap, fmt::Write};
fn next_pc(pc: u32, op: u32, thumb: bool) -> Option<u32> {
    if thumb {
        if (0xd000..0xde00).contains(&op) || op & 0xf800 == 0xe000 {
            let disp = if op < 0xe000 {
                (op as i8) as i32 * 2
            } else {
                ((op << 21) as i32) >> 20
            };
            return Some(pc.wrapping_add_signed(4 + disp));
        }
    } else if op & 0x0f000000 == 0x0a000000 {
        return Some(pc.wrapping_add_signed(8 + (((op << 8) as i32) >> 6)));
    }
    None
}
// Straight-line ALU regions in internal RAM. Preserve the guest shifter
// side effects via the original opcode implementation. A register-only MUL
// has an exactly known IWRAM wait: no ROM prefetch, one to four extra cycles.
fn simple(op: u32) -> bool {
    if op >> 28 != 14 || op & 0x0c000000 != 0 {
        return false;
    }
    if op & 0x0ff0f0f0 == 0x90 {
        return [0, 8, 16].iter().all(|s| op >> s & 15 != 15);
    }
    let operation = (op >> 21) & 15;
    matches!(operation,0..=7|12..=15)
        && op & 0x00100000 == 0
        && (op >> 12) & 15 != 15
        && (op >> 16) & 15 != 15
        && (op & 0x02000000 != 0 || (op & 16 == 0 && op & 15 != 15))
}
fn fuse(out: &mut String, b: &BTreeMap<u32, u32>, pc: u32) -> Result<()> {
    if pc >> 24 != 3 || b.get(&(pc - 4)).is_some_and(|&x| simple(x)) {
        return Ok(());
    }
    let ops = (0..12)
        .map_while(|i| b.get(&(pc + 4 * i)).copied().filter(|&x| simple(x)))
        .collect::<Vec<_>>();
    let n = ops.len();
    let next = pc + n as u32 * 4;
    if n < 4 || !b.contains_key(&next) || (next & 0x7fff) > 0x7ff8 || pc & 0x7fff > next & 0x7fff {
        return Ok(());
    }
    writeln!(
        out,
        "{{static const uint32_t more[]={{ {} }}; if(cpu->memory.activeMask==0x7ffc && cpu->memory.activeSeqCycles32==0 && cpu->memory.activeNonseqCycles32==0 && cpu->nextEvent-cpu->cycles>={} && cpu->prefetch[1]==0x{:x}u && !memcmp((const uint8_t*)cpu->memory.activeRegion+{},more,sizeof(more))){{",
        ops[2..]
            .iter()
            .map(|o| format!("0x{o:x}u"))
            .collect::<Vec<_>>()
            .join(","),
        n * 5,
        ops[1],
        (pc & 0x7fff) + 8
    )?;
    for op in ops {
        if op & 0x0ff0f0f0 == 0x90 {
            writeln!(
                out,
                "{{uint32_t x=cpu->gprs[{}];uint32_t t=(x&0x80000000)?~x:x;cpu->cycles+=2+(t>255)+(t>65535)+(t>16777215);cpu->gprs[{}]=cpu->gprs[{}]*x;}}",
                op >> 8 & 15,
                op >> 16 & 15,
                op & 15
            )?;
        } else {
            let idx = ((op >> 16) & 4080) | ((op >> 4) & 15);
            writeln!(out, "_armTable[{idx}](cpu,0x{op:x}u);")?;
        }
    }
    writeln!(
        out,
        "cpu->gprs[ARM_PC]=0x{:x};LOAD_32(cpu->prefetch[0],{},cpu->memory.activeRegion);LOAD_32(cpu->prefetch[1],{},cpu->memory.activeRegion);goto p{next:x};}}}}",
        next + 4,
        next & 0x7fff,
        (next + 4) & 0x7fff
    )?;
    Ok(())
}
#[path = "burst.rs"]
mod burst;
#[path = "coverage.rs"]
mod coverage;
pub(super) fn coverage(rows: &[(u64, u32, u32)]) -> Result<()> {
    coverage::report(rows)
}
#[path = "arm-loop.rs"]
mod arm_loop;
#[path = "phase.rs"]
mod phase;
#[path = "thread.rs"]
pub(super) mod thread;
#[path = "thumb-loop.rs"]
mod thumb_loop;
pub fn generate(rows: &[(u64, u32, u32)], thumb: bool, limit: usize, fold: bool) -> Result<String> {
    generate_mode(rows, thumb, limit, fold, false, "aot")
}
pub fn generate_mode(
    rows: &[(u64, u32, u32)],
    thumb: bool,
    limit: usize,
    fold: bool,
    fast: bool,
    variant: &str,
) -> Result<String> {
    let regions = thumb && variant == "regions";
    let variant = if variant == "regions" {
        "turbo"
    } else {
        variant
    };
    let lower_thumb = thumb && variant == "turbo";
    let variant = if variant == "turbo" {
        "thread"
    } else {
        variant
    };
    let threaded = thumb && variant == "thread";
    let variant = if variant == "thread" { "wide" } else { variant };
    let phased = matches!(variant, "phase" | "loops" | "wide");
    let (stride, mode, table, load) = if thumb {
        (2, "Thumb", "_thumbTable", "LOAD_16")
    } else {
        (4, "Arm", "_armTable", "LOAD_32")
    };
    let mut pages: BTreeMap<u32, BTreeMap<u32, u32>> = BTreeMap::new();
    for &(_, tag, op) in rows.iter().filter(|x| (x.1 & 1 != 0) == thumb).take(limit) {
        let pc = tag & !1;
        if matches!(pc >> 24, 3 | 8) {
            pages.entry(pc >> 9).or_default().entry(pc).or_insert(op);
        }
    }
    let mut out = String::from("\n/* Local generated translation; not portable source. */\n");
    let mut pages_by_key = BTreeMap::new();
    let loop_heads = if !thumb && matches!(variant, "loops" | "wide") {
        arm_loop::emit(&mut out, &pages, variant == "wide")?
    } else {
        Default::default()
    };
    for (page, block) in &pages {
        if block.len() < 3 {
            continue;
        }
        let key = *page;
        pages_by_key.insert(key, page);
        writeln!(
            out,
            "static void jit_{mode}_{page:x}(struct ARMCore *cpu) {{\n switch((uint32_t)cpu->gprs[ARM_PC]-{stride}u) {{"
        )?;
        for pc in block.keys() {
            writeln!(out, "case 0x{pc:x}: goto p{pc:x};")?;
        }
        writeln!(out, "default: goto fallback;}}")?;
        let gates = if regions {
            thumb_loop::regions(block)
        } else {
            BTreeMap::new()
        };
        for (&pc, &op) in block {
            if let Some(&gate) = gates.get(&pc) {
                writeln!(out, "p{pc:x}: goto gate_{gate:x};")?;
                if pc == gate {
                    thumb_loop::emit_region(&mut out, block, &gates, pc)?;
                }
                continue;
            }
            let idx = if thumb {
                op >> 6
            } else {
                ((op >> 16) & 4080) | ((op >> 4) & 15)
            };
            writeln!(
                out,
                "p{pc:x}: if(cpu->cycles>=cpu->nextEvent)return; if(cpu->prefetch[0]!=0x{op:x}u)goto fallback;"
            )?;
            if loop_heads.contains(&pc) {
                writeln!(out, "if(loop_{pc:x}(cpu))return;")?;
            }
            if fast && thumb {
                if !lower_thumb || !thumb_loop::thumb(&mut out, block, pc)? {
                    burst::thumb(&mut out, block, pc)?;
                }
            } else if fast {
                burst::arm(&mut out, block, pc)?;
            } else if !thumb {
                fuse(&mut out, block, pc)?;
            }
            writeln!(
                out,
                "cpu->prefetch[0]=cpu->prefetch[1];cpu->gprs[ARM_PC]=0x{:x};{load}(cpu->prefetch[1],0x{:x}&cpu->memory.activeMask,cpu->memory.activeRegion);",
                pc + stride * 2,
                pc + stride * 2
            )?;
            if !thumb && op >> 28 == 15 {
                writeln!(out, "cpu->cycles+=ARM_PREFETCH_CYCLES;")?;
            } else if !thumb && op >> 28 != 14 {
                writeln!(
                    out,
                    "if(ARMTestCondition(cpu,{})) {table}[{idx}](cpu,0x{op:x}u);else cpu->cycles+=ARM_PREFETCH_CYCLES;",
                    op >> 28
                )?;
            } else {
                writeln!(out, "{table}[{idx}](cpu,0x{op:x}u);")?;
            }
            if let Some(target) = next_pc(pc, op, thumb)
                && block.contains_key(&target)
            {
                writeln!(out, "if(cpu->gprs[ARM_PC]==0x{:x}){{", target + stride)?;
                // Only fold a stable read-only poll. A real first iteration runs, so
                // all registers and memory-prefetch side effects are the reference's.
                if fold && thumb && is_poll(block, pc, target) {
                    writeln!(
                        out,
                        "if(cpu->gprs[2]==0x030030f0 && cpu->gprs[3]==1 && cpu->cycles<cpu->nextEvent && pollStart>=0){{int d=cpu->cycles-pollStart;int gap=cpu->nextEvent-cpu->cycles; if(d>0)cpu->cycles+=(gap/d)*d;}}"
                    )?;
                }
                writeln!(out, "goto p{target:x};}}")?;
            }
            if block.contains_key(&(pc + stride)) {
                writeln!(out, "if(cpu->gprs[ARM_PC]!=0x{:x})return;", pc + stride * 2)?;
            } else {
                writeln!(out, "return;")?;
            }
        }
        if threaded {
            thread::fallback(&mut out, block)?;
        } else {
            writeln!(out, "fallback: slow{mode}(cpu);}}")?;
        }
        if fold && thumb {
            for (&pc, &op) in block {
                if let Some(t) = next_pc(pc, op, true)
                    && is_poll(block, pc, t)
                {
                    let label = format!("p{t:x}: if(cpu->cycles");
                    out = out.replace(
                        &label,
                        &format!("p{t:x}: pollStart=cpu->cycles; if(cpu->cycles"),
                    );
                    let decl = format!("jit_{mode}_{page:x}(struct ARMCore *cpu) {{");
                    out = out.replace(&decl, &format!("{decl} int pollStart=-1;"));
                }
            }
        }
    }
    if fast {
        let wait = if thumb && fold && phased {
            phase::generate(&pages)?
        } else {
            None
        };
        if let Some(helper) = wait.as_ref() {
            out.push_str(helper);
        }
        burst::dispatch(
            &mut out,
            thumb,
            pages_by_key.into_keys(),
            wait.is_some(),
            threaded,
        )?;
        return Ok(out);
    }
    writeln!(
        out,
        "void skim{mode}(struct ARMCore *cpu){{while(cpu->cycles<cpu->nextEvent){{switch((uint32_t)(cpu->gprs[ARM_PC]-{stride})>>9){{"
    )?;
    for (key, page) in pages_by_key {
        writeln!(out, "case {key}: jit_{mode}_{page:x}(cpu);break;")?;
    }
    writeln!(out, "default: slow{mode}(cpu);break;}}}}}}")?;
    Ok(out)
}
fn is_poll(b: &BTreeMap<u32, u32>, pc: u32, t: u32) -> bool {
    // Verify the 5-op pattern, including effective IWRAM address. The poll
    // cannot observe a change between hardware events. Never skip an event.
    if t != 0x080008be || pc != t + 8 {
        return false;
    }
    let Some([load, copy, and, cmp, back]) = (0..5)
        .map(|i| b.get(&(t + 2 * i)).copied())
        .collect::<Option<Vec<_>>>()
        .and_then(|v| <[u32; 5]>::try_from(v).ok())
    else {
        return false;
    };
    // Thumb LDRH (immediate), ADD (zero), AND, CMP (zero), BEQ.
    // Data flow: load into a temporary, copy the mask, test just that bit.
    // Require stable base/mask registers and distinct dead temporaries.
    let tmp = load & 7;
    let dst = copy & 7;
    load >> 11 == 0b10001
        && (load >> 3) & 7 == 2
        && (load >> 6) & 31 == 14
        && copy >> 6 == 0b0001110000
        && (copy >> 3) & 7 == 3
        && tmp != dst
        && !matches!(tmp, 2 | 3)
        && !matches!(dst, 2 | 3)
        && and >> 6 == 0b0100000000
        && (and >> 3) & 7 == tmp
        && and & 7 == dst
        && cmp >> 11 == 0b00101
        && (cmp >> 8) & 7 == dst
        && cmp & 255 == 0
        && back >> 8 == 0xd0
        && next_pc(pc, back, true) == Some(t)
}
#[test]
fn branches_are_signed_and_use_pipeline_pc() {
    assert_eq!(next_pc(0x1000, 0xd1fb, true), Some(0xffa));
    assert_eq!(next_pc(0x1000, 0xe000, true), Some(0x1004));
    assert_eq!(next_pc(0x1000, 0xe7ff, true), Some(0x1002));
    assert_eq!(next_pc(0x1000, 0xeafffffd, false), Some(0xffc));
    assert_eq!(next_pc(0x1000, 0xeb000000, false), None);
}
#[test]
fn fusion_rejects_flags_pc_access_memory_and_conditions() {
    assert!(simple(0xe0821003));
    assert!(simple(0xe0020193));
    for op in [
        0xe0921003, 0xe082f003, 0xe08f1003, 0xe082100f, 0xe5921000, 0x10821003, 0xe0821413,
    ] {
        assert!(!simple(op));
    }
}
#[test]
fn instruction_guard_and_cold_fallback() {
    let block = [
        (120, 0x03000100, 0xe0821003),
        (100, 0x03000104, 0xe0821004),
        (90, 0x03000108, 0xe0821005),
        (50, 0x03000108, 0xe0821006),
    ];
    let c = generate(&block, false, 8, true).unwrap();
    assert!(c.contains("cpu->prefetch[0]!=0xe0821005u)goto fallback"));
    assert!(!c.contains("0xe0821006u"));
    assert!(c.contains("fallback: slowArm(cpu)"));
    assert!(c.contains("cpu->cycles>=cpu->nextEvent"));
    assert!(!c.contains("pollStart"));
}
pub const SLOW_THUMB: &str = r#"
static inline void slowThumb(struct ARMCore* cpu) {
 unsigned op=cpu->prefetch[0];cpu->prefetch[0]=cpu->prefetch[1];cpu->gprs[ARM_PC]+=2;
 LOAD_16(cpu->prefetch[1],cpu->gprs[ARM_PC]&cpu->memory.activeMask,cpu->memory.activeRegion);_thumbTable[op>>6](cpu,op);
}
"#;
pub const SLOW_ARM: &str = r#"
static inline void slowArm(struct ARMCore* cpu) {
 uint32_t op=cpu->prefetch[0];cpu->prefetch[0]=cpu->prefetch[1];cpu->gprs[ARM_PC]+=4;
 LOAD_32(cpu->prefetch[1],cpu->gprs[ARM_PC]&cpu->memory.activeMask,cpu->memory.activeRegion);
 if((op>>28)==15 || ((op>>28)!=14 && !ARMTestCondition(cpu,op>>28))){cpu->cycles+=ARM_PREFETCH_CYCLES;return;}
 _armTable[((op>>16)&4080)|((op>>4)&15)](cpu,op);
}
"#;
pub const RUN: &str = r#"extern void skimThumb(struct ARMCore*);
extern void skimArm(struct ARMCore*);
void ARMRunLoop(struct ARMCore* cpu) {
 if(cpu->executionMode==MODE_THUMB)skimThumb(cpu);else skimArm(cpu);
 cpu->irqh.processEvents(cpu);
}

"#;
