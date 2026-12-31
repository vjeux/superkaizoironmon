//! Single-round driver: start ONE round or audit ONE finished attempt. No
//! reroll loop. The next invocation has to pass the independent review gate.
//! Run from a private directory containing stock.gba and the stock core.so.
use std::{
    env, fs,
    path::{Path, PathBuf},
    process::Command,
    time::Instant,
};
type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;
fn bin(name: &str) -> Result<PathBuf> {
    Ok(env::current_exe()?.with_file_name(name))
}
fn render(journal: &str) {
    let mut last_moves = String::new();
    let mut set = String::new();
    for l in journal.lines() {
        if l.starts_with('#') {
            set.clear();
        }
        if matches!(l.get(..3), Some("1: " | "2: " | "3: " | "4: ")) {
            set.push_str(l.split_once(" PP ").map_or(l, |x| x.0));
            set.push_str(" | ");
        }
        if l.starts_with("legal: ") && set != last_moves && !set.is_empty() {
            println!("{set}");
            last_moves.clone_from(&set)
        }
        if [
            "battle ",
            "vs ",
            "item",
            "wild ",
            "level-up: ",
            "Checkpoint: ",
            "Safari: ",
            "Tree: ",
            "legal: ",
            "ended: ",
            "Bedroom PC ",
        ]
        .iter()
        .any(|prefix| l.starts_with(prefix))
            || [
                " USED ",
                " IMMUNE",
                " WORE OFF",
                " WOKE UP",
                " SPEED ",
                "CRITICAL HIT",
                " MISSED",
                "CAN'T ESCAPE",
                " | map ",
                " FELL!",
                " ROSE!",
                "FELL ASLEEP",
                " CONFUSED",
                "MUST RECHARGE",
                "NO EFFECT",
                " DOESN'T AFFECT",
                " IS HURT BY ",
                " IS BUFFETED ",
                "POISON POINT",
                " TIMES!",
                "FROZEN",
                "THAWED",
                "STATIC PARALYZED",
                "FLAME BODY",
                "ROUGH SKIN",
                "EFFECT SPORE",
                "WAS POISONED",
                "WAS BURNED",
                "PARALYZED",
                "TRANSFORMED INTO THE ",
                "COLOR CHANGE MADE",
                "BUT IT FAILED",
                "NOT VERY EFFECTIVE",
                "SUPER EFFECTIVE",
            ]
            .iter()
            .any(|sub| l.contains(sub))
        {
            println!("{l}")
        }
    }
}
fn verify(dir: &Path, fast: &Path) -> Result<()> {
    let now = Instant::now();
    let game = dir.join("adapter/game.gba");
    let route = dir.join("000001.route");
    let mut children = vec![];
    for (name, core) in [
        ("reference.check", Path::new("./core.so")),
        ("native.check", fast),
    ] {
        let dest = dir.join(name);
        if dest.exists() {
            return Err("check exists: inspect existing pair instead of overwriting it".into());
        }
        children.push(
            Command::new(bin("skim")?)
                .arg("speed")
                .arg(core)
                .arg(&game)
                .arg(&route)
                .arg(&dest)
                .args(["all", "120"])
                .spawn()?,
        );
    }
    let mut ok = true;
    for mut c in children {
        ok &= c.wait()?.success()
    }
    let a = fs::read_to_string(dir.join("reference.check"))?;
    if !ok || a.is_empty() || a != fs::read_to_string(dir.join("native.check"))? {
        return Err("replays disagree or failed".into());
    }
    println!("stock and native checks identical in {:?}", now.elapsed());
    Ok(())
}
fn main() -> Result<()> {
    let start = Instant::now();
    let args = env::args().skip(1).collect::<Vec<_>>();
    let [mode, repo, zx, fast, num] = args.as_slice() else {
        return Err("one-game play|verify REPO ZX_DIR NATIVE_CORE NUMBER".into());
    };
    let n = num.parse::<usize>()?;
    if n == 0 {
        return Err("number must be positive".into());
    }
    let root = Path::new(repo).join("routes/blind").canonicalize()?;
    let fast = Path::new(fast).canonicalize()?;
    let wd = env::current_dir()?;
    let dir = wd.join(format!("coached{n:02}"));
    if mode == "play" {
        let ledger = fs::read_to_string(root.join("coached.tsv"))?;
        if ledger.lines().count() + 1 != n {
            return Err("finish and file the previous review first".into());
        }
        let core = fast.parent().ok_or("no native directory")?;
        if core.join("core.so").canonicalize()? != fast
            || fs::read(&fast)? == fs::read("./core.so")?
        {
            return Err("need separate stock ./core.so and native sibling core.so".into());
        }
        let mut c = Command::new(bin("blind-deal")?);
        c.current_dir(core)
            .arg("engine")
            .arg(Path::new(zx).canonicalize()?)
            .arg(wd.join("stock.gba"))
            .arg(&dir);
        for i in 1..=8 {
            c.arg(root.join(format!("draws-{i:03}.tsv")));
        }
        c.arg(root.join("coached.tsv"));
        for i in 1..n {
            let source = wd.join(format!("coached{i:02}.tsv"));
            if source.exists() {
                c.arg(source);
            }
        }
        if !c.status()?.success() {
            return Err("one game failed; do not redraw".into());
        }
        println!("elapsed through end of play: {:?}", start.elapsed());
    } else if mode != "verify" {
        return Err("invalid mode".into());
    }
    if !dir.join("results.tsv").exists() {
        return Err("no terminal receipt".into());
    }
    if !Command::new(bin("coach-log")?)
        .arg(&dir)
        .arg("what-if")
        .status()?
        .success()
    {
        return Err("incomplete journal".into());
    }
    render(&fs::read_to_string(dir.join("decisions.txt"))?);
    verify(&dir, &fast)?;
    println!("round {n} awaiting review. No draw queued.");
    Ok(())
}
