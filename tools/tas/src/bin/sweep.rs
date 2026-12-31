//! Shard the cheap prefix scan; the best K per shard go through real ZX and the league planner.
use std::{env, fs, os::unix::fs::DirBuilderExt, process::Command, thread};
type Result<T> = std::result::Result<T, Box<dyn std::error::Error + Send + Sync>>;
fn checked(c: &mut Command) -> Result<String> {
    let o = c.output()?;
    if !o.status.success() {
        return Err(format!(
            "{c:?}: {} {}",
            String::from_utf8_lossy(&o.stdout),
            String::from_utf8_lossy(&o.stderr)
        )
        .into());
    }
    Ok(String::from_utf8(o.stdout)?)
}
/// Combine only numeric identifiers and plan metrics. Never copy private
/// paths, ROM bytes or logs into the portable shortlist.
fn rank(out: &str, batches: &[String]) -> Result<()> {
    use std::{collections::BTreeSet, fmt::Write, io::Write as _};
    fn field(s: &str, label: &str) -> Result<u64> {
        Ok(s.split_whitespace()
            .find_map(|t| t.strip_prefix(label))
            .ok_or_else(|| format!("missing {label}"))?
            .parse()?)
    }
    let mut rows = Vec::new();
    let mut seen = BTreeSet::new();
    for file in batches {
        for row in fs::read_to_string(file)?.lines() {
            let (score, details) = row.split_once('\t').ok_or("missing cost")?;
            let score = score.parse::<u64>()?;
            let fields = details.split(" | ").collect::<Vec<_>>();
            let [opening, early, late] = fields[..] else {
                return Err("malformed ranking row".into());
            };
            let seed = field(opening, "seed=")?;
            if !seen.insert(seed) {
                return Err(format!("duplicate seed {seed}").into());
            }
            let starter = field(opening, "#")?;
            let heuristic = field(opening, "score=")?;
            let (pivot, level, turns, risk) = if late == "none" {
                (0, 0, 0, 0)
            } else {
                let (_, id) = late.split_once('#').ok_or("bad pivot")?;
                (
                    id.split_whitespace()
                        .next()
                        .ok_or("missing pivot id")?
                        .parse::<u64>()?,
                    field(id, "L")?,
                    field(id, "turns=")?,
                    field(id, "risk=")?,
                )
            };
            let early_ok = u8::from(!early.contains("None"));
            rows.push((
                score, seed, starter, heuristic, early_ok, pivot, level, turns, risk,
            ));
        }
    }
    if rows.is_empty() {
        return Err("empty rankings".into());
    }
    rows.sort_unstable();
    let mut text="rank\tcost\tseed\tstarter_dex\tstarter_score\tearly_plan\tpivot_internal\tpivot_level\tprojected_turns\tprojected_risk\n".to_owned();
    for (i, (cost, seed, starter, score, early, pivot, level, turns, risk)) in
        rows.iter().enumerate()
    {
        writeln!(
            text,
            "{}\t{cost}\t{seed}\t{starter}\t{score}\t{early}\t{pivot}\t{level}\t{turns}\t{risk}",
            i + 1
        )?;
    }
    fs::File::create_new(out)?.write_all(text.as_bytes())?;
    println!(
        "{} unique full rolls; {} with a projected League plan, {} with both plans, {} with both plans and 30 projected League turns. Best: seed {} cost {}.",
        rows.len(),
        rows.iter().filter(|r| r.5 != 0).count(),
        rows.iter().filter(|r| r.4 == 1 && r.5 != 0).count(),
        rows.iter().filter(|r| r.4 == 1 && r.7 == 30).count(),
        rows[0].1,
        rows[0].0
    );
    Ok(())
}
fn main() -> Result<()> {
    let args: Vec<_> = env::args().skip(1).collect();
    if let [cmd, out, batches @ ..] = &args[..]
        && cmd == "rank"
    {
        return rank(out, batches);
    }
    let [tools, rom, dir, start, n, shards, top]: [String; 7] = args
        .try_into()
        .map_err(|_| "sweep TOOLS ROM OUTPUT START COUNT_PER_SHARD SHARDS KEEP_PER_SHARD")?;
    let start: u64 = start.parse()?;
    let n: u64 = n.parse()?;
    let jobs: u64 = shards.parse()?;
    let top: usize = top.parse()?;
    if !(1..=32).contains(&jobs)
        || !(1..=500).contains(&top)
        || n == 0
        || n > (1 << 48) / jobs
        || start > (1 << 48) - n * jobs
    {
        return Err("bad range".into());
    }
    let exe = env::current_exe()?;
    let bin = exe.parent().ok_or("missing bin dir")?;
    fs::DirBuilder::new().mode(0o700).create(&dir)?;
    let dir = fs::canonicalize(dir)?;
    let mut results = thread::scope(|scope| -> Result<Vec<_>> {
        let mut workers = vec![];
        for j in 0..jobs {
            let tools = &tools;
            let rom = &rom;
            let dir = &dir;
            workers.push(scope.spawn(move || -> Result<Vec<_>> {
                let found = checked(
                    Command::new(bin.join("skim-seed"))
                        .arg("search")
                        .arg((start + n * j).to_string())
                        .arg(n.to_string())
                        .arg(top.to_string()),
                )?;
                fs::write(dir.join(format!("{j}.txt")), &found)?;
                let mut rows = vec![];
                for row in found.lines() {
                    let seed = row
                        .split_whitespace()
                        .next()
                        .and_then(|x| x.strip_prefix("seed="))
                        .ok_or("bad seed output")?
                        .parse::<u64>()?;
                    let sub = dir.join(seed.to_string());
                    checked(
                        Command::new(bin.join("skim"))
                            .env(
                                "JAVA_TOOL_OPTIONS",
                                "-XX:ActiveProcessorCount=1 -Xmx512m -XX:TieredStopAtLevel=1",
                            )
                            .args(["roll", tools, rom, &seed.to_string()])
                            .arg(&sub),
                    )?;
                    let report = checked(
                        Command::new(bin.join("skim"))
                            .args(["scout", "47", "85"])
                            .arg(sub.join("game.gba")),
                    )?;
                    fs::write(sub.join("scout.txt"), &report)?;
                    let early = report
                        .lines()
                        .find(|l| l.starts_with("lab.."))
                        .ok_or("missing early report")?;
                    let plan = report.lines().find(|l| l.contains(" area="));
                    let risk = if let Some(p) = plan {
                        p.split_once(" risk=")
                            .ok_or("missing risk")?
                            .1
                            .split_whitespace()
                            .next()
                            .ok_or("empty risk")?
                            .parse::<usize>()?
                    } else {
                        999999
                    };
                    let mut score = risk;
                    for part in early.split("Some((").skip(1) {
                        score += part
                            .split_once(", ")
                            .ok_or("malformed score")?
                            .1
                            .split(')')
                            .next()
                            .ok_or("no score")?
                            .parse::<usize>()?
                            / 2;
                    }
                    if early.contains("None") {
                        score += 10000
                    }
                    rows.push((
                        score,
                        seed,
                        format!("{row} | {early} | {}", plan.unwrap_or("none")),
                    ));
                }
                Ok(rows)
            }));
        }
        let mut rows = vec![];
        for w in workers {
            rows.extend(w.join().map_err(|_| "worker panic")??)
        }
        Ok(rows)
    })?;
    results.sort();
    let mut text = String::new();
    for (score, _, row) in &results {
        text += &format!("{score}\t{row}\n")
    }
    fs::write(dir.join("ranking.tsv"), &text)?;
    println!("scanned {} seeds; randomized {}", n * jobs, results.len());
    for l in text.lines().take(6) {
        println!("{l}")
    }
    Ok(())
}
