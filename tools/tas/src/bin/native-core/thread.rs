//! Threaded Thumb dispatch for cold pages and holes inside compiled pages.
//! The opcode/handler mapping is expanded by mGBA's own emitter macro. Keep
//! the labels with their dispatch sites so the branch predictor can use the
//! previous instruction class as context.
use super::Result;
use std::{
    collections::{BTreeMap, BTreeSet},
    fmt::Write,
};

pub(crate) fn threaded(header: &str) -> Result<String> {
    let mut names = BTreeSet::new();
    let block = header
        .split_once("#define DECLARE_THUMB_EMITTER_BLOCK(EMITTER)")
        .ok_or("Thumb table not found")?
        .1;
    for row in block.lines() {
        for (macro_name, suffixes) in [
            ("DECLARE_INSTRUCTION_THUMB(EMITTER, ", &[""][..]),
            (
                "DECLARE_INSTRUCTION_WITH_HIGH_THUMB(EMITTER, ",
                &["00", "01", "10", "11"][..],
            ),
        ] {
            if let Some((_, tail)) = row.split_once(macro_name) {
                let name = tail.split_once(')').ok_or("missing opcode name")?.0;
                if !name.chars().all(|c| c.is_ascii_alphanumeric()) {
                    return Err("unexpected handler name".into());
                }
                for s in suffixes {
                    names.insert(format!("{name}{s}"));
                }
            }
        }
    }
    if names.is_empty() {
        return Err("no instruction classes".into());
    }
    let mut s = String::from(
        r#"
#undef DECLARE_INSTRUCTION_THUMB
#define DECLARE_INSTRUCTION_THUMB(EMITTER, NAME) &&entry_ ## NAME
#if defined(__GNUC__) && !defined(__clang__)
__attribute__((noinline,noclone,optimize("no-crossjumping")))
#endif
static void threadThumb(struct ARMCore *cpu, const uint64_t *hot) {
    static void *const dispatch[1024]={DECLARE_THUMB_EMITTER_BLOCK(Index)};
    unsigned op;
    uint32_t pc=(uint32_t)cpu->gprs[ARM_PC]-2u, page=pc>>9;
#define SKIM_FETCH() do { \
    op=cpu->prefetch[0];cpu->prefetch[0]=cpu->prefetch[1]; \
    cpu->gprs[ARM_PC]+=2; \
    LOAD_16(cpu->prefetch[1],cpu->gprs[ARM_PC]&cpu->memory.activeMask,cpu->memory.activeRegion); \
    goto *dispatch[op>>6]; \
} while(0)
#define SKIM_NEXT() do { \
    if(cpu->cycles>=cpu->nextEvent)return; \
    pc=(uint32_t)cpu->gprs[ARM_PC]-2u; \
    if(page!=(pc>>9) || (hot && ((hot[(pc>>7)&3]>>((pc>>1)&63))&1u)))return; \
    SKIM_FETCH(); \
} while(0)
    SKIM_FETCH();
"#,
    );
    for name in names {
        writeln!(
            s,
            "entry_{name}: _ThumbInstruction{name}(cpu,op); SKIM_NEXT();"
        )?;
    }
    s.push_str("}\n#undef SKIM_NEXT\n#undef SKIM_FETCH\n");
    Ok(s)
}

pub(super) fn fallback(out: &mut String, b: &BTreeMap<u32, u32>) -> Result<()> {
    let mut mask = [0u64; 4];
    for &pc in b.keys() {
        let i = (pc >> 1) as usize & 255;
        mask[i / 64] |= 1u64 << (i % 64);
    }
    writeln!(
        out,
        "fallback: {{static const uint64_t mask[4]={{{}}};threadThumb(cpu,mask);}}}}",
        mask.map(|v| format!("0x{v:x}ull")).join(",")
    )?;
    Ok(())
}
#[test]
fn sparse_page_bitmap() {
    let b = BTreeMap::from([(0x8000000, 1), (0x8000080, 1), (0x80001fe, 1)]);
    let mut s = String::new();
    fallback(&mut s, &b).unwrap();
    assert!(s.contains("0x1ull,0x1ull,0x0ull,0x8000000000000000ull"));
}
