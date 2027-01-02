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

#[path = "wave/interruption.rs"]
pub(super) mod interruption;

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
            .env(super::forest_trial::ENV,super::forest_trial::Arm::assigned(j.n).name())
            .env(super::eleven_trial::ENV,super::eleven_trial::Arm::assigned(j.n).name())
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
        // Closed losses need the tape, report, setup manifest and replay
        // receipts, not 37 MiB of duplicated scratch. Keep every interrupted,
        // manual or advanced game intact. An independent stock replay can
        // regenerate the cartridge from its sealed seed and verify its hash.
        if wins < 8
            && std::env::var_os("SKIM_COMPACT_VERIFIED").as_deref()
                == Some(std::ffi::OsStr::new("1"))
        {
            for name in [
                "adapter/smart.gba",
                "adapter/game.gba",
                "controller",
                "core.so",
            ] {
                let path = d.join(name);
                if !path.symlink_metadata()?.is_file() {
                    return Err("unexpected non-file in private staging".into());
                }
            }
            let provenance = fs::read_to_string(d.join("adapter/manifest.txt"))?;
            if !provenance
                .lines()
                .any(|l| l == format!("seed {}", j.row.split('\t').nth(1).unwrap()))
                || !provenance
                    .lines()
                    .any(|l| l.starts_with("randomized SHA-256 "))
            {
                return Err("missing reproducibility manifest".into());
            }
            for name in [
                "adapter/smart.gba",
                "adapter/game.gba",
                "controller",
                "core.so",
            ] {
                fs::remove_file(d.join(name))?;
            }
        }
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
    if (first == 262147 && part == 1) || (first == interruption::FIRST && part == 2) {
        return Err("lost trial partition: never replay or replace its assignments".into());
    }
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
                            if !paused {
                                eprintln!("inspect {}: {msg}", j.n);
                            }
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
pub(super) fn collect(
    manifest: &str,
    digest: &str,
    first: usize,
    parts: usize,
    dest: &str,
    history: Option<&Path>,
) -> Result<()> {
    collect_inner(manifest, digest, first, parts, dest, history, false)
}
// Deliberately separate from collect: no generic skip option. The failure
// covers one known partition on exactly one precommitted wave. Never read
// or play those draws again, and never manufacture checks or a final state.
const INTERRUPTION: &str = "aa08e7b98fa03d5f305a0d80acb967c214106588095fa44a5181275345c8d330";
pub(super) fn archive_interrupted_trial(manifest: &str, dest: &str, history: &Path) -> Result<()> {
    if Path::new("wave-262147-1.ordered").try_exists()?
        || Path::new("wave-262147-1.receipts").try_exists()?
    {
        return Err("partition evidence exists; reconcile it instead".into());
    }
    collect_inner(manifest, INTERRUPTION, 262147, 3, dest, Some(history), true)
}
pub(super) fn archive_banked_trial(manifest: &str, dest: &str, history: &Path) -> Result<()> {
    collect_inner(
        manifest,
        interruption::SHA,
        interruption::FIRST,
        3,
        dest,
        Some(history),
        true,
    )
}
// Collection never sends a key. Each range revalidates disjoint finished
// games and writes only their create-new files. Join in assignment order,
// never completion order; a missing range or failure cannot publish a wave.
#[derive(Default)]
struct Batch {
    index: String,
    held: Vec<usize>,
    decisions: usize,
    badges: Vec<(usize, usize)>,
    manual: usize,
}
fn ranges<T: Send>(
    count: usize,
    workers: usize,
    dispatch: impl Fn(std::ops::Range<usize>) -> Result<T> + Sync,
) -> Result<Vec<T>> {
    if count == 0 || workers == 0 {
        return Err("empty collection".into());
    }
    let width = count.div_ceil(workers);
    thread::scope(|scope| {
        let mut handles = Vec::new();
        let run = &dispatch;
        for lo in (0..count).step_by(width) {
            let hi = lo.saturating_add(width).min(count);
            handles.push(scope.spawn(move || run(lo..hi).map_err(|e| e.to_string())));
        }
        handles
            .into_iter()
            .map(|h| {
                h.join()
                    .map_err(|_| "collection worker panicked")?
                    .map_err(Into::into)
            })
            .collect()
    })
}
#[test]
fn collect_in_manifest_order_even_on_an_uneven_split() {
    for n in [1, 13, 4096, 12288] {
        let jobs = ranges(n, 12, Ok).unwrap();
        assert!(jobs.len() <= 12);
        assert!(jobs.into_iter().flatten().eq(0..n));
    }
    assert!(ranges(0, 12, Ok).is_err());
    assert!(ranges(10, 0, Ok).is_err());
    let result = ranges(31, 8, |r| {
        if r.contains(&13) {
            Err("invalid game 13".into())
        } else {
            Ok(r)
        }
    });
    assert_eq!(result.unwrap_err().to_string(), "invalid game 13");
}
fn collect_inner(
    manifest: &str,
    digest: &str,
    first: usize,
    parts: usize,
    dest: &str,
    history: Option<&Path>,
    interrupted: bool,
) -> Result<()> {
    let bank = interrupted && first == interruption::FIRST && digest == interruption::SHA;
    if interrupted && (parts != 3 || !(bank || first == 262147 && digest == INTERRUPTION)) {
        return Err("unrecognized interruption".into());
    }
    if first >= 212995 && history.is_none() {
        return Err("collect requires the public waves directory for the strategy review".into());
    }
    use std::fmt::Write as _;
    let contents = fs::read_to_string(manifest)?;
    if hash(manifest)? != digest
        || contents != fs::read_to_string(manifest)?
        || !(1..=3).contains(&parts)
    {
        return Err("wrong wave identity".into());
    }
    let mut jobs = Vec::new();
    for part in 0..parts {
        let group = parse(&contents, first, part, parts)?;
        if bank && part == 2 {
            jobs.extend(interruption::surviving(group)?);
            continue;
        }
        if interrupted && !bank && part == 1 {
            if group.len() != 4096 {
                return Err("wrong assignment count".into());
            }
            jobs.extend(group.into_iter().map(|j| (j, String::new())));
            continue;
        }
        let receipts = fs::read_to_string(format!("wave-{first}-{part}.ordered"))?;
        if receipts.lines().count() != group.len() {
            return Err("incomplete receipt count".into());
        }
        for (j, row) in group.into_iter().zip(receipts.lines()) {
            let (num, receipt) = row.split_once('\t').ok_or("bad ordered receipt")?;
            if num.parse::<usize>()? != j.n {
                return Err("misnumbered receipt".into());
            }
            jobs.push((j, receipt.to_string()));
        }
    }
    jobs.sort_by_key(|(j, _)| j.n);
    let mut index = String::from(
        "game\tseed\torder\tframes\twins\tdecisions\tstate\treview\tlast_fingerprint\n",
    );
    let out = Path::new(dest);
    if out.exists() {
        return Err("destination exists".into());
    }
    let stage = out.with_extension("part");
    fs::create_dir(&stage)?;
    let batches = ranges(jobs.len(), if interrupted { 1 } else { 12 }, |range| {
        let mut index = String::new();
        let mut held = vec![];
        let mut decisions = 0;
        let mut badges = vec![];
        let mut manual = 0;
        for i in range {
            let (j, receipt) = &jobs[i];
            let n = j.n;
            if n != first + i {
                return Err("missing game number".into());
            }
            let d = PathBuf::from(format!("coached{n:02}"));
            let streamed = bank && i % 3 == 2;
            if interrupted && ((!bank && i % 3 == 1) || (streamed && receipt.is_empty())) {
                if !receipt.is_empty() || d.try_exists()? || d.with_extension("tsv").try_exists()? {
                    return Err("preserve existing evidence, cannot mark missing".into());
                }
                let identity = j
                    .row
                    .trim_end()
                    .strip_prefix("1\t")
                    .ok_or("bad lost identity")?;
                writeln!(index, "{n}\t{identity}\t\t\t\tunavailable\tworker-loss\t-")?;
                continue;
            }
            let end = fs::read_to_string(d.join("000001.result"))?;
            let row = j.row.trim_end();
            if fs::read_to_string(d.with_extension("tsv"))? != j.row
                || fs::read_to_string(d.join("draws.tsv"))? != j.row
                || fs::read_to_string(d.join("000001.start"))? != row.rsplit('\t').next().unwrap()
                || fs::read_to_string(d.join("results.tsv"))? != format!("{row}\t{end}\n")
            {
                return Err(format!("game {n}: sealed input mismatch").into());
            }
            let frames = end
                .strip_prefix("frames=")
                .and_then(|s| s.split_once(' '))
                .ok_or("frames")?
                .0
                .parse::<usize>()?;
            let wins = end
                .split_once(" wins=")
                .and_then(|(_, s)| s.split_once(' '))
                .ok_or("wins")?
                .0
                .parse::<usize>()?;
            let checks = fs::read_to_string(d.join("reference.check"))?;
            let last = checks
                .lines()
                .last()
                .and_then(|l| l.strip_prefix(&format!("end {frames} ")))
                .ok_or("no end frame")?;
            let native = if streamed && n == interruption::FRAGMENT {
                PathBuf::from(interruption::RECHECK)
            } else {
                d.join("native.check")
            };
            if last.len() != 64
                || !last.bytes().all(|b| b.is_ascii_hexdigit())
                || checks != fs::read_to_string(native)?
            {
                return Err(format!("game {n}: replay mismatch").into());
            }
            let bucket = stage.join(format!("{:05}", n / 100 * 100));
            fs::create_dir_all(&bucket)?;
            let export = bucket.join(format!("{n}.txt"));
            let result = Command::new(exe("coach-log")?)
                .arg(&d)
                .arg(&export)
                .output()?;
            if !result.status.success() {
                return Err(
                    format!("game {n}: {}", String::from_utf8_lossy(&result.stderr)).into(),
                );
            }
            let public = fs::read_to_string(&export)?;
            if d.join("review-input.txt").exists()
                && fs::read_to_string(d.join("review-input.txt"))? != public
            {
                return Err(format!("game {n}: export changed").into());
            }
            let no_starter = end.ends_with(" wins=0 status=all three starters banned")
                && (streamed || matches!(receipt.as_str(), "REVIEW" | "ERROR"))
                && !public
                    .lines()
                    .any(|l| l.starts_with('#') || l.starts_with("commit\t"));
            let review = if no_starter {
                let log = fs::read_to_string(d.join("000001.log"))?;
                let order = j.row.trim_end().rsplit('\t').next().ok_or("order")?;
                let shown = log
                    .lines()
                    .filter(|l| l.starts_with("preview\t"))
                    .map(|l| l.split('\t').nth(2).unwrap_or("?"))
                    .collect::<String>();
                if shown != order || !fs::read(d.join("committed.keys"))?.is_empty() {
                    return Err(format!("game {n}: starter preview mismatch").into());
                }
                decision::Review::default()
            } else {
                decision::review(&public).map_err(|e| format!("game {n}: {e}"))?
            };
            let choices = reflect::validate(&public, &review.rows)?;
            if choices != review.choices {
                return Err("review count".into());
            }
            if d.join("wave-review.tsv").exists()
                && fs::read_to_string(d.join("wave-review.tsv"))? != review.rows
            {
                return Err(format!("game {n}: prior review differs").into());
            }
            let state = if no_starter {
                "no-starter"
            } else if classify(&end).is_ok() {
                "faint"
            } else {
                held.push(n);
                "hold"
            };
            let phase = if streamed {
                if receipt != "BANKED" {
                    return Err("non-banked game in recovery".into());
                }
                if d.join("wave-sign.txt").is_file() {
                    if state!="faint" || !d.join("wave-review.tsv").is_file() || !fs::read_to_string(d.join("wave-sign.txt"))?.contains(&format!("All {choices} decisions reviewed. Independent native and stock replays matched through {frames} frames.")) {return Err(format!("game {n}: torn sign-off").into());}
                    "banked"
                } else {
                    manual += 1;
                    if n == interruption::FRAGMENT {
                        "banked-rechecked"
                    } else {
                        "banked-flagged"
                    }
                }
            } else if matches!(receipt.as_str(), "REVIEW" | "ERROR") {
                manual += 1;
                "flagged"
            } else {
                if !receipt.starts_with(&format!("{wins}\t{frames}\t{choices}\t"))
                    || state != "faint"
                    || !d.join("wave-review.tsv").is_file()
                    || !d.join("wave-sign.txt").is_file()
                {
                    return Err(format!("game {n}: incomplete automatic review").into());
                }
                "auto"
            };
            if fs::read_to_string(d.join("000001.log"))?
                .lines()
                .any(|l| l.starts_with("badge\tBrock\t"))
            {
                badges.push((n, wins));
            }
            let identity = row.strip_prefix("1\t").ok_or("bad identity")?;
            writeln!(
                index,
                "{n}\t{identity}\t{frames}\t{wins}\t{choices}\t{state}\t{phase}\t{last}"
            )?;
            write_new(&bucket.join(format!("{n}.tsv")), &review.rows)?;
            write_new(
                &bucket.join(format!("{n}.route")),
                &fs::read_to_string(d.join("000001.route"))?,
            )?;
            decisions += choices;
        }
        Ok(Batch {
            index,
            held,
            decisions,
            badges,
            manual,
        })
    })?;
    let mut held = Vec::new();
    let mut badges = Vec::new();
    let mut decisions = 0;
    let mut manual = 0;
    for b in batches {
        index.push_str(&b.index);
        held.extend(b.held);
        badges.extend(b.badges);
        decisions += b.decisions;
        manual += b.manual;
    }
    if index.lines().count() != jobs.len() + 1 {
        return Err("incomplete ordered export".into());
    }
    write_new(&stage.join("index.tsv"), &index)?;
    let gap = if bank {
        "\n\n**Incomplete:** 11,048 preserved outcomes or prefixes, including 2,855 banked pairs and one complete tape independently rechecked after a truncated copy. 1,240 unavailable assignments in partition 2 of 3. These are not losses or replacements. See [the bank inventory and the second interruption](../../FOREST-INTERRUPTION.md#the-second-interruption)."
    } else if interrupted {
        "\n\n**Incomplete:** 8,192 preserved outcomes; 4,096 unavailable on partition 1 of 3. Rows marked `unavailable` have no outcome, replay or journal. Neither a loss nor a retry. [Incident and analysis rule](../../FOREST-INTERRUPTION.md)."
    } else {
        ""
    };
    let summary = format!(
        "# Blind wave {first}\n\n{} draws in precommitted order. Manifest SHA-256 `{digest}`.{gap} {decisions} reviewed decisions, {manual} flagged runs. Every included tape or prefix was replayed independently from power-on by both cores; the last column is their matching terminal fingerprint. A hold is **not** a death or a replacement draw. Its tape is an immutable prefix for investigation. Pending holds: {held:?}.\n\nBoulder Badge observed (game, trainer wins at stop): {badges:?}.\n\n[Ordered index](index.tsv). Files are grouped by hundreds: each preserved game N has a controller `.route`, a public decision `.txt`, and a per-commit `.tsv` review in its zero-padded hundred directory. For example, [{first}]({:05}/{first}.txt). The older individual ledger ends at game 258. No ROMs or saves are included.\n",
        jobs.len(),
        first / 100 * 100
    );
    write_new(&stage.join("README.md"), &summary)?;
    if let Some(root) = history {
        let review = super::strategy::compare(root, first, Some(&stage))?;
        write_new(&stage.join("STRATEGY.md"), &review)?;
        println!("{review}");
    }
    fs::rename(stage, out)?;
    print!("{summary}");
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
