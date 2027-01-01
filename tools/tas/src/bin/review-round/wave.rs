//! Frozen parallel evaluation. All jobs have immutable, numbered inputs before
//! any controller starts. Workers never choose or replace draws, share gameplay
//! observations or write to the public ledger. Review each completed game in its
//! own directory; publish later in original draw order. Report every exception.
use super::{Result, audit, classify, decision, exe, reflect};
use std::{
    collections::HashSet,
    env, fs,
    io::Write,
    os::unix::net::UnixStream,
    path::{Path, PathBuf},
    process::Command,
    sync::{
        Mutex,
        atomic::{AtomicBool, AtomicUsize, Ordering},
    },
    thread,
    time::Instant,
};

#[derive(Clone, Debug)]
struct Job {
    n: usize,
    row: String,
}
fn parse(input: &str, first: usize, part: usize, parts: usize) -> Result<Vec<Job>> {
    if first < 259
        || !(1..=3).contains(&parts)
        || part >= parts
        || input.is_empty()
        || !input.ends_with('\n')
    {
        return Err("bad sealed wave".into());
    }
    let mut used = HashSet::new();
    let mut out = Vec::new();
    for (i, row) in input.lines().enumerate() {
        let fields: Vec<_> = row.split('\t').collect();
        if fields.len() != 3
            || fields[0].parse::<usize>()? != i + 1
            || !matches!(fields[2], "123" | "132" | "213" | "231" | "312" | "321")
        {
            return Err("invalid wave order".into());
        }
        let seed = fields[1].parse::<u64>()?;
        if !(2_000_000_000..(1 << 48)).contains(&seed) || !used.insert(seed) {
            return Err("invalid or duplicate wave seed".into());
        }
        if i % parts == part {
            out.push(Job {
                n: first.checked_add(i).ok_or("game number overflow")?,
                row: format!("1\t{seed}\t{}\n", fields[2]),
            });
        }
    }
    if out.is_empty() || out.len() > 4096 {
        return Err("bad wave length".into());
    }
    Ok(out)
}
fn write_new(path: &Path, data: &str) -> Result<()> {
    let mut f = fs::File::create_new(path)?;
    f.write_all(data.as_bytes())?;
    f.sync_all()?;
    Ok(())
}
fn notify(addr: &Path, msg: &str) {
    if let Ok(mut s) = UnixStream::connect(addr) {
        let _ = writeln!(s, "{msg}");
    }
}
struct Pool {
    cwd: PathBuf,
    zx: PathBuf,
    native: PathBuf,
    clean: PathBuf,
    stock: PathBuf,
    alert: PathBuf,
    frozen: Vec<(PathBuf, Vec<u8>)>,
}
impl Pool {
    fn new(zx: &str, native: &str, alert: &str) -> Result<Self> {
        let native = fs::canonicalize(native)?;
        let stock = fs::canonicalize("./core.so")?;
        if native.file_name().is_none()
            || native
                .parent()
                .ok_or("core directory")?
                .join("core.so")
                .canonicalize()?
                != native
            || fs::read(&stock)? == fs::read(&native)?
        {
            return Err("need separate native and stock cores".into());
        }
        let mut frozen = vec![];
        for path in [
            exe("skim")?,
            exe("coach-log")?,
            exe("blind-deal")?,
            native.clone(),
            stock.clone(),
        ] {
            let bytes = fs::read(&path)?;
            frozen.push((path, bytes));
        }
        Ok(Self {
            cwd: env::current_dir()?,
            zx: fs::canonicalize(zx)?,
            native,
            clean: fs::canonicalize("stock.gba")?,
            stock,
            alert: fs::canonicalize(alert)?,
            frozen,
        })
    }
    fn one(&self, j: &Job) -> Result<String> {
        let d = self.cwd.join(format!("coached{:02}", j.n));
        let manifest = d.with_extension("tsv");
        for (p, b) in &self.frozen {
            if fs::read(p)? != *b {
                return Err("frozen wave executable changed".into());
            }
        }
        if d.exists() {
            return Err("never replace a started game".into());
        }
        write_new(&manifest, &j.row)?;
        let output=Command::new(exe("blind-deal")?).current_dir(self.native.parent().unwrap())
            .env("SKIM_PROMPT_ALERT",&self.alert).env("SKIM_MIRROR_STOCK",&self.stock)
            .env("JAVA_TOOL_OPTIONS","-XX:ActiveProcessorCount=1 -XX:+UseSerialGC -Xms16m -Xmx512m -XX:TieredStopAtLevel=1")
            .arg("sealed").arg(&self.zx).arg(&self.clean).arg(&manifest).arg(&d).output()?;
        if !output.status.success() {
            return Err(format!(
                "controller failed: {}",
                String::from_utf8_lossy(&output.stderr)
            )
            .into());
        }
        if fs::read_to_string(d.join("draws.tsv"))? != j.row {
            return Err("sealed draw changed".into());
        }
        let end = fs::read_to_string(d.join("000001.result"))?;
        let identity = j.row.trim_end();
        if fs::read_to_string(d.join("results.tsv"))? != format!("{identity}\t{end}\n") {
            return Err("result identity".into());
        }
        let checks = fs::read_to_string(d.join("reference.check"))?;
        let frames = end
            .strip_prefix("frames=")
            .and_then(|s| s.split_once(' '))
            .ok_or("bad terminal")?
            .0
            .parse::<usize>()?;
        if !checks
            .lines()
            .last()
            .is_some_and(|l| l.starts_with(&format!("end {frames} ")))
            || checks != fs::read_to_string(d.join("native.check"))?
        {
            return Err("missing or mismatched stock and native verification".into());
        }
        let wins = classify(&end)?;
        let export = d.join("review-input.txt");
        let o = Command::new(exe("coach-log")?)
            .arg(&d)
            .arg(&export)
            .output()?;
        if !o.status.success() {
            return Err(format!("journal audit: {}", String::from_utf8_lossy(&o.stderr)).into());
        }
        let public = fs::read_to_string(&export)?;
        let journal = fs::read_to_string(d.join("decisions.txt"))?;
        let r = decision::review(&public).map_err(|_| "manual review required")?;
        let a = audit::audit(&journal);
        let num = reflect::validate(&public, &r.rows)?;
        if num != a.choices
            || num != r.choices
            || num
                != journal
                    .lines()
                    .filter(|l| l.starts_with("Alternative: "))
                    .count()
            || a.denied > 0
            || !journal.ends_with(&format!("ended: {end}\n"))
        {
            return Err("manual review required".into());
        }
        write_new(&d.join("wave-review.tsv"), &r.rows)?;
        let summary = format!(
            "{wins} trainer wins, {num} decisions. {} player and {} opposing moves announced. Escape failures: {}.",
            a.our_actions, a.foe_actions, a.escape_failures
        );
        let focus = if a.our_actions == 0 {
            "Review lost turns and priority"
        } else if r.heal > 0 {
            "Check spending medicine against repeat pressure"
        } else if r.zero > 0 {
            "Inspect zero-clear choices and unsupported mechanics"
        } else if a.escape_failures > 0 {
            "Evaluate escape and travel costs"
        } else {
            "Compare the alternatives at each close decision"
        };
        let lesson = format!(
            "{focus}. Close: {}; zero clears: {}; unscored alternatives: {}; heal risks: {}. Frozen strategy.",
            r.close, r.zero, r.unscored, r.heal
        );
        let check = format!(
            "All {num} decisions reviewed. Independent native and stock replays matched through {frames} frames."
        );
        write_new(
            &d.join("wave-sign.txt"),
            &format!("{summary}\n{lesson}\n{check}\n"),
        )?;
        Ok(format!(
            "{}\t{wins}\t{frames}\t{num}\t{}\t{}\t{}\t{}\t{}",
            j.n, r.first_forest, r.second_forest, r.gym, r.close, r.zero
        ))
    }
}
fn hash(path: &str) -> Result<String> {
    let o = Command::new("sha256sum").arg("--").arg(path).output()?;
    if !o.status.success() {
        return Err("manifest hashing failed".into());
    }
    Ok(String::from_utf8(o.stdout)?
        .split_whitespace()
        .next()
        .ok_or("no digest")?
        .into())
}
#[allow(clippy::too_many_arguments)]
pub(super) fn run(
    zx: &str,
    native: &str,
    manifest: &str,
    digest: &str,
    first: usize,
    part: usize,
    parts: usize,
    workers: usize,
    alert: &str,
) -> Result<()> {
    let input = fs::read_to_string(manifest)?;
    if hash(manifest)? != digest
        || input != fs::read_to_string(manifest)?
        || !(1..=160).contains(&workers)
    {
        return Err("wrong sealed manifest or worker count".into());
    }
    let jobs = parse(&input, first, part, parts)?;
    let pool = Pool::new(zx, native, alert)?;
    for j in &jobs {
        let d = pool.cwd.join(format!("coached{:02}", j.n));
        if d.exists() || d.with_extension("tsv").exists() {
            return Err("wave overlaps existing games".into());
        }
    }
    let started = Instant::now();
    let next = AtomicUsize::new(0);
    let stop = AtomicBool::new(false);
    let receipts = Mutex::new(fs::File::create_new(format!(
        "wave-{first}-{part}.receipts"
    ))?);
    let mut results = thread::scope(|scope| -> Result<Vec<_>> {
        let mut jobs_done = vec![];
        for _ in 0..workers.min(jobs.len()) {
            jobs_done.push(scope.spawn(|| {
                let mut done = vec![];
                while !stop.load(Ordering::SeqCst) {
                    let Some(j) = jobs.get(next.fetch_add(1, Ordering::SeqCst)) else {
                        break;
                    };
                    let row = match pool.one(j) {
                        Ok(line) => line,
                        Err(e) => {
                            let msg = e.to_string();
                            let paused = msg.starts_with("unclassified terminal or possible win")
                                || msg == "manual review required";
                            if !paused {
                                stop.store(true, Ordering::SeqCst);
                            }
                            notify(
                                &pool.alert,
                                &format!("inspect game {} on shard {part}", j.n),
                            );
                            eprintln!("inspect {}: {msg}", j.n);
                            format!("{}\t{}", j.n, if paused { "REVIEW" } else { "ERROR" })
                        }
                    };
                    {
                        let mut f = receipts.lock().unwrap();
                        writeln!(f, "{row}").unwrap();
                        f.sync_data().unwrap();
                    }
                    done.push((j.n, row));
                }
                done
            }));
        }
        let mut rows = vec![];
        for j in jobs_done {
            rows.extend(j.join().map_err(|_| "worker failed")?);
        }
        Ok(rows)
    })?;
    results.sort_by_key(|r| r.0);
    let mut log = String::new();
    let mut held = vec![];
    for (idx, (n, line)) in results.iter().enumerate() {
        if jobs[idx].n != *n {
            return Err("missing receipt".into());
        }
        if line.ends_with("REVIEW") || line.ends_with("ERROR") {
            held.push(*n);
        }
        log.push_str(line);
        log.push('\n');
    }
    write_new(Path::new(&format!("wave-{first}-{part}.ordered")), &log)?;
    println!(
        "shard={part}/{parts} workers={workers} completed={}/{} time={:.2}s review={held:?}",
        results.len(),
        jobs.len(),
        started.elapsed().as_secs_f64()
    );
    notify(&pool.alert, "shard ended; see result");
    if results.len() != jobs.len() || stop.load(Ordering::SeqCst) {
        return Err("wave incomplete, keep original commitments".into());
    }
    Ok(())
}
#[test]
fn stripes_disjoint_complete() {
    let txt = (1..=13)
        .map(|i| format!("{i}\t{}\t321\n", 2_500_000_000u64 + i))
        .collect::<String>();
    let mut all = (0..3)
        .flat_map(|s| parse(&txt, 259, s, 3).unwrap())
        .map(|j| j.n)
        .collect::<Vec<_>>();
    all.sort();
    assert_eq!(all, (259..272).collect::<Vec<_>>());
    for bad in [
        "1\t4\t321\n",
        "1\t2500000001\t123\n2\t2500000001\t231\n",
        "2\t2500000000\t123\n",
        "1\t2500000000\t111\n",
    ] {
        assert!(parse(bad, 259, 0, 3).is_err());
    }
}
