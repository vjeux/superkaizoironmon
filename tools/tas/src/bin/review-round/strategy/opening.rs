//! Diagnose the first trainer decision, not a retrospective best action.
//! Only the frozen prompt *before the first choice* defines its group.
use super::Result;
use crate::decision::opening_choices;
use std::fmt::Write;
const NAMES: [&str; 6] = [
    "No first menu",
    "No move forecast",
    "One, below 80%",
    "One, 80%+",
    "Multiple, below 80%",
    "Multiple, 80%+",
];
const FIRST: &str = "battle trainer wins=1 map=1000 ";
#[derive(Clone, Copy, Default, Debug, PartialEq, Eq)]
pub(super) struct Profile([[usize; 7]; 6], super::approach::Approach);
fn group(log: &str) -> usize {
    let Some((_, tail)) = log
        .lines()
        .find(|l| l.starts_with(FIRST))
        .and_then(|l| log.split_once(l))
    else {
        return 0;
    };
    let tree = tail
        .lines()
        .take_while(|l| {
            !l.starts_with("commit\t") && !l.starts_with('#') && !l.starts_with("battle ")
        })
        .find_map(|l| l.strip_prefix("Tree: "));
    match tree.and_then(opening_choices) {
        None => 1,
        Some((count, favored)) => 2 + 2 * usize::from(count > 1) + usize::from(favored),
    }
}
impl Profile {
    pub(super) fn record(&mut self, wins: usize, state: &str, log: &str, brock: bool) {
        let band = group(log);
        if band == 0 && wins == 1 {
            self.1.record(state, log);
        }
        let r = &mut self.0[band];
        r[0] += 1;
        r[1] += usize::from(wins == 1 && state == "faint");
        r[2] += usize::from(wins >= 2);
        r[3] += usize::from(wins >= 3);
        r[4] += usize::from(brock);
        r[5] += usize::from(state == "hold");
        r[6] += usize::from(wins == 1 && state == "hold");
    }
    pub(super) fn merge(&mut self, other: Self) {
        self.1.merge(other.1);
        for (a, b) in self.0.iter_mut().zip(other.0) {
            for (x, y) in a.iter_mut().zip(b) {
                *x += y;
            }
        }
    }
    pub(super) fn append(&self, out: &mut String, lab: usize, observed: usize) -> Result<()> {
        if lab == 0 {
            return Ok(());
        }
        if self.0.iter().map(|r| r[0]).sum::<usize>() != lab
            || self
                .0
                .iter()
                .any(|r| r[0] != r[1] + r[2] + r[6] || r[2] < r[3] || r[3] < r[4])
        {
            return Err("opening profile does not reconcile".into());
        }
        writeln!(
            out,
            "\n## Where can the first battle choice matter?\n\nRecent observed lab winners, counted once. The group is frozen before the first Forest trainer commitment. The 80% cutoff refers to the best logged rollout clear fraction against the **first opponent only**, not the chance of beating the trainer or Brock. Positive-visit move slots include modeled status moves but not bag items. A menu can offer other actions the model did not score.\n\n|Modeled moves, best duel score|Starts|Fainted before Rick win|Rick beaten|First two|Boulder|Holds anywhere|\n|---|---:|---:|---:|---:|---:|---:|"
        )?;
        for (name, r) in NAMES.iter().zip(self.0) {
            writeln!(
                out,
                "|{name}|{}|{}|{}|{}|{}|{}|",
                r[0], r[1], r[2], r[3], r[4], r[5]
            )?;
        }
        let reach = self.0[4][0] + self.0[5][0];
        let exposed = self.0[4][1] + self.0[5][1];
        let others = self.0[0][1] + self.0[1][1] + self.0[2][1] + self.0[3][1];
        let direction = if others > exposed {
            "Test how runners enter this fight: compare another source of early XP or a different trainer order, including travel risk, before tuning another move score."
        } else if self.0[5][1] >= self.0[4][1] {
            "Inspect favorable first matchups that still end before a trainer win. Separate immediate forecast misses from damage carried into the second opponent."
        } else {
            "Test alternative opening tactics on disadvantaged matchups with multiple scored slots. Include a shifted opponent model."
        };
        writeln!(
            out,
            "\nMultiple scored moves at entry: {reach}/{observed} observed starts ({:.2}%). Among confirmed faints after the lab but before the first trainer win, {exposed} had that opportunity and {others} did not. This is a measure of reach, not avoidable losses. The groups have different runners, and the no-menu group includes travel and failed catches. Holds may occur after wins.\n\n**Diagnostic priority:** {direction} Require progress through Brock, not just favorable opening scores. [Simply increasing the HP penalty](../../FOREST-CARRY.md) did not improve badge totals in either synthetic screen.",
            100. * reach as f64 / observed as f64
        )?;
        self.1.append(out, self.0[0][1], self.0[0][6])
    }
}
#[test]
fn first_choice_only_and_no_bag_or_zero_visit_alternatives() {
    let p = format!(
        "{FIRST}| ONE\nTree: 1:n=5,value=0,clear=4,ko=1 2:n=0,value=0,clear=0,ko=0 5:n=9,value=0,clear=9,ko=0\ncommit\t3\tmove1\tattack"
    );
    assert_eq!(group(&p), 3);
    assert_eq!(
        group(&format!(
            "{p}\n#4 frame 87\n{FIRST}| ONE\nTree: 1:n=9,value=0,clear=8,ko=1 3:n=1,value=0,clear=1,ko=0"
        )),
        3
    );
    assert_eq!(group(&p.replace("2:n=0", "2:n=6")), 5);
    assert_eq!(group(&p.replace("clear=4", "clear=3")), 2);
    assert_eq!(
        group(&format!(
            "{FIRST}| ONE\ncommit\t2\tmove1\tmanual\nTree: 1:n=2,value=0,clear=2,ko=0"
        )),
        1
    );
    assert_eq!(group("battle trainer wins=2 map=1000 | TWO"), 0);
    let mut x = Profile::default();
    x.record(1, "hold", &p, false);
    x.record(1, "faint", "", false);
    x.record(8, "hold", &p, true);
    let mut two = x;
    two.merge(x);
    let mut out = String::new();
    two.append(&mut out, 6, 200).unwrap();
    assert!(out.contains("|One, 80%+|4|0|2|2|2|4|"));
    assert!(two.append(&mut out, 7, 200).is_err());
}
