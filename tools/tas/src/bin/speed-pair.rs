//! Independent processes, alternating AB / BA, exact equality before timing claims.
//! Use only completed attempts, never feed timings back into a controller.
use std::{
    env, fs,
    os::unix::fs::{DirBuilderExt, symlink},
    path::{Path, PathBuf},
    process::Command,
    sync::atomic::{AtomicUsize, Ordering},
    thread,
    time::Instant,
};
type Result<T> = std::result::Result<T, Box<dyn std::error::Error + Send + Sync>>;
fn median(x: &mut [f64]) -> f64 {
    x.sort_by(f64::total_cmp);
    (x[x.len() / 2] + x[(x.len() - 1) / 2]) * 0.5
}
struct Job {
    game: PathBuf,
    order: String,
}
fn batch(bin: &Path, dir: &Path, stock: &Path, jobs: usize, list: &[Job]) -> Result<(f64, usize)> {
    let i = AtomicUsize::new(0);
    let t = Instant::now();
    let n = thread::scope(|s| -> Result<usize> {
        let mut handles = vec![];
        for _ in 0..jobs {
            handles.push(s.spawn(|| -> Result<usize> {
                let mut frames = 0;
                loop {
                    let j = i.fetch_add(1, Ordering::Relaxed);
                    let Some(job) = list.get(j) else { break };
                    let out = Command::new(bin)
                        .current_dir(dir)
                        .env_remove("SKIM_RUN")
                        .arg("blind")
                        .arg(stock)
                        .arg(&job.game)
                        .arg(&job.order)
                        .arg(j.to_string())
                        .output()?;
                    if !out.status.success() {
                        return Err(
                            format!("trial {j}: {}", String::from_utf8_lossy(&out.stderr)).into(),
                        );
                    }
                    fs::write(dir.join(format!("{j}.log")), out.stdout)?;
                    let result = fs::read_to_string(dir.join(format!("{j}.result")))?;
                    if result.contains("status=no screen")
                        || result.contains("no mapped HUD")
                        || result.contains("unknown pixel format")
                    {
                        return Err(format!("trial {j} could not observe the battle menu").into());
                    }
                    frames += result
                        .split_whitespace()
                        .next()
                        .and_then(|s| s.strip_prefix("frames="))
                        .ok_or("missing frame count")?
                        .parse::<usize>()?;
                }
                Ok(frames)
            }));
        }
        let mut total = 0;
        for h in handles {
            total += h.join().expect("benchmark worker panic")?
        }
        Ok(total)
    })?;
    Ok((t.elapsed().as_secs_f64(), n))
}
fn main() -> Result<()> {
    let mut args = env::args().skip(1).collect::<Vec<_>>();
    let repeat = if args.len() == 8 {
        args.pop().unwrap().parse::<usize>()?
    } else {
        1
    };
    if !(1..=128).contains(&repeat) {
        return Err("expected 1..128 repetitions".into());
    }
    let [reference, fast, stock, cases, out, workers, rounds]: [String; 7] = args
        .try_into()
        .map_err(|_| "speed-pair REFERENCE FAST STOCK CASES NEW_OUT JOBS ROUNDS [REPEAT_LIST]")?;
    let jobs = workers.parse::<usize>()?;
    let rounds = rounds.parse::<usize>()?;
    assert!((1..=160).contains(&jobs) && (1..=30).contains(&rounds));
    let cases = fs::read_to_string(cases)?;
    let list = (0..repeat)
        .flat_map(|_| cases.lines())
        .map(|s| -> Result<Job> {
            let (game, order) = s.split_once('\t').ok_or("expected ROM<TAB>ORDER")?;
            Ok(Job {
                game: fs::canonicalize(game)?,
                order: order.to_owned(),
            })
        })
        .collect::<Result<Vec<_>>>()?;
    assert!(!list.is_empty());
    let cores = [fs::canonicalize(reference)?, fs::canonicalize(fast)?];
    let stock = fs::canonicalize(stock)?;
    let bin = env::current_exe()?.with_file_name("skim");
    fs::DirBuilder::new().mode(0o700).create(&out)?;
    let root = fs::canonicalize(out)?;
    let mut times = [vec![], vec![]];
    let mut frames = 0;
    for r in 0..rounds {
        let dirs = [
            root.join(format!("reference-{r}")),
            root.join(format!("native-{r}")),
        ];
        for i in [r % 2, 1 - r % 2] {
            let d = &dirs[i];
            fs::create_dir(d)?;
            symlink(&cores[i], d.join("core.so"))?;
            let (sec, n) = batch(&bin, d, &stock, jobs, &list)?;
            if frames == 0 {
                frames = n
            }
            assert_eq!(frames, n);
            times[i].push(sec);
            println!(
                "round={} core={} frames={n} seconds={sec:.3} fps={:.1}",
                r + 1,
                i,
                n as f64 / sec
            );
        }
        for i in 0..list.len() {
            for ext in ["route", "result", "log"] {
                let filename = format!("{i}.{ext}");
                let reference = fs::read(dirs[0].join(&filename))?;
                if reference != fs::read(dirs[1].join(&filename))?
                    || reference != fs::read(root.join("reference-0").join(&filename))?
                {
                    return Err(format!("controller divergence, round {r} case {filename}").into());
                }
            }
        }
    }
    let [mut a, mut b] = times;
    let a = median(&mut a);
    let b = median(&mut b);
    println!(
        "{} cases, {jobs} workers, {rounds} paired rounds; identical decisions, inputs and results; median {a:.3}s -> {b:.3}s; {:.3}x",
        list.len(),
        a / b
    );
    Ok(())
}
#[test]
fn medians() {
    assert_eq!(median(&mut [1., 4., 3., 2.]), 2.5);
    assert_eq!(median(&mut [5., 4., 3.]), 4.);
}
