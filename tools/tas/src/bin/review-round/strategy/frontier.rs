//! A curriculum of runners reaching hard segments, not a selection of winners.
//! Read only verified, closed, public journals. Export no IDs, opponent, future
//! actions, subsequent outcomes, RNG, or emulator state. One row per entry.
use super::{N, Result, visit};
use std::{fmt::Write, path::Path};
const GATES: [&str; 15] = [
    "Forest",
    "Pewter",
    "Boulder",
    "Moon",
    "Cerulean rival",
    "Bridge",
    "Misty gym",
    "Route 25",
    "Anne",
    "Surge gym",
    "Route 9",
    "Tunnel",
    "Tower rival",
    "Erika gym",
    "Hideout guard",
];
fn gate(map: usize) -> Option<usize> {
    Some(match map {
        1000 => 0,
        6002 => 1,
        1001..=1003 => 3,
        3003 => 4,
        3043 => 5,
        7005 => 6,
        3044 => 7,
        1006 => 8,
        9006 => 9,
        3027 => 10,
        1081 | 1082 => 11,
        1089 => 12,
        10016 => 13,
        10014 => 14,
        _ => return None,
    })
}
fn menu(entry: &str) -> Result<String> {
    let mut lines = entry.lines();
    let header = lines.next().ok_or("missing public runner")?;
    let body = header.split_once(" | ").ok_or("no runner separator")?.1;
    let (who, rest) = body.split_once(" HP ").ok_or("no HP")?;
    let (name, level) = who.rsplit_once(" L").ok_or("no level")?;
    let (health, details) = rest.split_once(' ').ok_or("no visible stats")?;
    let (ability, stats) = details
        .split_once(" effective [hp,atk,def,spe,spa,spd]=[")
        .ok_or("no public spread")?;
    let (spread, status) = stats.split_once("] status=").ok_or("no status")?;
    let mut s = format!(
        "{name}\t{level}\t{health}\t{ability}\t{}\t{status}",
        spread.replace(' ', "")
    );
    for i in 1..=4 {
        let p = format!("{i}: ");
        let slot = lines
            .find_map(|l| l.strip_prefix(&p))
            .ok_or("incomplete entry moves")?;
        let (m, meta) = slot.split_once(" power=").ok_or("missing move")?;
        let pp = meta
            .split_once(" PP ")
            .and_then(|(_, x)| x.split_whitespace().next())
            .ok_or("no PP")?;
        write!(s, "\t{m}\t{pp}")?;
    }
    Ok(s)
}
fn one(dir: &Path, start: usize) -> Result<([usize; 15], String, usize)> {
    let mut rows = String::new();
    let mut count = [0; 15];
    let mut held = 0;
    let totals = visit(dir, start, |w, state, log, badge| {
        if w == 0 {
            return Ok(());
        }
        let mut seen = [false; 15];
        seen[2] = badge;
        for entry in log.split("\nbattle trainer wins=").skip(1) {
            let head = entry.lines().next().ok_or("empty menu")?;
            let map = head
                .split_once(" map=")
                .and_then(|x| x.1.split_whitespace().next())
                .ok_or("missing map")?
                .parse()?;
            let Some(i) = gate(map) else {
                continue;
            };
            if seen[i] {
                continue;
            }
            seen[i] = true;
            if matches!(i, 1 | 6 | 9 | 11 | 13 | 14) {
                let segment = entry.split_once("\ncommit\t").map_or(entry, |x| x.0);
                match menu(segment) {
                    Ok(line) => writeln!(rows, "{i}\t{line}")?,
                    Err(_) if state == "hold" => held += 1,
                    Err(e) => return Err(format!("{} entry: {e}", GATES[i]).into()),
                }
            }
        }
        for (v, x) in count.iter_mut().zip(seen) {
            *v += usize::from(x);
        }
        Ok(())
    })?;
    if totals.gates[0] != N
        || totals.gates[6] != count[2]
        || totals.gates[5] != count[1]
        || totals.gates[7] != count[7]
        || totals.gates[8] != count[13]
    {
        return Err("incomplete or inconsistent archive".into());
    }
    Ok((count, rows, held))
}
pub(crate) fn run(root: &Path, dest: &Path) -> Result<()> {
    let mut bank = String::new();
    let mut totals = [0; 15];
    let mut omitted = 0;
    let mut draws = 0;
    // Every full-size complete wave here, with the interrupted pilot omitted
    // as a block. No filtering on an individual runner's fate.
    let starts: Vec<_> = (65539..262147)
        .step_by(N)
        .chain((335875..520195).step_by(N))
        .collect();
    for batch in starts.chunks(6) {
        let jobs = std::thread::scope(|scope| {
            let tasks = batch
                .iter()
                .map(|&n| {
                    scope.spawn(move || {
                        one(&root.join(n.to_string()), n).map_err(|e| format!("{n}: {e}"))
                    })
                })
                .collect::<Vec<_>>();
            tasks
                .into_iter()
                .map(|h| h.join().expect("entry worker"))
                .collect::<Vec<_>>()
        });
        for job in jobs {
            let (counts, s, k) = job?;
            for (a, b) in totals.iter_mut().zip(counts) {
                *a += b;
            }
            bank.push_str(&s);
            omitted += k;
            draws += N;
        }
    }
    if bank.lines().count() + omitted
        != [1, 6, 9, 11, 13, 14]
            .iter()
            .map(|&i| totals[i])
            .sum::<usize>()
    {
        return Err("runner reconciliation failed".into());
    }
    println!(
        "{draws} draws; {} entries; {omitted} incomplete hold menus excluded from synthetic replay only",
        bank.lines().count()
    );
    for (label, n) in GATES.iter().zip(totals) {
        println!("{label}\t{n}");
    }
    use std::io::Write as _;
    let mut out = std::fs::File::create_new(dest)?;
    out.write_all(bank.as_bytes())?;
    out.sync_all()?;
    Ok(())
}
// Price the optional rival from a cohort recorded BEFORE resolution, not
// the selected survivors of that battle already in the Pewter bank. Separate
// extractor and digest so the original six-gate experiment stays reproducible.
fn first_rival(log: &str) -> Option<&str> {
    log.split("\nbattle trainer wins=")
        .skip(1)
        .find(|s| s.lines().next().is_some_and(|h| h.contains(" map=3041 | ")))
        .map(|s| s.split_once("\ncommit\t").map_or(s, |x| x.0))
}
fn rival_wave(dir: &Path, first: usize) -> Result<(String, [usize; 5])> {
    let mut bank = String::new();
    let mut counts = [0; 5];
    let totals = visit(dir, first, |w, state, log, _| {
        if w == 0 {
            return Ok(());
        }
        let Some(entry) = first_rival(log) else {
            return Ok(());
        };
        counts[0] += 1;
        match menu(entry) {
            Ok(row) => writeln!(bank, "15\t{row}")?,
            Err(_) if state == "hold" => counts[1] += 1,
            Err(e) => return Err(format!("rival entry: {e}").into()),
        }
        counts[2] += usize::from(w >= 7);
        counts[3] += usize::from(state == "hold");
        counts[4] += usize::from(!entry.starts_with("6 map=3041 | "));
        Ok(())
    })?;
    if totals.gates[0] != N || bank.lines().count() + counts[1] != counts[0] {
        return Err("incomplete Route 22 cohort".into());
    }
    Ok((bank, counts))
}
pub(crate) fn rival_bank(root: &Path, dest: &Path) -> Result<()> {
    let mut bank = String::new();
    let mut totals = [0; 5];
    // Same archive boundaries as the six-gate bank.
    let starts: Vec<_> = (65539..262147)
        .step_by(N)
        .chain((335875..520195).step_by(N))
        .collect();
    for batch in starts.chunks(6) {
        let tasks = std::thread::scope(|scope| {
            let jobs = batch
                .iter()
                .map(|&n| {
                    scope.spawn(move || {
                        rival_wave(&root.join(n.to_string()), n).map_err(|e| format!("{n}: {e}"))
                    })
                })
                .collect::<Vec<_>>();
            jobs.into_iter()
                .map(|h| h.join().expect("Route 22 worker"))
                .collect::<Vec<_>>()
        });
        for task in tasks {
            let (s, counts) = task?;
            bank.push_str(&s);
            for (t, c) in totals.iter_mut().zip(counts) {
                *t += c;
            }
        }
    }
    if bank.lines().count() + totals[1] != totals[0] || totals[4] != 0 {
        return Err(format!("unreconciled rival bank {totals:?}").into());
    }
    println!(
        "Route 22: draws={} menu={} incomplete_hold={} won_seventh={} holds_anywhere={} unexpected_prior_wins={} rows={}",
        starts.len() * N,
        totals[0],
        totals[1],
        totals[2],
        totals[3],
        totals[4],
        bank.lines().count()
    );
    use std::io::Write as _;
    let mut out = std::fs::File::create_new(dest)?;
    out.write_all(bank.as_bytes())?;
    out.sync_all()?;
    Ok(())
}
#[test]
fn rival_uses_first_entry_and_stops_at_commit() {
    let log = "game\nbattle trainer wins=5 map=1000 | EARLY\nbattle trainer wins=6 map=3041 | BEFORE\ncommit\t34\tmove1\nbattle trainer wins=6 map=3041 | AFTER";
    assert_eq!(first_rival(log), Some("6 map=3041 | BEFORE"));
    assert_eq!(
        first_rival("game\nbattle trainer wins=6 map=6002 | SKIP"),
        None
    );
}
#[test]
fn no_actual_opponent_or_action_in_training_row() {
    let row=menu("12 map=7005 | MR. MIME L30 HP 45/62 SOUNDPROOF effective [hp,atk,def,spe,spa,spd]=[62, 31, 30, 42, 77, 63] status=00\nvs SECRET\n1: WATER GUN power=40 PP 7\n2: GROWL power=0 PP 4\n3: BITE power=60 PP 10\n4: ABSORB power=20 PP 2\ncommit\t2\tmove3\ttest").unwrap();
    assert_eq!(
        row,
        "MR. MIME\t30\t45/62\tSOUNDPROOF\t62,31,30,42,77,63\t00\tWATER GUN\t7\tGROWL\t4\tBITE\t10\tABSORB\t2"
    );
}
