//! Account for attrition between the lab and the first trainer prompt.
//! This reads the postgame public journal only, never the live player.
use super::{Result, path};
use std::fmt::Write;
const LABELS: [&str; 8] = [
    "No decision: sample walk",
    "No decision: other",
    "Kept starter",
    "Elective search before a target",
    "Elective search after choosing a target",
    "Mandatory search before a target",
    "Mandatory search after choosing a target",
    "Early field partner",
];
#[derive(Default, Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct Approach {
    rows: [[usize; 5]; 8],
}
fn classify(log: &str) -> usize {
    let committed = log
        .lines()
        .any(|s| s.starts_with("commit\t") && s.split('\t').nth(2) == Some("catch"));
    match path(log) {
        0 => 2,
        1 => 3 + usize::from(committed),
        2 => 5 + usize::from(committed),
        _ if log.contains("Checkpoint: emergency escape catch is the sole HM friend.") => 7,
        _ if log
            .lines()
            .any(|l| l.starts_with("ended: ") && l.contains(" wins=1 status=sample: ")) =>
        {
            0
        }
        _ => 1,
    }
}
impl Approach {
    pub(super) fn record(&mut self, state: &str, log: &str) {
        let r = &mut self.rows[classify(log)];
        let status = log
            .lines()
            .rev()
            .find_map(|l| l.strip_prefix("ended: "))
            .unwrap_or_default();
        if state == "hold" {
            r[4] += 1;
            return;
        }
        r[0] += 1;
        if status.contains("during capture")
            || status.contains("during pivot")
            || status.contains("while catching")
        {
            r[1] += 1;
        } else if status.contains("in field or wild encounter") {
            r[2] += 1;
        } else {
            r[3] += 1;
        }
    }
    pub(super) fn merge(&mut self, b: Self) {
        for (a, r) in self.rows.iter_mut().zip(b.rows) {
            for (x, y) in a.iter_mut().zip(r) {
                *x += y;
            }
        }
    }
    pub(super) fn append(&self, out: &mut String, dead: usize, held: usize) -> Result<()> {
        if self.rows.iter().map(|r| r[0]).sum::<usize>() != dead
            || self.rows.iter().map(|r| r[4]).sum::<usize>() != held
            || self.rows.iter().any(|r| r[0] != r[1] + r[2] + r[3])
        {
            return Err("missing pre-menu outcomes".into());
        }
        writeln!(
            out,
            "\n## What happened before the first Forest trainer menu?\n\nOnly lab winners who never saw that menu. Rows use original keep/scout intent and whether a catch was attempted, not whether it succeeded. The sample walk is the Route 1 clerk leg. Other unclassified travel includes time before the choice. A hold may instead be at the first trainer with no permitted action. Only a terminal reason that explicitly says capture or pivot enters the capture column.\n\n|Last known phase|Faints|Capture|Field or wild|Other|Holds|\n|---|---:|---:|---:|---:|---:|"
        )?;
        for (name, [d, c, w, o, h]) in LABELS.into_iter().zip(self.rows) {
            writeln!(out, "|{name}|{d}|{c}|{w}|{o}|{h}|")?;
        }
        let pre = self.rows[0][0] + self.rows[1][0];
        let search = self.rows[3][0] + self.rows[4][0];
        let action = if pre > search {
            "Measure the actual risky grass on the initial town trips, including the sample walk. Compare reducing crossings against the cost of missing a Potion."
        } else if self.rows[3][0] > self.rows[4][0] {
            "Do not shorten the search just to save travel lives: [both paired tests](../../FOREST-STOPS.md) lost badges. Test reducing exposure without forgoing late catches, charging for recovery trips and medicine."
        } else {
            "Separate capture failures from the return walk and test escape versus extra throws. Count the effects on later field-partner resources."
        };
        writeln!(
            out,
            "\nOf {dead} confirmed pre-menu faints, {pre} had no classified Forest choice or confirmed emergency helper and {search} followed elective scouting. These are counts, not causal effects. **Route diagnostic:** {action}"
        )?;
        Ok(())
    }
}
#[test]
fn original_decision_and_explicit_terminal_reason_are_distinct() {
    let mut d = Approach::default();
    let scout = "legal: keep scout\ncommit\t3\tscout\tgo\n";
    let chase = format!("{scout}commit\t4\tcatch\ttry\n");
    d.record(
        "faint",
        &format!("{scout}ended: frames=100 wins=1 status=lead fainted in field or wild encounter"),
    );
    d.record(
        "faint",
        &format!("{chase}ended: frames=110 wins=1 status=lead fainted during capture"),
    );
    d.record("hold", &chase);
    d.record(
        "faint",
        "ended: frames=99 wins=1 status=sample: lead fainted in field or wild encounter",
    );
    assert_eq!(d.rows[0], [1, 0, 1, 0, 0]);
    assert_eq!(d.rows[3], [1, 0, 1, 0, 0]);
    assert_eq!(d.rows[4], [1, 1, 0, 0, 1]);
    let mut a = d;
    a.merge(d);
    let mut s = String::new();
    a.append(&mut s, 6, 2).unwrap();
    assert!(a.append(&mut s, 5, 2).is_err());
}
