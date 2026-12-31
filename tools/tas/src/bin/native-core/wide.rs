//! Optimistic whole-body scheduling: execute a non-reentrant slice only
//! when its worst-case cost fits. The exact small-step path handles a tail.
use super::{Result, burst, next_pc};
use std::{collections::BTreeMap, fmt::Write};

pub(super) fn enter(
    out: &mut String,
    ops: &BTreeMap<u32, u32>,
    start: u32,
    end: u32,
) -> Result<()> {
    let mut cost = 0;
    let mut half = 0;
    let mut word = 0;
    for (&pc, &op) in ops.range(start..=end) {
        if let Some(n) = burst::arm_cost(op) {
            cost += n;
        } else if let Some(t) = super::decode(op) {
            cost += if t.load { 3 } else { 2 };
            if t.width == 4 {
                word += 1;
            } else {
                half += 1;
            }
        } else if next_pc(pc, op, false).is_some() {
            cost += 3;
        } else {
            cost += 1;
        }
    }
    // A taken backward edge (including a jump to self) exits or rechecks
    // the budget. Thus each stretch visits each PC at most once. A skipped
    // conditional is one cycle and an unsupported instruction side-exits.
    writeln!(
        out,
        r#"
    int w16=m->waitstatesNonseq16[REGION_WORKING_RAM],w32=m->waitstatesNonseq32[REGION_WORKING_RAM];
    if(m->waitstatesNonseq16[REGION_CART0]>w16)w16=m->waitstatesNonseq16[REGION_CART0];
    if(m->waitstatesNonseq32[REGION_CART0]>w32)w32=m->waitstatesNonseq32[REGION_CART0];
    if(w16<0 || w32<0)return false;
    const int bound={cost}+{half}*w16+{word}*w32;
    if(cpu->nextEvent-cpu->cycles<bound)return false;
    // Keep the register file private to this instruction group. Only ALU
    // operations access it: memory/branch handling is generated separately.
    struct ARMCore *real=cpu;
    struct ARMCore local;
    local.regs=cpu->regs;local.cycles=cpu->cycles;local.nextEvent=cpu->nextEvent;
    local.shifterOperand=cpu->shifterOperand;local.shifterCarryOut=cpu->shifterCarryOut;
    local.memory.activeSeqCycles32=0;
    cpu=&local;
"#
    )?;
    Ok(())
}

pub(super) const EXIT: &str = r#"
    real->regs=cpu->regs;real->cycles=cpu->cycles;
    real->shifterOperand=cpu->shifterOperand;real->shifterCarryOut=cpu->shifterCarryOut;
    cpu=real;
"#;

/// Emit ordinary non-flag-setting ALU operations directly. Reuse the pinned
/// shifter for exact side effects; flag writers remain original ISA calls.
pub(super) fn alu(out: &mut String, op: u32) -> Result<bool> {
    if op & 0x00100000 != 0 {
        return Ok(false);
    }
    let shift = if op & 0x02000000 != 0 {
        "_immediate"
    } else {
        ["_shiftLSL", "_shiftLSR", "_shiftASR", "_shiftROR"][((op >> 5) & 3) as usize]
    };
    let rhs = match op >> 21 & 15 {
        0 => "a&b",
        1 => "a^b",
        2 => "a-b",
        3 => "b-a",
        4 => "a+b",
        5 => "a+b+cpu->cpsr.c",
        6 => "a-b-!cpu->cpsr.c",
        7 => "b-a-!cpu->cpsr.c",
        12 => "a|b",
        13 => "b",
        14 => "a&~b",
        15 => "~b",
        _ => return Ok(false),
    };
    let reg = op >> 12 & 15;
    let lhs = if matches!(op >> 21 & 15, 13 | 15) {
        String::new()
    } else {
        format!("uint32_t a=cpu->gprs[{}];", op >> 16 & 15)
    };
    writeln!(
        out,
        "{{++cpu->cycles;{shift}(cpu,0x{op:x}u);{lhs}uint32_t b=cpu->shifterOperand;cpu->gprs[{reg}]={rhs};}}"
    )?;
    Ok(true)
}
