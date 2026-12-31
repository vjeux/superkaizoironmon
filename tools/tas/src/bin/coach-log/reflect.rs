//! One prospectively knowable alternative per decision, including wins. This
//! module gets only the public journal; an assessment cannot change a tape.
#[path = "../../what_if.rs"]
mod what_if;
use std::fmt::Write;
type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;
#[derive(Debug, PartialEq)]
struct Step {
    frame: usize,
    actual: String,
    other: Vec<String>,
    test: String,
}
fn steps(log: &str) -> Result<Vec<Step>> {
    let mut out = vec![];
    let mut frame = None;
    let mut menu = vec![];
    let mut context = String::new();
    let mut last = None;
    let mut worst = 0;
    let mut test = String::new();
    for l in log.lines() {
        if let Some((n, f)) = l.strip_prefix('#').and_then(|s| s.split_once(" frame ")) {
            if frame.is_some() || n.parse::<usize>()? != out.len() + 1 {
                return Err("missing decision".into());
            }
            frame = Some(f.parse()?);
            context.clear();
            menu.clear();
            test.clear();
        } else if let Some(opts) = l.strip_prefix("legal: ") {
            menu = opts.split_ascii_whitespace().collect()
        } else if let Some(commit) = l.strip_prefix("commit\t") {
            let mut c = commit.split('\t');
            let n = c.next().ok_or("missing number")?.parse::<usize>()?;
            let act = c.next().ok_or("missing choice")?;
            if n != out.len() + 1 || !menu.contains(&act) {
                return Err("committed action not in offered menu".into());
            }
            let mut other = menu
                .iter()
                .filter(|&&a| a != act)
                .map(|&a| a.to_owned())
                .collect::<Vec<_>>();
            if context.to_ascii_lowercase().starts_with("wild capture:") {
                let hp_text = context.split_once("HP ").ok_or("no HP displayed")?.1;
                let (hp, max) = hp_text
                    .split([' ', ';'])
                    .next()
                    .unwrap()
                    .split_once('/')
                    .ok_or("HP format")?;
                let (hp, max) = (hp.parse::<u32>()?, max.parse::<u32>()?);
                if let Some(prev) = last {
                    worst = worst.max(u32::saturating_sub(prev, hp));
                }
                last = Some(hp);
                // A missing action is an interface gap, not something the coach
                // could have selected. Only infer Potion from the *then* bag.
                let potion = context
                    .split_once("bag [")
                    .and_then(|(_, s)| s.split_once(']'))
                    .is_some_and(|(ids, _)| ids.split(',').any(|id| id.trim() == "13"));
                if hp < max && potion && !menu.iter().any(|x| x.starts_with("item")) {
                    other.push("missing:Potion".to_string());
                }
                if worst > 0 && potion {
                    test = what_if::explain(hp, max, 20, worst)
                }
            } else {
                last = None;
                worst = 0;
            }
            if other.is_empty() {
                other.push("forced".into());
            }
            out.push(Step {
                frame: frame.take().ok_or("no prompt")?,
                actual: act.to_owned(),
                other,
                test: std::mem::take(&mut test),
            });
        } else if frame.is_some() && (l.contains(" | map ") || l.starts_with("wild capture:")) {
            context = l.to_owned()
        }
    }
    if frame.is_some() {
        return Err("unresolved prompt".into());
    }
    Ok(out)
}
#[allow(dead_code)] // The launcher only needs validate; coach-log displays the worksheet.
pub fn worksheet(log: &str) -> Result<String> {
    let mut s = String::new();
    for (i, d) in steps(log)?.iter().enumerate() {
        writeln!(
            s,
            "{} @ {} {} instead: {} {}",
            i + 1,
            d.frame,
            d.actual,
            d.other.join("/"),
            d.test
        )?;
    }
    Ok(s)
}
pub fn validate(log: &str, rows: &str) -> Result<usize> {
    let decisions = steps(log)?;
    if decisions.len() != rows.lines().count() {
        return Err("reflect on every decision, in order".into());
    }
    for (i, (d, line)) in decisions.iter().zip(rows.lines()).enumerate() {
        let columns: Vec<_> = line.split('\t').collect();
        let [n, actual, instead, verdict, effect, update] = columns.as_slice() else {
            return Err(format!("step {} needs six columns", i + 1).into());
        };
        if n.parse::<usize>()? != i + 1
            || *actual != d.actual
            || !d.other.iter().any(|x| x == instead)
            || !matches!(*verdict, "keep" | "change" | "uncertain" | "forced")
            || (*instead == "forced") != (*verdict == "forced")
            || effect.trim().len() < 10
            || update.trim().len() < 10
            || line.chars().any(|c| c.is_control() && c != '\t')
        {
            return Err(format!(
                "invalid reflection at step {}: check the original choices",
                i + 1
            )
            .into());
        }
    }
    Ok(decisions.len())
}
#[test]
fn full_reviews() {
    for n in 1..=include_str!("../../../../../routes/blind/coached.tsv")
        .lines()
        .count()
    {
        let base = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../routes/blind");
        let log = std::fs::read_to_string(base.join(format!("coach-{n:02}.txt"))).unwrap();
        let review = std::fs::read_to_string(base.join(format!("what-if-{n:02}.tsv"))).unwrap();
        let actual = validate(&log, &review).unwrap();
        if n <= 7 {
            assert_eq!(actual, [4, 4, 2, 1, 17, 2, 6][n - 1]);
        }
    }
}
#[test]
fn rejects_missing_or_impossible_alternatives() {
    let log = "#1 frame 7\nlegal: move1 move2\ncommit\t1\tmove1\ta\n";
    let row = "1\tmove1\tmove2\tkeep\tA conditional result\tRetain the current plan";
    assert!(validate(log, row).is_ok());
    for bad in [
        "".to_string(),
        row.replace("move2", "move1"),
        row.replace("move2", "move3"),
        row.replace("move2", "missing:Potion"),
        row.replace("keep", "forced"),
    ] {
        assert!(validate(log, &bad).is_err());
    }
}
#[test]
fn no_future_damage_in_earlier_comparisons() {
    let log = include_str!("../../../../../routes/blind/coach-05.txt");
    let d = steps(log).unwrap();
    assert!(d[14].test.is_empty());
    assert!(d[15].test.contains("observed 6 HP"));
    assert!(!d[15].test.contains("17 HP"));
    assert!(d[16].test.contains("observed 17 HP"));
    assert!(d[16].other.contains(&"missing:Potion".to_owned()));
    assert_eq!(
        d,
        steps(&log.replace("no path", "some other outcome")).unwrap()
    );
}
