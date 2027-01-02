//! Strategy review operates on complete, sealed public waves, never in a
//! game. All rates include the original draw once; no longest-run selection.
use super::{
    Result,
    forest_trial::{self, Arm},
};
use std::{collections::BTreeMap, fmt::Write, fs, path::Path};

#[path = "strategy/approach.rs"]
mod approach;
#[path = "strategy/design.rs"]
pub(super) mod design;
#[path = "strategy/frontier.rs"]
pub(super) mod frontier;
#[path = "strategy/opening.rs"]
mod opening;
#[path = "strategy/trial.rs"]
mod trial;
const N: usize = 12_288;
const K: usize = 6;
const LABELS: [&str; 9] = [
    "Draws",
    "Lab won",
    "First Forest trainer beaten",
    "First two beaten",
    "Five Forest trainers beaten",
    "Pewter gym menu",
    "Boulder Badge",
    "Route 25 menu",
    "Celadon gym menu",
];
#[derive(Clone, Copy, Default, Debug, PartialEq, Eq)]
struct Counts {
    gates: [usize; 9],
    // exclusive outcomes before three wins, other confirmed progress separate
    stopped: [usize; 3],
    held: usize,
    banned: usize,
    // [starters kept, elective scouts, compulsory scouts, other] × [started, two wins in Forest, Brock]
    paths: [[usize; 3]; 4],
    opening: opening::Profile,
    trial: [[usize; 8]; 2],
    missing: [usize; 2],
}
fn path(log: &str) -> usize {
    // Classify the original decision, NOT the success of the catch. If a
    // scout catches nothing or dies on a throw, it still counts as scouting.
    let mut offered = false;
    for line in log.lines() {
        if line.starts_with("battle trainer ") {
            break;
        }
        if let Some(menu) = line.strip_prefix("legal: ") {
            offered = menu.split_whitespace().any(|a| a == "keep")
                && menu.split_whitespace().any(|a| a == "scout");
        }
        if let Some(commit) = line.strip_prefix("commit\t") {
            match commit.split('\t').nth(1) {
                Some("keep") if offered => return 0,
                Some("scout") => return if offered { 1 } else { 2 },
                _ => offered = false,
            }
        }
    }
    3
}
impl Counts {
    fn game(&mut self, wins: usize, state: &str, log: &str, brock: bool) -> Result<()> {
        match state {
            "hold" => self.held += 1,
            "no-starter" if wins == 0 => self.banned += 1,
            "faint" => {
                if wins < 3 {
                    self.stopped[wins] += 1;
                }
            }
            _ => return Err("invalid wave outcome".into()),
        }
        let mut menus = [false; 3];
        for l in log.lines().filter(|l| l.starts_with("battle trainer ")) {
            for (hit, marker) in menus
                .iter_mut()
                .zip([" map=6002 ", " map=3044 ", " map=10016 "])
            {
                *hit |= l.contains(marker);
            }
        }
        for (n, entered) in self.gates.iter_mut().zip([
            true,
            wins >= 1,
            wins >= 2,
            wins >= 3,
            wins >= 6,
            menus[0],
            brock,
            menus[1],
            menus[2],
        ]) {
            *n += usize::from(entered);
        }
        if wins >= 1 {
            self.opening.record(wins, state, log, brock);
            let p = &mut self.paths[path(log)];
            p[0] += 1;
            p[1] += usize::from(wins >= 3);
            p[2] += usize::from(brock);
        }
        Ok(())
    }
    fn merge(&mut self, s: Self) {
        for (a, b) in self.gates.iter_mut().zip(s.gates) {
            *a += b;
        }
        for (a, b) in self.stopped.iter_mut().zip(s.stopped) {
            *a += b;
        }
        self.held += s.held;
        self.opening.merge(s.opening);
        for (a, b) in self.missing.iter_mut().zip(s.missing) {
            *a += b;
        }
        for (arm, other) in self.trial.iter_mut().zip(s.trial) {
            for (a, b) in arm.iter_mut().zip(other) {
                *a += b;
            }
        }
        self.banned += s.banned;
        for (a, b) in self.paths.iter_mut().zip(s.paths) {
            for (x, y) in a.iter_mut().zip(b) {
                *x += y;
            }
        }
    }
}
fn badges(line: &str) -> Result<BTreeMap<usize, usize>> {
    let mut list = BTreeMap::new();
    let raw = line
        .strip_prefix("Boulder Badge observed (game, trainer wins at stop): [")
        .and_then(|s| s.strip_suffix("]."))
        .ok_or("missing badge ledger")?;
    if raw.is_empty() {
        return Ok(list);
    }
    for row in raw
        .strip_prefix('(')
        .and_then(|s| s.strip_suffix(')'))
        .ok_or("malformed badge records")?
        .split("), (")
    {
        let (id, w) = row.split_once(", ").ok_or("badge pair")?;
        if list.insert(id.parse()?, w.parse()?).is_some() {
            return Err("duplicate badge".into());
        }
    }
    Ok(list)
}
fn load(dir: &Path, first: usize) -> Result<Counts> {
    visit(dir, first, |_, _, _, _| Ok(()))
}
// An optional offline diagnostic sees public, completed observations only.
// In particular it never receives a game number, seed or starter order.
fn visit(
    dir: &Path,
    first: usize,
    mut observe: impl FnMut(usize, &str, &str, bool) -> Result<()>,
) -> Result<Counts> {
    let mut c = Counts::default();
    let readme = fs::read_to_string(dir.join("README.md"))?;
    if readme.lines().next() != Some(&format!("# Blind wave {first}")) {
        return Err("wrong wave".into());
    }
    let mut winners = badges(
        readme
            .lines()
            .find(|l| l.starts_with("Boulder Badge observed"))
            .ok_or("missing Boulder count")?,
    )?;
    let index = fs::read_to_string(dir.join("index.tsv"))?;
    let mut paired_ids = String::new();
    let mut rows = index.lines();
    if rows.next()
        != Some("game\tseed\torder\tframes\twins\tdecisions\tstate\treview\tlast_fingerprint")
    {
        return Err("unexpected wave index".into());
    }
    for (i, row) in rows.enumerate() {
        // Ignore seed and starter order. They are never features.
        let values: Vec<_> = row.split('\t').collect();
        let [id, _, _, frames, wins, _, state, _, fp] = values[..] else {
            return Err("invalid row length".into());
        };
        let n = id.parse::<usize>()?;
        if state == "unavailable" {
            if n != first + i
                || !matches!((first, i % 3), (forest_trial::START, 1) | (311299, 2))
                || i >= N
                || !frames.is_empty()
                || !wins.is_empty()
                || !values[5].is_empty()
                || values[7] != "worker-loss"
                || fp != "-"
                || winners.contains_key(&n)
            {
                return Err("unrecognized missing observation".into());
            }
            c.missing[usize::from(Arm::assigned(n) == Arm::Scout)] += 1;
            continue;
        }
        if first == 311299 && i % 3 == 2 && n != super::wave::interruption::FRAGMENT {
            writeln!(paired_ids, "{n}")?;
        }
        let w = wins.parse::<usize>()?;
        if n != first + i || fp.len() != 64 || i >= N {
            return Err("wave gap, overlap or missing replay".into());
        }
        let badge = winners.remove(&n);
        if badge.is_some_and(|b| b != w || w < 8) {
            return Err("inconsistent Boulder receipt".into());
        }
        let log = if w == 0 {
            String::new()
        } else {
            let t = fs::read_to_string(dir.join(format!("{:05}/{n}.txt", n / 100 * 100)))?;
            let marker = format!("ended: frames={frames} wins={w} status=");
            if !t.lines().any(|l| l.starts_with(&marker)) {
                return Err(format!("mismatched journal {n}").into());
            }
            t
        };
        trial::record(&mut c.trial, n, w, &log, badge.is_some(), state == "hold")?;
        c.game(w, state, &log, badge.is_some())?;
        observe(w, state, &log, badge.is_some())?;
    }
    if !winners.is_empty()
        || c.gates[0] + c.missing.iter().sum::<usize>() != N
        || match first {
            forest_trial::START => c.missing != [2048; 2],
            311299 => {
                c.missing != [615, 625]
                    || super::bank_ids_digest(&paired_ids)? != super::wave::interruption::PAIRED
            }
            _ => c.missing != [0; 2],
        }
        || c.paths.iter().map(|p| p[0]).sum::<usize>() != c.gates[1]
    {
        return Err("incomplete wave review".into());
    }
    Ok(c)
}
// Conditional continuation, NOT an estimate of changing the original choice.
// Read every Boulder journal from closed waves in a fixed cohort. Never
// sample winners past this point, use a seed feature, or substitute extensions.
pub(super) fn runner_depth(root: &Path) -> Result<()> {
    let mut rows = [[0usize; 6]; 4];
    let mut draws = 0;
    for first in (65539..262147)
        .step_by(N)
        .chain((335875..655363).step_by(N))
    {
        let dir = root.join(first.to_string());
        let text = fs::read_to_string(dir.join("README.md"))?;
        if text.lines().next() != Some(&format!("# Blind wave {first}")) {
            return Err("wrong cohort".into());
        }
        let winners = badges(
            text.lines()
                .find(|l| l.starts_with("Boulder Badge observed"))
                .ok_or("missing badge list")?,
        )?;
        let index = fs::read_to_string(dir.join("index.tsv"))?;
        if index.lines().count() != N + 1 {
            return Err("incomplete wave".into());
        }
        let mut count = 0;
        for (i, row) in index.lines().skip(1).enumerate() {
            let f: Vec<_> = row.split('\t').collect();
            let n = first + i;
            if f.len() != 9
                || f[0].parse::<usize>()? != n
                || f[8].len() != 64
                || !matches!(f[6], "hold" | "faint" | "no-starter")
            {
                return Err("incomplete record".into());
            }
            let Some(&w) = winners.get(&n) else {
                continue;
            };
            let log = fs::read_to_string(dir.join(format!("{:05}/{n}.txt", n / 100 * 100)))?;
            if w != f[4].parse::<usize>()?
                || !log.contains(&format!("ended: frames={} wins={w} status=", f[3]))
            {
                return Err("mismatched ending".into());
            }
            let r = &mut rows[path(&log)];
            r[0] += 1;
            r[5] += usize::from(f[6] == "hold");
            for (j, map) in [3044, 9006, 1089, 10016].into_iter().enumerate() {
                let marker = format!(" map={map} | ");
                r[j + 1] += usize::from(
                    log.lines()
                        .any(|s| s.starts_with("battle trainer ") && s.contains(&marker)),
                );
            }
            count += 1;
        }
        if count != winners.len() {
            return Err("missing Boulder runner".into());
        }
        draws += N;
    }
    println!(
        "{draws} assignments. Conditional on earning Boulder, by original decision (not catch success). Boulder, Route 25, Surge gym, Tower rival, Celadon gym, holds. Menus are not badges."
    );
    for (name, row) in ["keep", "elective scout", "required scout", "unclassified"]
        .iter()
        .zip(rows)
    {
        println!("{name}: {row:?}");
    }
    Ok(())
}
fn rate(x: usize, n: usize) -> f64 {
    x as f64 / n as f64
}
fn report(first: usize, a: Counts, b: Counts, current: Counts) -> Result<String> {
    let assigned = |x: &Counts| x.gates[0] + x.missing.iter().sum::<usize>();
    if assigned(&a) != K * N || assigned(&b) != K * N {
        return Err("two complete assignment windows required".into());
    }
    if a.missing != [0; 2] || b.missing != [0; 2] {
        let mut out = String::from("# Strategy review: incomplete observation window\n\n");
        writeln!(
            out,
            "[Worker loss](../../FOREST-INTERRUPTION.md) prevents a valid full-window comparison. Earlier: {} observed of {} assigned. Recent: {} observed of {} assigned. Counts below exclude unavailable outcomes. No per-draw improvement or regression inferred.\n",
            a.gates[0],
            K * N,
            b.gates[0],
            K * N
        )?;
        writeln!(
            out,
            "|Observed checkpoint|Earlier|Recent|Latest wave|\n|---|---:|---:|---:|"
        )?;
        for (i, name) in LABELS.iter().enumerate() {
            writeln!(
                out,
                "|{name}|{}|{}|{}|",
                a.gates[i], b.gates[i], current.gates[i]
            )?;
        }
        writeln!(
            out,
            "\nLatest wave: {} holds, {} no-starter records, {} unavailable. Confirmed faints before the first win, after one and after two: {:?}.\n\n**Review priority:** retain verified evidence as individual games finish. Complete the preassigned draws without replacements. Keep the original scouting rule. The interrupted study did not justify changing it.\n\n**Design check:** [the pre-trial analysis](../../FOREST-DESIGN.md) found that only 4.43% of assignments could change near the cutoff. Another trial of the same size would have little sensitivity. Before testing a new policy, measure how often its first different decision is available, project the number of observable badge events, and count all outcomes from that point. A fourth-throw change alone reaches only 1.18% of historical starts. Prioritize a broader decision, such as the first trainer battle, and verify that a change survives through Brock rather than selecting on opening wins.",
            current.held,
            current.banned,
            current.missing.iter().sum::<usize>(),
            current.stopped
        )?;
        b.opening.append(&mut out, b.gates[1], b.gates[0])?;
        trial::append(&mut out, b.trial, b.missing, first + N - 1)?;
        return Ok(out);
    }
    let mut out = String::from("# Strategy review: progress per independent draw\n\n");
    writeln!(
        out,
        "Two consecutive windows of {} draws each. Earlier: {}–{}. Recent: {}–{}. The last wave alone is shown for diagnosis, not as a separate sample. These are mixed policies, not a randomized experiment.\n",
        N * K,
        first - (2 * K - 1) * N,
        first - (K - 1) * N - 1,
        first - (K - 1) * N,
        first + N - 1
    )?;
    writeln!(
        out,
        "|Checkpoint|Earlier|Recent|Latest wave|Change per 10,000 draws|\n|---|---:|---:|---:|---:|"
    )?;
    for (i, name) in LABELS.iter().enumerate() {
        writeln!(
            out,
            "|{name}|{}|{}|{}|{:+.2}|",
            a.gates[i],
            b.gates[i],
            current.gates[i],
            10000. * (rate(b.gates[i], K * N) - rate(a.gates[i], K * N))
        )?;
    }
    writeln!(
        out,
        "\nOriginal records only: extensions never add draws or replace original endpoints. Recent window: {} holds and {} no-starter records (earlier: {} and {}). Neither is counted as a faint. Menus are witnessed decisions, not badges. The fixed route fights the lab rival, then the first five Forest trainers before the optional rival.\n",
        b.held, b.banned, a.held, a.banned
    )?;
    writeln!(
        out,
        "## Where did runs end?\n\nRecent confirmed faints by trainer victories: {} before the first win, {} after one and {} after two. That includes travel and capture losses, not just battles with the next trainer.\n",
        b.stopped[0], b.stopped[1], b.stopped[2]
    )?;
    writeln!(
        out,
        "|Original choice after lab|Starts|First two Forest wins|Boulder|\n|---|---:|---:|---:|"
    )?;
    for (label, row) in [
        "Elective keep",
        "Elective scout, including failed catches",
        "Scout without keep offered",
        "No classified choice",
    ]
    .iter()
    .zip(b.paths)
    {
        writeln!(out, "|{label}|{}|{}|{}|", row[0], row[1], row[2])?;
    }
    writeln!(
        out,
        "\nThe groups start with different runners. Comparing keep with scout directly would reward selection bias.\n"
    )?;
    let p = rate(a.gates[6] + b.gates[6], 2 * N * K);
    let delta = b.gates[6] as f64 - a.gates[6] as f64;
    let noise = (2. * (K * N) as f64 * p * (1. - p)).sqrt();
    let verdict = if a.gates[6] + b.gates[6] < 20 || delta.abs() <= 1.96 * noise {
        "No clear change in Boulder rate"
    } else if delta < 0. {
        "Investigate a possible Boulder regression"
    } else {
        "Boulder rate rose; require a controlled replication"
    };
    writeln!(
        out,
        "## What should change next?\n\n**{verdict}.** Difference: {delta:+.0} badges, versus about {noise:.1} for one standard deviation under an equal-rate binomial reference. This is a screening signal only: overlapping reviews, policy changes and repeated looks prevent causal claims. A new record never promotes a policy.\n"
    )?;
    if a.gates[5] > 0 && b.gates[5] > 0 {
        writeln!(
            out,
            "Pewter arrivals converting to Boulder: {:.2}% earlier vs {:.2}% recent. Those are different survivors, not a controlled comparison.\n",
            100. * rate(a.gates[6], a.gates[5]),
            100. * rate(b.gates[6], b.gates[5])
        )?;
    }
    let (focus, test) = if b.held > 2 * a.held.max(1) {
        (
            "controller stops",
            "audit the largest class of holds before attributing losses to strategy",
        )
    } else if b.gates[5] > a.gates[5] && b.gates[6] <= a.gates[6] {
        (
            "getting stronger runners through Pewter",
            "more gym arrivals did not yield more badges. Compare carrying scarce coverage and medicine across the two Pewter battles rather than optimizing just the camper",
        )
    } else if b.gates[3] * 2 < b.gates[1] && b.paths[0][0] > 0 && b.paths[1][0] > 0 {
        (
            "the opening route and trainer battles",
            "use the opening profile below to distinguish decisions with tactical alternatives from losses where only the approach can change. Do not rerun the narrow scouting comparison without a new mechanism and adequate reach",
        )
    } else if b.gates[5] * 2 < b.gates[3] {
        (
            "the rest of Viridian Forest",
            "compare recovery and PP use before the next trainer",
        )
    } else if b.gates[6] * 2 < b.gates[5] {
        (
            "Pewter gym",
            "compare medicine and PP carried into the leader fight",
        )
    } else {
        (
            "post-Brock survival",
            "compare reaching Route 25 while retaining useful PP and medicine",
        )
    };
    writeln!(
        out,
        "Next experiment: **{focus}**: {test}. Screen on matched synthetic scenarios, then freeze one challenger and a control. Assign independent games before play. Measure the first two Forest wins per draw for fast feedback, Boulder per draw as the primary early milestone, and Route 25 per draw as a downstream check. Do not ship on a simulated gain, a record, or an underpowered tie. Preserve every draw and every hold."
    )?;
    b.opening.append(&mut out, b.gates[1], b.gates[0])?;
    trial::append(&mut out, b.trial, b.missing, first + N - 1)?;
    Ok(out)
}
/// Use the newly verified stage for the final wave before atomic publication.
pub(super) fn compare(root: &Path, latest: usize, stage: Option<&Path>) -> Result<String> {
    if latest < 65539 + 11 * N || !(latest - 65539).is_multiple_of(N) {
        return Err("need 12 consecutive full waves ending at a valid wave start".into());
    }
    let mut totals = [Counts::default(); 2];
    let mut last = Counts::default();
    for i in 0..2 * K {
        let first = latest - (2 * K - 1 - i) * N;
        let dir = root.join(first.to_string());
        let source = if first == latest {
            stage.unwrap_or(&dir)
        } else {
            &dir
        };
        last = load(source, first).map_err(|e| format!("wave {first}: {e}"))?;
        totals[i / K].merge(last);
    }
    report(latest, totals[0], totals[1], last)
}
#[test]
fn distinguish_intent_from_capture_success() {
    let mut c = Counts::default();
    c.game(1,"faint","legal: keep scout\ncommit\t3\tscout\tsearch\nlegal: catch pass keep\ncommit\t4\tkeep\tleave",false).unwrap();
    c.game(1, "hold", "legal: scout\ncommit\t2\tscout\trequired", false)
        .unwrap();
    c.game(0, "no-starter", "", false).unwrap();
    c.game(
        8,
        "hold",
        "legal: keep scout\ncommit\t4\tkeep\tstay\nbattle trainer wins=7 map=6002 |",
        true,
    )
    .unwrap();
    assert_eq!(c.gates, [4, 3, 1, 1, 1, 1, 1, 0, 0]);
    assert_eq!(c.stopped, [0, 1, 0]);
    assert_eq!(c.held, 2);
    assert_eq!(c.paths, [[1, 1, 1], [1, 0, 0], [1, 0, 0], [0; 3]]);
}
#[test]
fn badge_count_cannot_double_count_or_use_wins_as_a_proxy() {
    assert!(
        badges("Boulder Badge observed (game, trainer wins at stop): [(123, 8), (123, 9)].")
            .is_err()
    );
    assert!(
        badges("Boulder Badge observed (game, trainer wins at stop): [].")
            .unwrap()
            .is_empty()
    );
    let mut c = Counts::default();
    c.game(9, "faint", "", false).unwrap();
    assert_eq!(c.gates[6], 0);
}
#[test]
fn a_record_is_not_a_rate_improvement() {
    let mut a = Counts::default();
    a.gates[0] = K * N;
    a.gates[6] = 201;
    let mut b = a;
    b.gates[6] = 190;
    b.gates[8] = 3;
    let text = report(200707, a, b, b).unwrap();
    assert!(text.contains("No clear change"));
    assert!(text.contains("65539–139266"));
    assert!(text.contains("139267–212994"));
    b.gates[6] = 90;
    assert!(
        report(200707, a, b, b)
            .unwrap()
            .contains("possible Boulder regression")
    );
}
