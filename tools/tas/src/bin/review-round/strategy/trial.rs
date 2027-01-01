//! Independent-draw, intent-to-treat monitoring. Count exactly one assignment
//! per game, including those that never reach the fork. No alternate replay.
use super::{Arm, Result, forest_trial};
use std::fmt::Write;

pub(super) fn record(
    t: &mut [[usize; 8]; 2],
    id: usize,
    wins: usize,
    log: &str,
    badge: bool,
    hold: bool,
) -> Result<()> {
    let arm = Arm::assigned(id);
    if arm == Arm::Outside {
        return Ok(());
    }
    let mut line = log
        .lines()
        .filter_map(|l| l.strip_prefix("Checkpoint: Forest trial v1 "));
    let entry = line.next();
    let scored = log.contains("Checkpoint: crossing-v1 estimated scout minus keep value ");
    if line.next().is_some() || scored != entry.is_some() {
        return Err(format!("{id}: missing or duplicate experiment trace").into());
    }
    let mut band = false;
    if let Some(mark) = entry {
        let (name, v) = mark.split_once(" gain=").ok_or("bad arm")?;
        let (x, flags) = v.split_once(' ').ok_or("bad trial score")?;
        let x = x.parse::<f64>()?;
        band = Arm::margin(x);
        let seek = arm.seek(x);
        if Arm::parse(name) != Some(arm)
            || !x.is_finite()
            || flags != format!("margin={band} seek={seek}")
        {
            return Err(format!("{id}: incorrect treatment").into());
        }
        let decision = super::path(log);
        if decision != usize::from(seek) && !(hold && decision == 3) {
            return Err(format!("{id}: treatment diverged from commitment").into());
        }
    }
    let row = &mut t[usize::from(arm == Arm::Scout)];
    let late = log
        .lines()
        .any(|l| l.starts_with("battle trainer ") && l.contains(" map=3044 "));
    for (v, yes) in row.iter_mut().zip([
        true,
        band,
        wins >= 3,
        badge,
        late,
        hold,
        band && wins >= 3,
        band && badge,
    ]) {
        *v += usize::from(yes);
    }
    Ok(())
}
pub(super) fn append(
    out: &mut String,
    t: [[usize; 8]; 2],
    missing: [usize; 2],
    last: usize,
) -> Result<()> {
    if !(forest_trial::START..forest_trial::END).contains(&last) {
        return Ok(());
    }
    let expected = (last + 1 - forest_trial::START) / 2;
    let second_loss = last >= 311299;
    let required = if second_loss {
        [2663, 2673]
    } else {
        [2048, 2048]
    };
    if t.iter().zip(missing).any(|(r, m)| r[0] + m != expected) || missing != required {
        return Err("missing assigned trial games".into());
    }
    if missing != [0; 2] {
        let d = t[1][3] as i64 - t[0][3] as i64;
        let gap = if second_loss {
            "2,663 control and 2,673 scout assignments unavailable"
        } else {
            "2,048 per arm unavailable"
        };
        writeln!(
            out,
            "\n## Incomplete Forest trial: {}–{}\n\n**No promotion.** {expected} assigned per arm; {gap}. Observed totals only, no replacement draws. The assigned difference in Boulder counts (scout minus control) could be anywhere from {} to {}. See [loss record](../../FOREST-INTERRUPTION.md).\n",
            forest_trial::START,
            last,
            d - missing[0] as i64,
            d + missing[1] as i64
        )?;
        for (name, r) in ["Control", "Scout more"].into_iter().zip(t) {
            writeln!(
                out,
                "- {name}: {} observed, {} through two trainers, {} Boulder, {} Route 25, {} holds. Among {} observed marginal cases, {} through two trainers, {} Boulder.",
                r[0], r[2], r[3], r[4], r[5], r[1], r[6], r[7]
            )?;
        }
        return Ok(());
    }
    writeln!(
        out,
        "\n## Frozen Forest trial: {}–{}\n\nAll assigned draws, including lab losses. Marginal means a voluntary score in [−0.04, 0]. Only those runners can change actions.\n",
        forest_trial::START,
        last
    )?;
    writeln!(
        out,
        "|Arm|Draws|Marginal|First two|Boulder|Route 25|Holds|Marginal first two|Marginal Boulder|\n|---|---:|---:|---:|---:|---:|---:|---:|---:|"
    )?;
    for (name, r) in ["Control", "Scout more"].into_iter().zip(t) {
        write!(out, "|{name}|")?;
        for v in r {
            write!(out, "{v}|")?;
        }
        writeln!(out)?;
    }
    if last + 1 < forest_trial::END {
        writeln!(
            out,
            "\nInterim only. No early promotion. Continue the same two policies through game {}.",
            forest_trial::END - 1
        )?;
    } else {
        let p = super::rate(t[0][3] + t[1][3], 2 * expected);
        let d = t[1][3] as f64 - t[0][3] as f64;
        let noise = (2. * expected as f64 * p * (1. - p)).sqrt();
        let verdict = if t[0][3] + t[1][3] >= 20
            && d > 1.96 * noise
            && t[1][4] >= t[0][4]
            && t[1][5] <= t[0][5]
        {
            "Candidate for independent replication, not automatic adoption"
        } else {
            "Keep control; the predeclared promotion evidence was not met"
        };
        writeln!(
            out,
            "\nFinal: **{verdict}.** Boulder change {d:+.0}; equal-rate reference SD {noise:.2}. Check Route 25 and holds, not only early survival."
        )?;
    }
    Ok(())
}
#[test]
fn wrong_and_missing_arms_fail_closed() {
    let mut t = [[0; 8]; 2];
    let n = forest_trial::START;
    let l = "Checkpoint: crossing-v1 estimated scout minus keep value -0.020000; synthetic\nCheckpoint: Forest trial v1 control gain=-0.02 margin=true seek=false\nlegal: keep scout\ncommit\t3\tkeep\tkeep";
    record(&mut t, n, 1, l, false, false).unwrap();
    assert!(record(&mut t, n + 1, 1, l, false, false).is_err());
    assert!(
        record(
            &mut t,
            n,
            1,
            &l.replace("Forest trial v1", "missing"),
            false,
            false
        )
        .is_err()
    );
    assert!(
        record(
            &mut t,
            n,
            1,
            &l.replace("\tkeep\t", "\tscout\t"),
            false,
            false
        )
        .is_err()
    );
    record(&mut t, n + 1, 0, "", false, true).unwrap();
    assert_eq!(t, [[1, 1, 0, 0, 0, 0, 0, 0], [1, 0, 0, 0, 0, 1, 0, 0]]);
    assert!(append(&mut String::new(), t, [0; 2], n + 3).is_err());
}
#[test]
fn two_losses_use_directional_bounds_and_never_promote() {
    let mut t = [[0; 8]; 2];
    t[0][0] = 36864 - 2663;
    t[1][0] = 36864 - 2673;
    t[1][3] = 15;
    let last = forest_trial::END - 1;
    let mut out = String::new();
    append(&mut out, t, [2663, 2673], last).unwrap();
    assert!(out.contains("-2648 to 2688") && out.contains("No promotion"));
    assert!(append(&mut out, t, [2673, 2663], last).is_err());
    assert!(append(&mut out, [[36864; 8]; 2], [0; 2], last).is_err());
}
#[test]
fn missing_data_blocks_promotion_even_with_large_apparent_gain() {
    let mut totals = [[0; 8]; 2];
    totals[0][0] = 4096;
    totals[1][0] = 4096;
    totals[1][3] = 90;
    let last = forest_trial::START + 12288 - 1;
    let mut out = String::new();
    assert!(append(&mut out, totals, [0, 0], last).is_err());
    assert!(append(&mut out, totals, [2047, 2049], last).is_err());
    append(&mut out, totals, [2048, 2048], last).unwrap();
    assert!(out.contains("No promotion"));
    assert!(out.contains("-1958 to 2138"));
}
