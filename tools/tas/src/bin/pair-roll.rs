//! Batch evaluated cartridges; no game is emulated. Keep only the best-ranked
//! cartridges per shard. Always recreate the actual final cartridge independently.
use std::{
    env, fs,
    io::Write,
    os::unix::fs::DirBuilderExt,
    path::{Path, PathBuf},
    process::Command,
    thread,
};
type Result<T> = std::result::Result<T, Box<dyn std::error::Error + Send + Sync>>;
fn free(p: &Path) -> Result<u64> {
    let o = Command::new("df").arg("-Pk").arg(p).output()?;
    Ok(std::str::from_utf8(&o.stdout)?
        .lines()
        .last()
        .ok_or("df")?
        .split_whitespace()
        .nth(3)
        .ok_or("space")?
        .parse::<u64>()?
        / 1048576)
}
fn main() -> Result<()> {
    let [tools, clean, pairs, dest, parallel, keep]: [String; 6] = env::args()
        .skip(1)
        .collect::<Vec<_>>()
        .try_into()
        .map_err(|_| "pair-roll TOOLS CLEAN pairs.tsv OUT WORKERS KEEP_PER_WORKER")?;
    let parallel = parallel.parse::<usize>()?;
    let keep = keep.parse::<usize>()?;
    assert!((1..=48).contains(&parallel) && keep > 0 && keep * parallel <= 2400);
    let seeds = fs::read_to_string(pairs)?
        .lines()
        .map(|s| s.split('\t').nth(1).unwrap().parse::<u64>())
        .collect::<std::result::Result<Vec<_>, _>>()?;
    assert!(!seeds.is_empty());
    assert_eq!(
        seeds
            .iter()
            .collect::<std::collections::BTreeSet<_>>()
            .len(),
        seeds.len()
    );
    let bin = env::current_exe()?.parent().unwrap().to_owned();
    let jar = fs::canonicalize(Path::new(&tools).join("PokeRandoZX.jar"))?;
    fs::DirBuilder::new().mode(0o700).create(&dest)?;
    let dir = fs::canonicalize(dest)?;
    assert!(free(&dir)? > 60 + (keep * parallel / 50) as u64);
    let adapter = dir.join("adapter");
    let o = Command::new(bin.join("skim"))
        .args(["roll", &tools, &clean, &seeds[0].to_string()])
        .arg(&adapter)
        .output()?;
    if !o.status.success() {
        return Err(String::from_utf8_lossy(&o.stderr).to_string().into());
    }
    let cp = env::join_paths([&adapter, &jar])?;
    let scores = thread::scope(|s| -> Result<Vec<(u32, String)>> {
        let mut handles = vec![];
        for j in 0..parallel {
            let (dir, adapter, cp, seeds, bin) = (&dir, &adapter, &cp, &seeds, &bin);
            handles.push(s.spawn(move || -> Result<Vec<(u32, String)>> {
                let mut saved: Vec<(u32, u64, PathBuf)> = vec![];
                let mut report = fs::File::create_new(dir.join(format!("{j}.tsv")))?;
                let mut all = vec![];
                for (i, seed) in seeds.iter().skip(j).step_by(parallel).enumerate() {
                    if i % 25 == 0 && free(dir)? < 35 {
                        return Err("disk reserve reached".into());
                    }
                    let work = dir.join(seed.to_string());
                    fs::create_dir(&work)?;
                    let game = work.join("game.gba");
                    let o = Command::new("java")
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
                        .arg(cp)
                        .args([
                            "com.dabomstew.pkrandom.newgui.NewRandomizerGUI",
                            "cli",
                            "-s",
                        ])
                        .arg(adapter.join("super.rnqs"))
                        .arg("-i")
                        .arg(adapter.join("smart.gba"))
                        .args(["-o", "game.gba", "-l"])
                        .output()?;
                    if !o.status.success() {
                        return Err(format!(
                            "seed {seed} failed: {} {}",
                            String::from_utf8_lossy(&o.stdout),
                            String::from_utf8_lossy(&o.stderr)
                        )
                        .into());
                    }
                    assert!(
                        fs::read_to_string(work.join("game.gba.log"))?
                            .lines()
                            .any(|l| l == format!("Random Seed: {seed}"))
                    );
                    if j == 0 && i == 0 {
                        assert_eq!(fs::read(&game)?, fs::read(adapter.join("game.gba"))?)
                    }
                    let o = Command::new(bin.join("reliable")).arg(&game).output()?;
                    if !o.status.success() {
                        return Err(format!(
                            "bad planner result {seed}: {}",
                            String::from_utf8_lossy(&o.stderr)
                        )
                        .into());
                    }
                    let data = String::from_utf8(o.stdout)?;
                    let line = data
                        .lines()
                        .find(|s| s.starts_with(|c: char| c.is_ascii_digit()))
                        .map(|s| s.replacen(' ', "\t", 1))
                        .unwrap_or_else(|| format!("99999999\t{seed}\tnone"));
                    let cost = line.split_whitespace().next().unwrap().parse::<u32>()?;
                    saved.push((cost, *seed, work));
                    saved.sort();
                    if saved.len() > keep {
                        fs::remove_dir_all(saved.pop().unwrap().2)?
                    }
                    writeln!(report, "{line}")?;
                    all.push((cost, line));
                }
                Ok(all)
            }));
        }
        let mut result = vec![];
        for h in handles {
            result.extend(h.join().expect("roll worker panic")?)
        }
        Ok(result)
    })?;
    let mut scores = scores;
    scores.sort();
    let mut report = fs::File::create_new(dir.join("rank.tsv"))?;
    for (i, (_, line)) in scores.iter().enumerate() {
        writeln!(report, "{line}")?;
        if i < 12 {
            println!("{line}")
        }
    }
    println!("{} complete rolls", scores.len());
    Ok(())
}
