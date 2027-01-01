//! Deal worlds without a scoring or prescreen step. All orders and independent
//! balls are written and synced before ZX or the controller sees the first one.
use std::{
    collections::HashSet,
    env, fs,
    io::{Read, Write},
    os::unix::fs::DirBuilderExt,
    path::Path,
    process::{Command, Stdio},
    sync::atomic::{AtomicUsize, Ordering},
    thread,
};
type Result<T> = std::result::Result<T, Box<dyn std::error::Error + Send + Sync>>;
#[path = "coach-log/reflect.rs"]
mod reflect;
const ORDERS: [&str; 6] = ["123", "132", "213", "231", "312", "321"];
fn deal(n: usize, manifest: &str, prior: &[String]) -> Result<()> {
    let mut used = HashSet::new();
    for p in prior {
        for row in fs::read_to_string(p)?.lines() {
            used.insert(
                row.split_whitespace()
                    .nth(1)
                    .ok_or("bad ledger")?
                    .parse::<u64>()?,
            );
        }
    }
    let mut f = fs::File::create_new(manifest)?;
    let mut entropy = fs::File::open("/dev/urandom")?;
    let mut i = 0;
    while i < n {
        let mut raw = [0; 8];
        entropy.read_exact(&mut raw)?;
        let order = raw[6];
        raw[6] = 0;
        raw[7] = 0;
        let seed = u64::from_le_bytes(raw);
        // Keep the entire region touched by the abandoned research out of play.
        if seed < 2_000_000_000 || order >= 252 || !used.insert(seed) {
            continue;
        }
        i += 1;
        writeln!(f, "{i}\t{seed}\t{}", ORDERS[order as usize % 6])?;
    }
    f.sync_all()?;
    println!("committed {n} independent attempts");
    Ok(())
}
fn main() -> Result<()> {
    let mut a = env::args().skip(1).collect::<Vec<_>>();
    // One sealed draw. Only the launcher sees seed + log, never the coach.
    // A pool worker gets only one row of an already committed manifest.
    // This path never draws a game, retries an outcome or runs the batch bot.
    let sealed = a.first().is_some_and(|s| s == "sealed");
    if sealed {
        if a.len() != 5
            || env::var_os("SKIM_MIRROR_STOCK").is_none()
            || a[3] != format!("{}.tsv", a[4])
            || fs::read_to_string(&a[3])?.lines().count() != 1
        {
            return Err("expected one sealed draw and independent mirrors".into());
        }
        a = vec![
            a[1].clone(),
            a[2].clone(),
            a[3].clone(),
            a[4].clone(),
            "1".into(),
        ];
    }
    let engine = sealed || a.first().is_some_and(|s| s == "engine");
    let coach = engine || a.first().is_some_and(|s| s == "coach");
    if coach && !sealed {
        if a.len() < 5 {
            return Err("blind-deal coach ZX_DIR STOCK NEW_DIR PRIOR_LEDGER...".into());
        }
        for path in &a[4..] {
            // Local single-game manifests sit next to their private run.
            // Historical aggregate ledgers have no local coach socket/journal.
            if let Some(base) = path.strip_suffix(".tsv") {
                let dir = Path::new(base);
                if dir.join("decisions.txt").exists() {
                    let prior = fs::read_to_string(dir.join("000001.result"))
                        .map_err(|_| "prior coach game is not finished")?;
                    let review = fs::read_to_string(dir.join("review.txt")).map_err(
                        |_| "review the last game with coach-log before drawing another",
                    )?;
                    let reflection=fs::read_to_string(dir.join("reflection.tsv")).map_err(|_|"run coach-log what-if and complete the per-decision reflection before drawing again")?;
                    let journal = fs::read_to_string(dir.join("decisions.txt"))?;
                    reflect::validate(&journal, &reflection)
                        .map_err(|e| format!("invalid prior what-if review: {e}"))?;
                    if !review.starts_with(&format!("{prior}\n")) || !review.contains("\nCheck: ") {
                        return Err("review does not match the previous result".into());
                    }
                }
            }
        }
        let ledger = format!("{}.tsv", a[3]);
        deal(1, &ledger, &a[4..])?;
        a = vec![
            a[1].clone(),
            a[2].clone(),
            ledger,
            a[3].clone(),
            "1".to_string(),
        ];
    }
    if a.first().is_some_and(|x| x == "deal") && a.len() >= 3 {
        return deal(a[1].parse()?, &a[2], &a[3..]);
    }
    let [tools,clean,manifest,dest,jobs]:[String;5]=a.try_into().map_err(|_|"blind-deal deal COUNT LEDGER [PRIOR_LEDGERS...] or blind-deal ZX_DIR CLEAN LEDGER NEW_OUTPUT_DIR WORKERS")?;
    let workers = jobs.parse::<usize>()?;
    assert!((1..=160).contains(&workers));
    let ledger = fs::read_to_string(&manifest)?;
    let mut seen = HashSet::new();
    let mut draws = vec![];
    for row in ledger.lines() {
        let mut cols = row.split_whitespace();
        let ix = cols.next().ok_or("index")?.parse::<usize>()?;
        let seed = cols.next().ok_or("seed")?.parse::<u64>()?;
        let order = cols.next().ok_or("order")?;
        assert!(
            seen.insert(seed)
                && ix == draws.len() + 1
                && (2_000_000_000..1 << 48).contains(&seed)
                && ORDERS.contains(&order)
                && cols.next().is_none()
        );
        draws.push((ix, seed, order))
    }
    assert!(!draws.is_empty());
    fs::DirBuilder::new().mode(0o700).create(&dest)?;
    let dir = fs::canonicalize(&dest)?;
    let clean = fs::canonicalize(&clean)?;
    let bin = dir.join("controller");
    // Freeze the controller and matching libretro library as a pair: an
    // unrelated rebuild or symlink change must not split a sealed batch.
    fs::copy(env::current_exe()?.with_file_name("skim"), &bin)?;
    fs::copy("./core.so", dir.join("core.so"))?;
    fs::copy(&manifest, dir.join("draws.tsv"))?;
    let adapter = dir.join("adapter");
    let o = Command::new(&bin)
        .arg("roll")
        .arg(&tools)
        .arg(&clean)
        .arg(draws[0].1.to_string())
        .arg(&adapter)
        .output()?;
    if !o.status.success() {
        return Err("upstream cartridge generation failure".into());
    }
    // Only roll's seed/settings validation reads that first ZX log. Don't keep it.
    fs::remove_file(adapter.join("game.gba.log"))?;
    let cp = env::join_paths([
        &adapter,
        &fs::canonicalize(Path::new(&tools).join("PokeRandoZX.jar"))?,
    ])?;
    let next = AtomicUsize::new(0);
    let started = std::time::Instant::now();
    let mut results = thread::scope(|scope| -> Result<Vec<(usize, String)>> {
        let mut tasks = vec![];
        for _ in 0..workers.min(draws.len()) {
            tasks.push(scope.spawn(|| -> Result<Vec<(usize, String)>> {
                let mut done = vec![];
                while let Some(&(ix, seed, order)) = draws.get(next.fetch_add(1, Ordering::Relaxed))
                {
                    let prefix = dir.join(format!("{ix:06}"));
                    let work = if ix == 1 {
                        adapter.clone()
                    } else {
                        dir.join(format!("game-{ix}"))
                    };
                    if ix != 1 {
                        fs::create_dir(&work)?;
                        let status = Command::new("java")
                            .current_dir(&work)
                            .args([
                                "-XX:ActiveProcessorCount=1",
                                "-Xmx512m",
                                "-XX:TieredStopAtLevel=1",
                                "-Djava.awt.headless=true",
                                "-Duser.language=en",
                                "-Duser.country=US",
                                "-Dfile.encoding=UTF-8",
                            ])
                            .arg(format!("-Dskim.seed={seed}"))
                            .arg("-cp")
                            .arg(&cp)
                            .args([
                                "com.dabomstew.pkrandom.newgui.NewRandomizerGUI",
                                "cli",
                                "-s",
                            ])
                            .arg(adapter.join("super.rnqs"))
                            .arg("-i")
                            .arg(adapter.join("smart.gba"))
                            .args(["-o", "game.gba"])
                            .stdout(Stdio::null())
                            .stderr(Stdio::null())
                            .status()?;
                        if !status.success() {
                            return Err(format!("generation failed on draw {ix}").into());
                        }
                    }
                    let game = work.join("game.gba");
                    let log = fs::File::create_new(prefix.with_extension("log"))?;
                    let o = Command::new(&bin)
                        .current_dir(&dir)
                        .env_remove("SKIM_RUN")
                        .env("SKIM_REVIEW_ENGINE", if engine { "1" } else { "0" })
                        .arg(if coach { "coach" } else { "blind" })
                        .arg(&clean)
                        .arg(&game)
                        .arg(order)
                        .arg(&prefix)
                        .stdout(Stdio::from(log))
                        .output()?;
                    if !o.status.success() {
                        return Err(format!(
                            "controller failed draw {ix}: {}",
                            String::from_utf8_lossy(&o.stderr)
                        )
                        .into());
                    }
                    let result = fs::read_to_string(prefix.with_extension("result"))?;
                    let line = format!("{ix}\t{seed}\t{order}\t{result}");
                    if ix != 1 {
                        fs::remove_dir_all(&work)?;
                    }
                    done.push((ix, line));
                }
                Ok(done)
            }))
        }
        let mut out = vec![];
        for t in tasks {
            out.extend(t.join().expect("worker panic")?)
        }
        Ok(out)
    })?;
    results.sort();
    let mut f = fs::File::create_new(dir.join("results.tsv"))?;
    let mut counts = std::collections::BTreeMap::new();
    for (_, row) in &results {
        writeln!(f, "{row}")?;
        let what = row.split_once("status=").ok_or("status")?.1;
        *counts.entry(what).or_insert(0usize) += 1;
    }
    println!(
        "{} draws in {:.1}s; {counts:?}",
        results.len(),
        started.elapsed().as_secs_f64()
    );
    assert_eq!(results.len(), draws.len());
    Ok(())
}
