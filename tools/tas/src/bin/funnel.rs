//! Post-mortem counts, never reads ROMs, seeds, battle memory or live draws.
use std::{env, fs, path::Path};
fn classify(status: &str) -> &'static str {
    if status == "all three starters banned" {
        return "invalid/starter";
    }
    if status.contains("lead fainted") || status.ends_with("battle outcome 2") {
        return "fainted";
    }
    if status == "retired after lab" {
        return "voluntary/post-lab";
    }
    if status.contains("retire:") || status.ends_with("five starter balls spent") {
        return "voluntary/capture";
    }
    if status.contains("retired:") {
        return "equipment-or-ability guard";
    }
    if status.contains("no permitted modeled move") || status.contains("no modeled legal move") {
        return "unresolved move menu";
    }
    if status == "stage complete" {
        return "route limit";
    }
    "other controller stop"
}
#[test]
fn never_count_stops_as_losses() {
    assert_eq!(classify("retired after lab"), "voluntary/post-lab");
    assert_eq!(
        classify("retire: unsafe to keep looking"),
        "voluntary/capture"
    );
    assert_eq!(
        classify("t47,45: retired: held item after lab or catch"),
        "equipment-or-ability guard"
    );
    assert_eq!(classify("done: lead fainted"), "fainted");
    assert_eq!(classify("unrecognized state"), "other controller stop");
}
fn main() -> Result<(), Box<dyn std::error::Error>> {
    for d in env::args().skip(1) {
        let root = Path::new(&d);
        let rows = fs::read_to_string(root.join("results.tsv"))?;
        let mut reasons = std::collections::BTreeMap::new();
        for row in rows.lines() {
            let (_, status) = row.split_once("status=").ok_or("missing outcome")?;
            *reasons.entry(classify(status)).or_insert(0usize) += 1;
        }
        assert_eq!(rows.lines().count(), reasons.values().sum::<usize>());
        println!("{d}: raw endpoints (before any append-only continuations): {reasons:?}");
        let mut n = [0usize; 12];
        let mut pivot = [0usize; 5];
        let mut raw = [0usize; 20];
        let mut lead = [0usize; 5];
        let mut levels = [[0usize; 4]; 7];
        let mut turns = 0;
        let mut open = 0;
        let mut medicine = 0;
        let mut drops = 0;
        let mut attacks = 0;
        let mut status = 0;
        for (i, row) in rows.lines().enumerate() {
            let wins = row
                .split_once("wins=")
                .ok_or("wins")?
                .1
                .split_whitespace()
                .next()
                .unwrap()
                .parse::<usize>()?;
            n[0] += 1;
            if wins == 0 {
                continue;
            }
            n[1] += 1;
            if row.ends_with("retired after lab") {
                n[2] += 1;
                continue;
            }
            let text = fs::read_to_string(root.join(format!("{:06}.log", i + 1)))?;
            let after = text.split_once("won trainer").ok_or("no lab win")?.1;
            let committed = after.lines().any(|l| l.starts_with("commit\t"));
            let branch = if committed { &mut pivot } else { &mut lead };
            branch[0] += 1;
            let first = after.lines().find(|l| l.starts_with("choice\t"));
            if let Some(m) = first {
                n[3] += 1;
                branch[1] += 1;
                let lv = m
                    .split_once(" L")
                    .unwrap()
                    .1
                    .split_whitespace()
                    .next()
                    .unwrap()
                    .parse::<usize>()?
                    .clamp(5, 11)
                    - 5;
                levels[lv][0] += 1;
                levels[lv][1] += usize::from(wins >= 2);
                levels[lv][2] += usize::from(wins >= 6);
                levels[lv][3] += usize::from(wins >= 9);
                let first = after.split("won trainer").next().unwrap();
                turns += first.matches("choice\t").count();
                open += 1;
                medicine += usize::from(first.contains("medicine\t"));
                drops += usize::from(
                    first.contains("SUPERPOWER pp=")
                        || first.contains("OVERHEAT pp=")
                        || first.contains("PSYCHO BOOST pp="),
                );
                for l in first
                    .lines()
                    .filter(|l| l.starts_with("display\t") && l.contains(" USED "))
                {
                    attacks += 1;
                    status += usize::from(
                        [
                            "SING!",
                            "SPORE!",
                            "HYPNOSIS!",
                            "LOVELY KISS!",
                            "SLEEP POWDER!",
                            "THUNDER WAVE!",
                            "GLARE!",
                            "WILL-O-WISP!",
                            "CONFUSE RAY!",
                            "TOXIC!",
                        ]
                        .iter()
                        .any(|&s| l.contains(s)),
                    );
                }
            }
            raw[wins.min(19)] += 1;
            for (j, k) in [2, 3, 4, 5, 6, 7, 8, 9].into_iter().enumerate() {
                n[4 + j] += usize::from(wins >= k)
            }
            for (j, k) in [2, 6, 9].into_iter().enumerate() {
                branch[2 + j] += usize::from(wins >= k)
            }
        }
        println!(
            "{d}: draws/lab wins/retired/first choice, then >=2..9 trainer wins {n:?}\npost-lab/first choice/first win/forest/Brock: pivot-commit {pivot:?}, other {lead:?}\nfirst level 5..11+ /first choice/first win/forest/Brock: {levels:?}\n{open} openings {turns} choices {medicine} used bag {drops} dropping moves {status}/{attacks} selected status reveals. Wins histogram: {raw:?}"
        );
    }
    Ok(())
}
