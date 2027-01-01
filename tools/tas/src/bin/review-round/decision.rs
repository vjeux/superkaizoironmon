//! Machine review of a single public commitment at a time. The reviewer gets
//! only the prompt through commit, never subsequent events or any cartridge.
//! Scores are logged model rollouts, not probabilities or alternate histories.
#[path = "calibrate.rs"]
pub mod calibrate;
use std::fmt::Write;
type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;
#[derive(Debug, Default)]
pub struct Review {
    pub rows: String,
    pub choices: usize,
    pub battle: usize,
    pub close: usize,
    pub zero: usize,
    pub unscored: usize,
    pub heal: usize,
    pub spend: usize,
    pub first_risk: Option<usize>,
    pub first_forest: bool,
    pub second_forest: bool,
    pub gym: bool,
}
#[derive(Clone, Copy, Debug)]
struct Eval {
    n: i32,
    value: i32,
    clear: i32,
    ko: i32,
}
fn field<'a>(s: &'a str, key: &str) -> Option<&'a str> {
    s.split_ascii_whitespace().find_map(|x| x.strip_prefix(key))
}
fn score(tree: &str, a: &str) -> Option<Eval> {
    let slot = if let Some(num) = a.strip_prefix("move") {
        num.parse::<usize>().ok()?
    } else if let Some(item) = a.strip_prefix("item") {
        let arg = format!("Some({item})");
        if field(tree, "heal=") == Some(&arg) {
            5
        } else if field(tree, "cure=") == Some(&arg) {
            6
        } else {
            return None;
        }
    } else {
        return None;
    };
    let line = field(tree, &format!("{slot}:n="))?;
    let mut f = line.split(',');
    let n = f.next()?.parse().ok()?;
    let value = f.next()?.strip_prefix("value=")?.parse().ok()?;
    let clear = f.next()?.strip_prefix("clear=")?.parse().ok()?;
    let ko = f.next()?.strip_prefix("ko=")?.parse().ok()?;
    (n > 0 && clear >= 0 && ko >= 0 && clear + ko <= n).then_some(Eval {
        n,
        value,
        clear,
        ko,
    })
}
/// Number of modeled opening moves and the largest *duel* clear fraction.
/// Count neither bags nor zero-visit candidates as alternate attacks.
pub(super) fn opening_choices(tree: &str) -> Option<(usize, bool)> {
    let mut count = 0;
    let mut favored = false;
    for a in ["move1", "move2", "move3", "move4"] {
        if let Some(e) = score(tree, a) {
            count += 1;
            favored |= i64::from(e.clear) * 5 >= i64::from(e.n) * 4;
        }
    }
    (count > 0).then_some((count, favored))
}
fn name(prompt: &str, a: &str) -> String {
    if let Some(n) = a.strip_prefix("move").or_else(|| a.strip_prefix("replace"))
        && let Some(line) = prompt
            .lines()
            .find_map(|l| l.strip_prefix(&format!("{n}: ")))
    {
        return line.split_once(" power=").map_or(a, |x| x.0).to_string();
    }
    if a.starts_with("item")
        && let Some(l) = prompt.lines().find(|l| l.starts_with(&format!("{a}:")))
    {
        return l.to_owned();
    }
    a.into()
}
fn text<'a>(s: &'a str, key: &str) -> Option<&'a str> {
    s.lines().find_map(|l| l.strip_prefix(key))
}
fn line_hp(line: &str) -> Option<(u32, u32)> {
    let (x, y) = line
        .split_once(" HP ")?
        .1
        .split_ascii_whitespace()
        .next()?
        .trim_end_matches([',', ';'])
        .split_once('/')?;
    Some((x.parse().ok()?, y.parse().ok()?))
}
fn band_spent(prompt: &str) -> bool {
    let Some(slot) = text(prompt, "Exposure: Choice Band announced only slot ")
        .and_then(|x| x.strip_suffix("; PP 0."))
        .and_then(|x| x.parse::<u8>().ok())
    else {
        return false;
    };
    if !(1..=4).contains(&slot)
        || !prompt
            .lines()
            .any(|l| l.starts_with("battle lab wins=0 map=4003 "))
    {
        return false;
    }
    let mut seen = 0u8;
    let mut blocked = false;
    for line in prompt.lines() {
        if line.starts_with("item") {
            return false;
        }
        if let Some((s, detail)) = line.split_once(": ")
            && let Ok(n) = s.parse::<u8>()
        {
            if !(1..=4).contains(&n) || seen & (1 << n) != 0 || !detail.ends_with(" unavailable") {
                return false;
            }
            seen |= 1 << n;
            let Some(pp) = detail
                .split_once(" PP ")
                .and_then(|(_, t)| t.split_whitespace().next())
                .and_then(|x| x.parse::<u32>().ok())
            else {
                return false;
            };
            if pp != 0 {
                if n == slot || !detail.ends_with(" Choice-Band unavailable") {
                    return false;
                }
                blocked = true;
            }
        }
    }
    blocked && seen & (1 << slot) != 0
}
#[test]
fn choice_band_requires_the_named_slot_to_be_spent() {
    let p = "battle lab wins=0 map=4003 | CORPHISH\nExposure: Choice Band announced only slot 1; PP 0.\n1: ICE BEAM PP 0 special unavailable\n2: WISH PP 10 status Choice-Band unavailable\n3: DOUBLE TEAM PP 15 status Choice-Band unavailable\n4: FACADE PP 20 physical Choice-Band unavailable";
    assert!(band_spent(p));
    for wrong in [
        p.replace("slot 1", "slot 4"),
        p.replace("PP 0 special", "PP 1 special"),
        p.replace("Choice-Band ", ""),
        p.replace("battle lab", "battle trainer"),
        format!("{p}\nitem0: Potion"),
    ] {
        assert!(!band_spent(&wrong));
    }
}
fn locked(prompt: &str) -> bool {
    let mut found = false;
    let mut seen = 0u8;
    for line in prompt.lines() {
        if line.starts_with("item") {
            return false;
        }
        if let Some((slot, detail)) = line.split_once(": ")
            && let Ok(n) = slot.parse::<u8>()
        {
            if !(1..=4).contains(&n) || seen & (1 << n) != 0 || !detail.ends_with(" unavailable") {
                return false;
            }
            seen |= 1 << n;
            let Some(pp) = detail
                .split_once(" PP ")
                .and_then(|(_, t)| t.split_whitespace().next())
                .and_then(|x| x.parse::<u32>().ok())
            else {
                return false;
            };
            if pp > 0 {
                found = true;
                if !(detail.ends_with(" Disable unavailable")
                    || detail.ends_with(" Torment unavailable"))
                {
                    return false;
                }
            }
        }
    }
    found
}
#[test]
fn controller_exclusions_cannot_trigger_struggle() {
    let data = "1: OCTAZOOKA PP 6 special Torment unavailable\n2: DRAGON RAGE PP 0 special unavailable\n3: SUPERPOWER PP 0 physical unavailable\n4: STOMP PP 14 physical Disable unavailable";
    assert!(locked(data));
    for drift in [
        data.replace("Disable ", ""),
        data.replace("Torment ", ""),
        data.replace("PP 0", "PP 2"),
        format!("{data}\nitem2: Potion"),
    ] {
        assert!(!locked(&drift));
    }
}
fn exhausted(prompt: &str) -> bool {
    let mut seen = 0u8;
    for line in prompt.lines() {
        if line.starts_with("item") {
            return false;
        }
        if let Some((slot, detail)) = line.split_once(": ")
            && let Ok(n) = slot.parse::<u8>()
        {
            if !(1..=4).contains(&n)
                || seen & (1 << n) != 0
                || !detail.contains(" PP 0 ")
                || !detail.ends_with(" unavailable")
            {
                return false;
            }
            seen |= 1 << n;
        }
    }
    seen != 0
}
fn issue(r: &mut Review) {
    r.first_risk.get_or_insert(r.choices);
}
fn entry(r: &mut Review, prompt: &str, n: usize, a: &str) -> Result<()> {
    if r.choices + 1 != n {
        return Err("nonsequential decision".into());
    }
    r.choices = n;
    let menu = text(prompt, "legal: ")
        .ok_or("missing choices")?
        .split_ascii_whitespace()
        .collect::<Vec<_>>();
    if !menu.contains(&a) {
        return Err("action outside offered menu".into());
    }
    let tree = text(prompt, "Tree: ").unwrap_or("");
    let offered = menu.iter().copied().filter(|&m| m != a).collect::<Vec<_>>();
    let suggested = text(prompt, "Alternative: ").filter(|m| offered.contains(m));
    let alt = offered
        .iter()
        .copied()
        .filter_map(|m| score(tree, m).map(|s| (m, s.value)))
        .max_by_key(|x| x.1)
        .map(|x| x.0)
        .or(suggested)
        .or_else(|| offered.first().copied())
        .unwrap_or("forced");
    let selected = name(prompt, a);
    let other = name(prompt, alt);
    let mut verdict = "uncertain";
    let mut effect = String::new();
    let mut check = String::new();
    if a.starts_with("item") {
        r.spend += 1;
    }
    if let Some(ob) = text(prompt, "battle ") {
        r.battle += 1;
        r.gym |= ob.contains("map=6002 ");
        if ob.contains("map=1000 ") {
            r.first_forest |= ob.contains("wins=1 ");
            r.second_forest |= ob.contains("wins=2 ");
        }
        let (hp, max) = line_hp(ob).ok_or("missing own HP")?;
        let enemy = text(prompt, "vs ")
            .and_then(|x| x.split_once(" public types="))
            .map_or("unknown foe", |x| x.0);
        write!(effect, "At {hp}/{max} vs {enemy}: ")?;
        let danger = field(tree, "reply-window-loss=Some(")
            .and_then(|x| x.trim_end_matches(')').parse::<u32>().ok());
        let lethal = danger.is_some_and(|d| d >= hp);
        let meds = menu.iter().filter(|m| m.starts_with("item")).count();
        if lethal && meds > 0 && !a.starts_with("item") {
            r.heal += 1;
            issue(r);
        }
        if let Some(s) = score(tree, a) {
            if s.clear == 0 {
                r.zero += 1;
                issue(r);
            }
            write!(
                effect,
                "{selected} modeled {}/{} clears, {} KOs against us",
                s.clear, s.n, s.ko
            )?;
            if let Some(b) = score(tree, alt) {
                let delta = s.value - b.value;
                write!(
                    effect,
                    "; {other} modeled {}/{} clears, {} KOs against us. Value gap {delta:+}.",
                    b.clear, b.n, b.ko
                )?;
                if delta.abs() <= 150 {
                    r.close += 1;
                    issue(r);
                }
                if delta < 0 {
                    verdict = "change";
                    issue(r);
                } else if delta > 150 && s.clear > 0 && s.clear * b.n >= b.clear * s.n && !lethal {
                    verdict = "keep";
                }
                if s.clear * b.n < b.clear * s.n {
                    check="Inspect the HP, medicine and PP trade against lower immediate modeled survival.".into();
                    issue(r);
                }
            } else if alt != "forced" {
                r.unscored += 1;
                issue(r);
                write!(
                    effect,
                    "; offered {other} has no comparable search estimate."
                )?;
                check="Check whether a legality guard, missing mechanic or resource reservation excluded the alternative.".into();
            }
        } else if menu.len() == 1
            && alt == "forced"
            && text(prompt, "Alternative: ") == Some("forced")
            && field(tree, "nodes=") == Some("1")
            && field(tree, "transitions=") == Some("0")
            && !tree.contains(":n=")
        {
            write!(
                effect,
                "{selected} was the sole offered move. The tree had zero transitions; there is no scored alternative."
            )?;
            check =
                "Check the original legality and PP constraints, not an invented rollout result."
                    .into();
            r.unscored += 1;
            issue(r);
        } else if menu.len() > 1
            && text(prompt, "Alternative: ") == Some(alt)
            && field(tree, "nodes=") == Some("1")
            && field(tree, "transitions=") == Some("0")
            && !tree.contains(":n=")
        {
            r.unscored += 1;
            issue(r);
            write!(
                effect,
                "The menu listed {selected} and {other}, but zero transitions were simulated. Check for item locks or move restrictions; the alternative may be rejected."
            )?;
            check="Do not assign rollout estimates to an unscored choice. Verify what the interface actually allowed.".into();
        } else if a == "fight"
            && menu == ["fight"]
            && tree == "fallback=band-spent"
            && text(prompt, "Alternative: ") == Some("forced")
            && band_spent(prompt)
        {
            r.unscored += 1;
            issue(r);
            effect.push_str("The Choice Band message identified a move with no PP left. Fight requests Struggle without picking any slot.");
            check="Check the announced lock and Struggle recoil; spare PP in other slots is not an available alternative.".into();
        } else if a == "fight"
            && menu == ["fight"]
            && tree == "fallback=temporary-lock"
            && text(prompt, "Alternative: ") == Some("forced")
            && locked(prompt)
        {
            r.unscored += 1;
            issue(r);
            effect.push_str("Every move with PP is blocked by Disable or Torment. Fight leaves the game to choose Struggle with recoil; no move slot selected.");
            check = "Check the public restrictions again when the next turn begins.".into();
        } else if a == "fight"
            && menu == ["fight"]
            && tree == "fallback=forced-fight"
            && text(prompt, "Alternative: ") == Some("forced")
            && exhausted(prompt)
        {
            r.unscored += 1;
            issue(r);
            effect.push_str("All PP gone and no medicine offered; Fight forces Struggle with recoil. No scored alternative.");
            check="Review earlier PP allocation and move learning; never assume Struggle just because the policy forbids remaining moves.".into();
        } else if tree == "fallback=legal-pp" && text(prompt, "Alternative: ").is_some() {
            r.unscored += 1;
            issue(r);
            write!(
                effect,
                "Unscored fallback: {selected} rather than {other}. No comparable tree estimate. The action was in the offered trainer menu."
            )?;
            check =
                "Recheck PP, last visible rejection, and whether remaining moves can deal damage."
                    .into();
        } else if tree.is_empty() && text(prompt, "Alternative: ").is_none() {
            // Manual interventions have no tree and no engine alternative.
            // Allow the worksheet, never an automatic sign-off. Never
            // manufacture rollout counts.
            r.unscored += 1;
            issue(r);
            write!(
                effect,
                "Unscored manual choice: {selected} rather than {other}. No simulated survival comparison is available."
            )?;
            check="Stop for manual review of legal moves, PP, and whether either choice can still deal damage.".into();
        } else {
            return Err(format!("missing selected battle estimate at {n}").into());
        }
        if lethal {
            write!(
                effect,
                " A repeat of the observed {} HP loss is lethal.",
                danger.unwrap()
            )?;
            check = format!(
                "Check move order and a finish before the reply; {meds} item choices offered. Net losses can include other effects."
            );
        }
        if check.is_empty() {
            check=if s_zero(tree,a){"No clear in sampled lines. Test disruption, priority and model omissions; do not infer impossibility."}else if verdict=="uncertain"{"Re-evaluate this close or resource-sensitive race on independent synthetic cases, not this cartridge."}else if a.starts_with("item"){"Compare effective healing with the cost of a free reply and the remaining block."}else if tree.contains("next-order-hint=Some(false)"){"Check whether a slower attack can survive first; selection is not execution."}else{"Retain the modeled edge only if it carries health, PP and recovery into the next forced fight."}.into();
        }
    } else if let Some(m) = text(prompt, "level-up: ") {
        let new = m.split(" power=").next().unwrap();
        effect = format!(
            "For {new}, {a} ({selected}) versus {alt} ({other}): accepting consumes a slot and declining retains the old coverage."
        );
        check="Check usable move types, PP, attack class and loss of support before the next trainer.".into();
    } else if let Some(c) = text(prompt, "wild capture: ") {
        effect = format!(
            "{}: {a} versus {alt}. A failed throw or failed escape can cost another reply.",
            c.split(';').next().unwrap()
        );
        check = "Check known damage, safe exit and the ball reserved for the field partner.".into();
    } else if let Some(c) = text(prompt, "wild blocked: ") {
        effect = format!(
            "{c} {selected} versus {other}. A healing item can buy a reply but neither recovery nor Speed removes Block."
        );
        check="Use only legal items. Seek an opponent-initiated exit, not extra XP. Protect an emergency ball in future attempts.".into();
    } else if let Some(c) = text(prompt, "wild ") {
        effect = format!(
            "{c}: {a} versus {other}. Using a medicine can expose the lead to another attack; escape can fail."
        );
        check =
            "Compare the observed HP and status with the value of avoiding an extra turn in grass."
                .into();
    } else if let Some(c) = prompt.lines().find(|l| l.contains(" | map ")) {
        let state = c.split_once(" | map ").unwrap().1;
        let trade = if menu.contains(&"catch") {
            "Catching commits before stats; passing spends more time in grass"
        } else if menu.contains(&"rival") {
            "The detour can buy XP before Pewter but exposes the lead to two opponents"
        } else if menu.contains(&"center") {
            "A Center can repair health and PP but adds return travel and possible wilds"
        } else if menu.contains(&"scout") {
            "Scouting trades a known set for uncertain catch quality and escape risk"
        } else {
            return Err(format!("unsupported field choice {n}").into());
        };
        effect = format!("Map {state}: {a} versus {alt}. {trade}.");
        check="Compare paired checkpoint clears and remaining medicine using only information visible before commitment.".into();
    } else {
        return Err(format!("unrecognized decision {n}").into());
    }
    if alt == "forced" {
        verdict = "forced";
        effect.push_str(" Only one action was offered by the controller.");
        check =
            "Inspect the menu for omitted legal choices before calling the situation unavoidable."
                .into();
    }
    if effect.contains(['\n', '\t']) || check.contains(['\n', '\t']) {
        return Err("multiline decision".into());
    }
    writeln!(r.rows, "{n}\t{a}\t{alt}\t{verdict}\t{effect}\t{check}")?;
    Ok(())
}
fn s_zero(tree: &str, a: &str) -> bool {
    score(tree, a).is_some_and(|s| s.clear == 0)
}
pub fn review(s: &str) -> Result<Review> {
    let mut r = Review::default();
    let mut p = String::new();
    let mut active = false;
    for l in s.lines() {
        if l.starts_with('#') {
            if active {
                return Err("prompt overlap".into());
            }
            active = true;
            p.clear();
        } else if let Some(c) = l.strip_prefix("commit\t") {
            if !active {
                return Err("orphan commitment".into());
            }
            let mut f = c.split('\t');
            let n = f.next().ok_or("step")?.parse()?;
            let a = f.next().ok_or("action")?;
            entry(&mut r, &p, n, a)?;
            active = false;
        } else if active {
            writeln!(p, "{l}")?;
        }
    }
    if active || r.choices == 0 {
        return Err("incomplete or empty game".into());
    }
    Ok(r)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn zero_rollouts_for_locked_move_are_not_a_win_estimate() {
        let p = "#1 frame 10295\nbattle lab wins=0 map=4003 | HITMONCHAN L5 HP 30/30 OVERGROW\nvs PARASECT L8 bar 48/48 public types=[6,12]\nlegal: move1 move2 move3 move4\nTree: nodes=1 transitions=0 predictor=pressure\nAlternative: move1\ncommit\t1\tmove3\tOnly Confuse Ray after Choice Band\n";
        let r = review(p).unwrap();
        assert_eq!(r.unscored, 1);
        assert!(r.rows.contains("zero transitions"));
        assert!(!r.rows.contains("modeled"));
        assert!(review(&p.replace("transitions=0", "transitions=7")).is_err());
    }
    #[test]
    fn forced_fight_requires_visible_exhaustion() {
        let p = "#1 frame 19987\nbattle trainer wins=1 map=1000 | LEAD L9 HP 13/39\nvs FOE L9 bar 30/48\n1: THIEF power=40 PP 0 special unavailable\n2: DISABLE power=0 PP 0 status unavailable\nlegal: fight\nTree: fallback=forced-fight\nAlternative: forced\ncommit\t1\tfight\tForced Struggle\n";
        let r = review(p).unwrap();
        assert_eq!(r.unscored, 1);
        assert!(r.rows.contains("forces Struggle"));
        for drift in [
            p.replacen("PP 0", "PP 20", 1),
            p.replace("legal: fight", "legal: fight item1"),
            p.replace("legal: fight", "item2: bag id=13 heal=20\nlegal: fight"),
            p.replace("2: DISABLE", "1: DISABLE"),
        ] {
            assert!(review(&drift).is_err());
        }
    }
    #[test]
    fn no_hindsight() {
        let journal = include_str!("../../../../../routes/blind/coach-21.txt");
        let p = journal.split_once("#2 frame").unwrap().0;
        let first = review(p).unwrap();
        assert_eq!(first.choices, 1);
        assert!(review(journal).unwrap().rows.starts_with(&first.rows));
        assert!(review(&p.replace("legal: move2", "legal: move1")).is_err());
    }
    #[test]
    fn only_an_unscored_intervention_can_lack_a_tree() {
        let before = "#1 frame 75\nbattle lab | LEAD L5 HP 5/30\nvs FOE L8 bar 1/48\n1: PROTECT power=0\n2: FAKE OUT power=40\nlegal: move1 move2\n";
        let commit = "commit\t1\tmove2\tSpend PP while the foe is asleep\n";
        let r = review(&format!("{before}{commit}")).unwrap();
        assert_eq!(r.unscored, 1);
        assert!(r.rows.contains("Unscored manual choice"));
        assert!(review(&format!("{before}Alternative: move1\n{commit}")).is_err());
        assert!(review(&format!("{before}Tree: malformed\n{commit}")).is_err());
    }
    #[test]
    fn reject_fabricated_scores() {
        assert!(score("2:n=8,value=5,clear=5,ko=6", "move2").is_none());
        assert_eq!(
            score("heal=Some(3) 5:n=8,value=5,clear=5,ko=2", "item3")
                .unwrap()
                .clear,
            5
        );
    }
}
