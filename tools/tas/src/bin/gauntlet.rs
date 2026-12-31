//! At most one play per world per batch. Never retry a faint or vary timings.
use std::{
    env, fs,
    io::Write,
    os::unix::fs::DirBuilderExt,
    path::Path,
    process::{Command, Stdio},
    thread,
};
fn choose(a: &[String]) {
    let mut seen = std::collections::BTreeSet::new();
    let mut rows = vec![];
    for ranking in &a[2..] {
        for line in fs::read_to_string(ranking).unwrap().lines() {
            let mut parts = line.split_whitespace();
            let cost = parts.next().unwrap().parse::<u64>().unwrap();
            let seed = parts.next().unwrap().parse::<u64>().unwrap();
            if matches!(seed, 2759485 | 26950265 | 10875357 | 26281796) {
                continue;
            }
            let lab = line
                .split_once("lab=")
                .and_then(|x| x.1.split_whitespace().next())
                .and_then(|x| x.parse::<u64>().ok())
                .unwrap_or(999999);
            let early = line
                .split_once("early=")
                .and_then(|x| x.1.split_whitespace().next())
                .and_then(|x| x.parse::<u64>().ok())
                .unwrap_or(999999);
            if lab > 350 || early > 28000 {
                continue;
            }
            let loc = Path::new(ranking).parent().unwrap();
            let mut p = loc.join(seed.to_string()).join("game.gba");
            if !p.exists() {
                p = Path::new(if seed < 4_000_000 {
                    "../batch1"
                } else {
                    "../batch2"
                })
                .join(seed.to_string())
                .join("game.gba")
            }
            if p.is_file() && seen.insert(seed) {
                rows.push((cost + lab * 29 + early * 2, seed, p));
            }
        }
    }
    rows.sort();
    let mut f = fs::File::create_new(&a[1]).unwrap();
    for (_, seed, p) in &rows {
        writeln!(f, "{seed} {} learn-auto", p.display()).unwrap()
    }
    println!("{} candidates", rows.len());
}
fn main() {
    let a = env::args().skip(1).collect::<Vec<_>>();
    if a[0] == "choose" {
        return choose(&a);
    }
    assert!(
        a.len() >= 6,
        "gauntlet LIST OUTPUT N_JOBS COUNT FROM paths..."
    );
    let files = fs::read_to_string(&a[0]).unwrap();
    let dest = Path::new(&a[1]);
    let jobs = a[2].parse::<usize>().unwrap();
    let limit = a[3].parse::<usize>().unwrap();
    assert!((1..=176).contains(&jobs) && limit <= 2000);
    fs::DirBuilder::new().mode(0o700).create(dest).unwrap();
    let rows = files
        .lines()
        .filter(|l| !l.starts_with('#'))
        .map(|s| s.split_whitespace().collect::<Vec<_>>())
        .take(limit)
        .collect::<Vec<_>>();
    let mut used = std::collections::HashSet::new();
    for row in &rows {
        let _: u64 = row[0].parse().unwrap();
        assert!(used.insert(row[0]));
        assert!(Path::new(row[1]).is_file(), "{} missing", row[1])
    }
    let exe = fs::canonicalize("./s").unwrap();
    fs::copy(exe, dest.join("controller")).unwrap();
    let next = std::sync::atomic::AtomicUsize::new(0);
    let started = std::time::Instant::now();
    let mut outcomes = thread::scope(|scope| {
        let mut tasks = vec![];
        for _ in 0..jobs {
            let rows = &rows;
            let next = &next;
            let a = &a;
            tasks.push(scope.spawn(move || {
                let mut results = vec![];
                while let Some(row) =
                    rows.get(next.fetch_add(1, std::sync::atomic::Ordering::Relaxed))
                {
                    let seed = row[0];
                    let prefix = dest.join(seed);
                    let from = if a[4] == "-" {
                        "-".to_owned()
                    } else {
                        format!("{}/{seed}", a[4])
                    };
                    let f = fs::File::create_new(prefix.with_extension("log")).unwrap();
                    let mut cmd = Command::new(dest.join("controller"));
                    cmd.env_remove("SKIM_RUN")
                        .args(["straight", row[1], &from])
                        .arg(&prefix)
                        .args(&row[2..])
                        .args(a[5..].iter().map(|p| format!("path:{p}")))
                        .stdout(Stdio::from(f));
                    let res = cmd.output().unwrap();
                    let log = fs::read_to_string(prefix.with_extension("log")).unwrap();
                    let last = log.lines().last().unwrap_or("");
                    let end = last
                        .split_whitespace()
                        .take(7)
                        .collect::<Vec<_>>()
                        .join(" ");
                    let count = log.lines().filter(|s| s.contains("won trainer")).count();
                    let err = String::from_utf8_lossy(&res.stderr);
                    let why = if res.status.success() {
                        "ok"
                    } else {
                        err.lines().last().unwrap_or("error")
                    };
                    let result = format!(
                        "{seed}\t{}\t{count}\t{end}\t{why}",
                        u8::from(res.status.success())
                    );
                    fs::write(prefix.with_extension("result"), &result).unwrap();
                    results.push((res.status.success(), count, result));
                }
                results
            }));
        }
        tasks
            .into_iter()
            .flat_map(|t| t.join().unwrap())
            .collect::<Vec<_>>()
    });
    let seconds = started.elapsed().as_secs_f64();
    eprintln!(
        "{} runs across {jobs} worker slots, {seconds:.2}s, {:.3} runs/sec",
        outcomes.len(),
        outcomes.len() as f64 / seconds
    );
    outcomes.sort();
    outcomes.reverse();
    let mut file = fs::File::create_new(dest.join("attempts.tsv")).unwrap();
    println!(
        "{} of {} reached end of stage",
        outcomes.iter().filter(|o| o.0).count(),
        outcomes.len()
    );
    for (i, (_, _, row)) in outcomes.into_iter().enumerate() {
        writeln!(file, "{row}").unwrap();
        if i < 12 {
            println!("{row}")
        }
    }
}
