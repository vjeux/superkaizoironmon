//! Experimental design check from the 12 complete waves BEFORE the locked
//! Forest pilot. No outcomes from either experimental arm enter the estimate.
use super::{Counts, N, Result, forest_trial, path, rate, visit};
use std::{fmt::Write, path::Path};

const PREFIX: &str = "Checkpoint: crossing-v1 estimated scout minus keep value ";
fn group(log: &str) -> Result<usize> {
    // Exclude rounded boundaries rather than choose an arm from the outcome.
    let mut scores = log
        .lines()
        .take_while(|s| !s.starts_with("battle trainer "))
        .filter_map(|s| s.strip_prefix(PREFIX));
    let Some(mark) = scores.next() else {
        return Ok(5);
    };
    let x = mark
        .split_once(';')
        .ok_or("invalid crossing checkpoint")?
        .0
        .parse::<f64>()?;
    if !x.is_finite() || scores.next().is_some() {
        return Err("invalid crossing history".into());
    }
    Ok(if x == 0. || x == -0.04 {
        4
    } else if x < -0.04 {
        0
    } else if x < 0. {
        1
    } else if x <= 0.04 {
        2
    } else {
        3
    })
}

#[derive(Default, Copy, Clone)]
struct Stratum {
    n: usize,
    before_menu: usize,
    hurt: usize,
    started: usize,
    two: usize,
    gym: usize,
    badge: usize,
    downstream: usize,
    holds: usize,
}
impl Stratum {
    fn record(&mut self, w: usize, state: &str, log: &str, badge: bool) -> Result<()> {
        self.n += 1;
        let first = log
            .lines()
            .find(|l| l.starts_with("battle trainer wins=1 map=1000 "));
        self.before_menu += usize::from(first.is_none() && w == 1 && state == "faint");
        if let Some(menu) = first {
            let hp = menu
                .split_once(" HP ")
                .and_then(|(_, s)| s.split_whitespace().next())
                .and_then(|s| s.split_once('/'))
                .ok_or("first trainer HP")?;
            let status = menu.split_once(" status=").ok_or("first trainer status")?.1;
            self.hurt += usize::from(hp.0 != hp.1 || status != "00");
            self.started += 1;
        }
        self.two += usize::from(w >= 3);
        self.gym += usize::from(
            log.lines()
                .any(|s| s.starts_with("battle trainer ") && s.contains(" map=6002 ")),
        );
        self.badge += usize::from(badge);
        self.downstream += usize::from(
            log.lines()
                .any(|s| s.starts_with("battle trainer ") && s.contains(" map=3044 ")),
        );
        self.holds += usize::from(state == "hold");
        Ok(())
    }
}
// Approximate two-sided 5% test at 80% power. The eligibility rate maps
// the number of affected cases back to independent draws. No optional stop.
fn per_arm(p: f64, delta: f64) -> f64 {
    let q = p + delta;
    let m = (p + q) / 2.;
    let var = |x: f64| x * (1. - x);
    ((1.96 * (2. * var(m)).sqrt() + 0.842 * (var(p) + var(q)).sqrt()) / delta).powi(2)
}
/// First eligible opportunity, before the normal final throw is resolved.
/// Repeated menus after medicine are not additional members. This is an
/// upper bound: a block or a successful fourth throw can erase the contrast.
fn can_extend(log: &str) -> bool {
    path(log) == 1
        && log
            .lines()
            .take_while(|l| !l.starts_with("battle trainer "))
            .any(|l| {
                l.starts_with("wild capture: 1 throws in budget, HP ")
                    && l.contains("a failed throw gives the opponent a turn.")
                    && !l.contains("Block confirmed")
            })
}
#[test]
fn no_helper_or_emergency_throws_in_design() {
    let prompt =
        "wild capture: 1 throws in budget, HP 21/32; a failed throw gives the opponent a turn.";
    let primary = "legal: keep scout\ncommit\t4\tscout\tgo\n";
    assert!(can_extend(&format!("{primary}{prompt}\n{prompt}")));
    for prefix in [
        "legal: scout\ncommit\t4\tscout\tforced\n",
        "legal: keep scout\ncommit\t3\tkeep\tstay\n",
    ] {
        assert!(!can_extend(&format!("{prefix}{prompt}")));
    }
    for other in [
        format!("{prompt} Block confirmed: RUN unavailable."),
        format!("battle trainer wins=1 map=1000 |\n{prompt}"),
        "wild capture: 1 throws in budget, HP 20/20; Route 6 HM partner only.".to_owned(),
    ] {
        assert!(!can_extend(&format!("{primary}{other}")));
    }
}
pub(crate) fn run(root: &Path) -> Result<String> {
    let mut fourth = Stratum::default();
    let mut rows = [Stratum::default(); 6];
    let mut total = Counts::default();
    let mut out = String::from(
        "# Does the experiment reach enough games?\n\nDesign diagnostic, not an outcome analysis. Only pre-trial originals 114,691–262,146. All 12 waves are complete. No continuations or results from the interrupted experiment. Scores are observed before any new runner is seen. A positive score favors scouting; the proposed change acts only just below zero.\n\n|Score at voluntary choice|Draws|Faint before first Forest menu|First menu|Hurt or status at entry|Two wins|Pewter|Boulder|Route 25|Holds|\n|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|\n",
    );
    for start in (forest_trial::START - 12 * N..forest_trial::START).step_by(N) {
        let wave = visit(
            &root.join(start.to_string()),
            start,
            |w, state, log, badge| {
                if w == 0 {
                    return Ok(());
                }
                let i = group(log)?;
                if i < 4 && path(log) != usize::from(i >= 2) && !(state == "hold" && path(log) == 3)
                {
                    return Err("pre-trial policy did not match score".into());
                }
                if can_extend(log) {
                    fourth.record(w, state, log, badge)?;
                }
                rows[i].record(w, state, log, badge)
            },
        )?;
        if wave.missing != [0; 2] {
            return Err("incomplete baseline".into());
        }
        total.merge(wave);
    }
    if total.gates[0] != 12 * N
        || rows.iter().map(|r| r.n).sum::<usize>() != total.gates[1]
        || rows.iter().map(|r| r.badge).sum::<usize>() != total.gates[6]
    {
        return Err("inconsistent sizing data".into());
    }
    for (label, r) in [
        "Below −0.04",
        "Between −0.04 and 0",
        "Above 0 to 0.04",
        "Above 0.04",
        "Rounded boundary",
        "Other lab winners",
    ]
    .into_iter()
    .zip(rows)
    {
        writeln!(
            out,
            "|{label}|{}|{}|{}|{}|{}|{}|{}|{}|{}|",
            r.n, r.before_menu, r.started, r.hurt, r.two, r.gym, r.badge, r.downstream, r.holds
        )?;
    }
    let m = rows[1];
    let n = total.gates[0];
    if m.n == 0 || m.badge == 0 || m.badge >= m.n {
        return Err("insufficient baseline for design".into());
    }
    let q = rate(m.n, n);
    let p = rate(m.badge, m.n);
    let baseline = rate(total.gates[6], n);
    let arm = (forest_trial::END - forest_trial::START) / 2;
    writeln!(
        out,
        "\nThe table covers {} lab winners; the denominator for policy reach is all {n} assignments. Faints before the first trainer menu exclude holds. Entry condition uses only displayed HP and status. Rounded endpoint scores are separated because historical journals have only six decimal places. Groups are selected by runner strength, **not randomized arms**. Do not subtract one row's rate from another to decide whether to scout.\n",
        total.gates[1]
    )?;
    writeln!(
        out,
        "## Dilution at the original size\n\nOnly {} of {n} games ({:.2}%) reached the interior of the proposed band. At {arm} draws per arm that would mean about {:.0} affected games and {:.1} control badges among them, against {:.1} badges across the entire arm.\n",
        m.n,
        100. * q,
        arm as f64 * q,
        arm as f64 * q * p,
        arm as f64 * baseline
    )?;
    writeln!(
        out,
        "For scale, **assume**, without claiming, that scouting increases the chance of a badge by this many percentage points inside the band and has zero effect outside it. The last two columns estimate total fresh assignments, both arms combined, for a single two-sided 5% test at 80% power.\n\n|Conditional change|Expected extra badges at original size|All-draw test|Predeclared affected-group test|\n|---|---:|---:|---:|"
    )?;
    for d in [0.0025, 0.005, 0.01] {
        writeln!(
            out,
            "|+{:.2} pp|{:.1}|{:.0}|{:.0}|",
            d * 100.,
            arm as f64 * q * d,
            2. * per_arm(baseline, d * q).ceil(),
            2. * (per_arm(p, d) / q).ceil()
        )?;
    }
    writeln!(
        out,
        "\nNormal approximation for planning only, using the historical proportions, independent draws and no losses. Sparse-event tests, guardrails or attrition may need more. The score is measured before treatment: a new study could predeclare a test among eligible runners, still counting unsuccessful catches and travel losses, and report reach and all-draw outcomes. It must not filter by whether a catch succeeded. No retrospective change to the [original decision rule](FOREST-TRIAL.md), no substitution for missing assignments, no policy promotion.\n\nReproduce with `review-round forest-design routes/blind/waves`. The command fixes the final pre-trial wave; it never looks at active games."
    )?;
    writeln!(
        out,
        "\n## Reach check: spending more balls\n\nOnly {} of {n} starts ({:.2}%) recorded a voluntary scout followed by an unblocked Forest capture menu with one ordinary throw remaining. That is an upper bound on the opportunities for extending the budget **at that menu**. Count each game once even if medicine reopens the choice. Do not include compulsory scouting or emergency and HM-partner catches. Of these starts, {} fainted before the first Forest trainer menu, {} beat the first two trainers, {} entered Pewter Gym, {} beat Brock, {} reached Route 25 and {} were holds.\n\nAt this incidence a six-wave comparison would touch about {:.0} opportunities per arm. Even a one percentage point gain conditional on this opportunity would imply only {:.1} extra badges at the original size. Do not start another short all-draw test on this mechanism alone.",
        fourth.n,
        100. * rate(fourth.n, n),
        fourth.before_menu,
        fourth.two,
        fourth.gym,
        fourth.badge,
        fourth.downstream,
        fourth.holds,
        arm as f64 * rate(fourth.n, n),
        0.01 * arm as f64 * rate(fourth.n, n)
    )?;
    Ok(out)
}
#[test]
fn eligibility_is_pre_treatment() {
    for (x, i) in [
        ("-0.1", 0),
        ("-0.021", 1),
        ("+0.04", 2),
        ("+0.1", 3),
        ("-0.040000", 4),
        ("+0.000000", 4),
    ] {
        assert_eq!(
            group(&format!(
                "{PREFIX}{x}; estimated\nbattle trainer wins=1 map=1000 | X\n{PREFIX}0.25; later"
            ))
            .unwrap(),
            i
        );
    }
    assert_eq!(group("battle trainer wins=1 map=1000 | X").unwrap(), 5);
    assert!(group(&format!("{PREFIX}NaN; bad")).is_err());
}
#[test]
fn dilution_increases_sample_size() {
    assert!(per_arm(0.003, 0.0001) > per_arm(0.01, 0.005) / 0.02);
    assert!((per_arm(0.5, 0.1) - 387.).abs() < 3.);
}
