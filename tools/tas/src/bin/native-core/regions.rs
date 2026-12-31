/// A guarded ROM region can also span ordinary straight-line code and
/// forward branches, not just a single counted loop. Divide at unspecialized
/// instructions, page edges, poll sites and bounded code-size intervals.
fn lowerable(op: u32, pc: u32) -> bool {
    transfer(op, pc).is_some() || burst::thumb_cost(op).is_some() || next_pc(pc, op, true).is_some()
}

pub(super) fn regions(block: &BTreeMap<u32, u32>) -> BTreeMap<u32, u32> {
    let mut starts = BTreeMap::new();
    let mut run = Vec::new();
    let finish = |v: &mut Vec<u32>, starts: &mut BTreeMap<u32, u32>| {
        if v.len() >= 6 {
            let first = v[0];
            for &a in v.iter() {
                starts.insert(a, first);
            }
        }
        v.clear();
    };
    for (&pc, &op) in block {
        if run.len() == 48 || run.last().is_some_and(|&p| p + 2 != pc) {
            finish(&mut run, &mut starts);
        }
        if pc >> 24 == 8
            && pc & 0xffffff < 0xfffffa
            && !(0x080008be..=0x080008c6).contains(&pc)
            && lowerable(op, pc)
        {
            run.push(pc);
        } else {
            finish(&mut run, &mut starts);
        }
    }
    finish(&mut run, &mut starts);
    starts
}

/// The gate verifies the backing bytes once at arbitrary entry. Internal
/// successors cannot modify cartridge code; any unsupported bus transaction
/// exits *before* the instruction and returns to mGBA's original operation.
pub(super) fn emit_region(
    out: &mut String,
    block: &BTreeMap<u32, u32>,
    starts: &BTreeMap<u32, u32>,
    start: u32,
) -> Result<()> {
    let end = *starts
        .range(start..)
        .take_while(|(_, s)| **s == start)
        .last()
        .unwrap()
        .0;
    let ops = (start..=end)
        .step_by(2)
        .map(|a| format!("0x{:x}u", block[&a]))
        .collect::<Vec<_>>()
        .join(",");
    let offset = start & 0xffffff;
    writeln!(
        out,
        r#"gate_{start:x}: {{
    static const uint16_t code[]={{{ops}}};
    struct GBA *g=(struct GBA*)cpu->master;struct GBAMemory *m=&g->memory;
    uint32_t a=(uint32_t)cpu->gprs[ARM_PC]-2,exitPc;
    int nonseq=cpu->memory.activeNonseqCycles16; (void)nonseq;
    if(cpu->cycles>=cpu->nextEvent)return;
    if(cpu->memory.activeSeqCycles16!=1 || !cpu->cpsr.t || !m->prefetch ||
       m->activeRegion!=REGION_CART0 || cpu->memory.activeRegion!=m->rom ||
       (cpu->memory.activeMask&0xfffffe)!=0xfffffe || m->romSize<{size}u ||
       g->idleOptimization>=IDLE_LOOP_DETECT || (g->idleOptimization==IDLE_LOOP_REMOVE && (g->idleLoop-0x{start:x}u)<sizeof(code)) ||
       cpu->memory.load8!=GBALoad8 || cpu->memory.load16!=GBALoad16 || cpu->memory.load32!=GBALoad32 ||
       cpu->memory.store8!=GBAStore8 || cpu->memory.store16!=GBAStore16 || cpu->memory.store32!=GBAStore32 ||
       memcmp((const uint8_t*)m->rom+{offset},code,sizeof(code)))goto fallback;
    uint16_t pair[2];memcpy(pair,(const uint8_t*)m->rom+(a-BASE_CART0),4);
    if(cpu->prefetch[0]!=pair[0]||cpu->prefetch[1]!=pair[1])goto fallback;
    switch(a){{"#,
        size = (end & 0xffffff) + 6
    )?;
    for addr in (start..=end).step_by(2) {
        writeln!(out, "case 0x{addr:x}:goto step_{addr:x};")?;
    }
    writeln!(out, "default:goto fallback;}}")?;
    for addr in (start..=end).step_by(2) {
        let op = block[&addr];
        writeln!(
            out,
            "step_{addr:x}: if(cpu->cycles>=cpu->nextEvent){{exitPc=0x{addr:x}u;goto done_{start:x};}}"
        )?;
        if let Some(target) = next_pc(addr, op, true) {
            let test = if op >= 0xe000 {
                "1".to_owned()
            } else {
                format!("ARMTestCondition(cpu,{})", (op >> 8) & 15)
            };
            if (start..=end).contains(&target) {
                writeln!(
                    out,
                    "if({test}){{cpu->cycles+=5+nonseq;g->lastJump=0x{target:x}u;m->lastPrefetchedPc=0;goto step_{target:x};}}cpu->cycles+=2;"
                )?;
            } else {
                writeln!(
                    out,
                    "if({test}){{cpu->gprs[ARM_PC]=0x{:x}u;LOAD_16(cpu->prefetch[0],0x{:x}u,m->rom);LOAD_16(cpu->prefetch[1],0x{:x}u,m->rom);goto fallback;}}cpu->cycles+=2;",
                    addr + 2,
                    addr & 0xffffff,
                    (addr + 2) & 0xffffff
                )?;
            }
        } else if let Some(t) = transfer(op, addr) {
            emit_mem(out, &t, addr)?;
        } else {
            writeln!(out, "_thumbTable[{}](cpu,0x{op:x}u);", op >> 6)?;
        }
    }
    writeln!(
        out,
        r#"exitPc=0x{:x}u;
done_{start:x}:
    cpu->gprs[ARM_PC]=exitPc+2;
    LOAD_16(cpu->prefetch[0],exitPc-BASE_CART0,m->rom);
    LOAD_16(cpu->prefetch[1],exitPc+2-BASE_CART0,m->rom);
    return;
}}"#,
        end + 2
    )?;
    Ok(())
}
