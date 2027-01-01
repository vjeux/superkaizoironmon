//! One observation per reviewed game. Outcome data never enter the action
//! selector. Forecasts come from the original commitment, not a refit or a
//! policy rerun. In the lab there is exactly one opponent, so a trainer win
//! and an immediate-opponent win agree. This is NOT true in the Forest.
use super::{Result, field, score, text};
use std::{fs, path::Path};

#[derive(Clone, Copy, Default)]
struct Bin {
    count: usize,
    wins: usize,
    predicted: f64,
    unresolved: f64,
    brier: f64,
    single: usize,
}
impl Bin {
    fn add(&mut self, p: f64, unresolved: f64, lab: bool, single: bool) {
        self.count += 1;
        self.wins += usize::from(lab);
        self.predicted += p;
        self.unresolved += unresolved;
        self.brier += (p - f64::from(lab)).powi(2);
        self.single += usize::from(single);
    }
    fn print(self, name: &str) {
        if self.count == 0 {
            println!("{name} n=0");
            return;
        }
        let n = self.count as f64;
        println!(
            "{name} n={} observed={} ({:.3}) predicted={:.2} ({:.3}) unresolved={:.3} Brier={:.4} one-menu-losses={}",
            self.count,
            self.wins,
            self.wins as f64 / n,
            self.predicted,
            self.predicted / n,
            self.unresolved / n,
            self.brier / n,
            self.single
        );
    }
}
fn first(log: &str) -> Result<(f64, f64)> {
    let (pre, commit) = log
        .split_once("\ncommit\t1\t")
        .ok_or("missing first commitment")?;
    if text(pre, "battle lab ").is_none() || pre.contains("\n#2 frame ") {
        return Err("not the first lab prompt".into());
    }
    let tree = text(pre, "Tree: ").ok_or("missing first tree")?;
    let action = commit.split_once('\t').ok_or("missing selected action")?.0;
    let e = score(tree, action).ok_or("selected action has no valid counts")?;
    Ok((
        f64::from(e.clear) / f64::from(e.n),
        f64::from(e.n - e.ko - e.clear) / f64::from(e.n),
    ))
}
/// Only use already-filed, terminal, public journals from a fixed range.
pub fn run(repo: &str, lo: usize, hi: usize) -> Result<()> {
    if lo < 8 || hi < lo {
        return Err("need an ordered range starting at game 8 or later".into());
    }
    let root = Path::new(repo).join("routes/blind");
    let ledger = fs::read_to_string(root.join("coached.tsv"))?;
    let mut totals = Bin::default();
    let mut bins = [Bin::default(); 5];
    let mut phases = [0usize; 5];
    let mut menus = 0;
    for (i, row) in ledger.lines().enumerate().take(hi).skip(lo - 1) {
        let game = i + 1;
        let mut fields = row.splitn(4, '\t');
        if fields.next().ok_or("missing game")?.parse::<usize>()? != game {
            return Err("nonsequential public ledger".into());
        }
        let end = fields.nth(2).ok_or("missing outcome")?;
        let log = fs::read_to_string(root.join(format!("coach-{game:02}.txt")))?;
        if log.lines().last() != Some(format!("ended: {end}").as_str()) {
            return Err(format!("game {game}: receipt differs").into());
        }
        let review = fs::read_to_string(root.join(format!("what-if-{game:02}.tsv")))?;
        menus += crate::reflect::validate(&log, &review)?;
        let (p, unfinished) = first(&log).map_err(|e| format!("game {game}: {e}"))?;
        let wins = field(end, "wins=").ok_or("bad outcome")?.parse::<usize>()?;
        let lab = wins > 0;
        if !lab && !end.contains("fainted") {
            return Err(format!("game {game}: ambiguous lab outcome").into());
        }
        let single = !lab && log.lines().filter(|s| s.starts_with("battle lab ")).count() == 1;
        totals.add(p, unfinished, lab, single);
        bins[((p * 5.0) as usize).min(4)].add(p, unfinished, lab, single);
        for (index, stage) in [
            "wins=1 map=1000 ",
            "wins=2 map=1000 ",
            "wins=3 map=1000 ",
            "wins=5 map=1000 ",
            "map=6002 ",
        ]
        .into_iter()
        .enumerate()
        {
            phases[index] += usize::from(
                log.lines()
                    .any(|s| s.starts_with("battle trainer ") && s.contains(stage)),
            );
        }
    }
    if totals.count != hi - lo + 1 {
        return Err("requested range is not fully filed".into());
    }
    println!(
        "games={lo}..={hi} reviewed decisions={menus} reached trainer menus: Forest 1,2,3,5 and Pewter={phases:?}"
    );
    totals.print("lab");
    for (b, name) in bins
        .into_iter()
        .zip(["[0,.2)", "[.2,.4)", "[.4,.6)", "[.6,.8)", "[.8,1]"])
    {
        b.print(name);
    }
    Ok(())
}
#[test]
fn no_outcome_or_later_menu_in_forecast() {
    let prefix = "#1 frame 9000\nbattle lab wins=0\nTree: 1:n=100,value=90,clear=60,ko=30 2:n=100,value=91,clear=55,ko=45\ncommit\t1\tmove1\tgoal\n";
    assert_eq!(first(prefix).unwrap(), (0.6, 0.1));
    assert_eq!(
        first(&format!(
            "{prefix}#2 frame 9110\nTree: 1:n=5,value=99,clear=5,ko=0\nended: arbitrary"
        ))
        .unwrap(),
        (0.6, 0.1)
    );
    assert!(first(&prefix.replace("move1", "move3")).is_err());
    assert!(first(&prefix.replace("ko=30", "ko=50")).is_err());
}
