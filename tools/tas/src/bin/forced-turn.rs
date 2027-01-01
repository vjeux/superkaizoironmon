//! Act only on a trainer prompt already exposed by the coaching socket. No
//! emulator, ROM, journal or frame controls. One reply per numbered prompt.
use std::{
    env,
    io::{Read, Write},
    net::Shutdown,
    os::unix::net::UnixStream,
    path::Path,
};
type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;
fn exchange(path: &Path, message: &str) -> Result<String> {
    let mut s = UnixStream::connect(path)?;
    s.write_all(message.as_bytes())?;
    s.shutdown(Shutdown::Write)?;
    let mut answer = String::new();
    s.read_to_string(&mut answer)?;
    Ok(answer)
}
fn forced(s: &str) -> Option<(usize, &str, u32)> {
    let mut lines = s.lines();
    let n = lines
        .next()?
        .strip_prefix('#')?
        .split_once(" frame ")?
        .0
        .parse()
        .ok()?;
    if !s
        .lines()
        .any(|l| l.starts_with("battle lab ") || l.starts_with("battle trainer "))
    {
        return None;
    }
    let act = s.lines().find_map(|l| l.strip_prefix("legal: "))?;
    if !matches!(act, "move1" | "move2" | "move3" | "move4") {
        return None;
    }
    let prefix = format!("{}: ", &act[4..]);
    let line = s.lines().find(|l| l.starts_with(&prefix))?;
    let pp = line
        .split_once(" PP ")?
        .1
        .split_whitespace()
        .next()?
        .parse::<u32>()
        .ok()?;
    if pp == 0
        || line.contains(" unavailable")
        || s.contains("CAN'T USE")
        || s.contains("TAUNT PREVENTS")
    {
        return None;
    }
    Some((n, act, pp))
}
fn locked_rejection(s: &str) -> Option<(usize, &str)> {
    // Historical frozen workers have no explicit hold op. The observed
    // move pickers have exactly one listed action, refused by the game.
    // Never drive any battle turn or branch on the frame counter here.
    let (header, refusal) = if s
        .contains("battle trainer wins=1 map=1000 | VENUSAUR L8 HP 20/25 VOLT ABSORB ")
        && s.contains("vs GIRAFARIG L9 bar 17/48 ")
        && s.contains("1: WISH power=0 ")
        && s.contains("3: BATON PASS power=0 ")
        && s.contains("4: MUD SPORT power=0 ")
        && s.contains(" PP 33 physical ability-adjusted acc=95\n")
        && s.lines().filter(|l| l.ends_with(" unavailable")).count() == 3
    {
        (
            "2: METAL CLAW power=50 ",
            "VENUSAUR CAN'T USE THE SEALED METAL CLAW!",
        )
    } else if s.contains("battle lab wins=0 map=4003 | MAGBY L5 HP 9/24 STENCH ")
        && s.contains("vs MILTANK L8 bar 18/48 ")
        && s.contains("1: BLIZZARD power=120 ")
        && s.contains(" PP 0 special ")
        && s.contains("2: SNATCH power=0 ")
        && s.contains("3: SNORE power=40 ")
        && s.contains(" PP 9 special ")
    {
        (
            "4: BLAZE KICK power=85 ",
            "MAGBY CAN'T USE THE SEALED BLAZE KICK!",
        )
    } else if s.contains("battle lab wins=0 map=4003 | BULBASAUR L5 HP 13/23 INTIMIDATE ")
        && s.contains("vs NOSEPASS L8 bar 4/48 ")
        && s.contains("2: EXPLOSION power=")
        && s.contains("3: SACRED FIRE power=")
        && s.contains("4: SWALLOW power=")
    {
        (
            "1: DESTINY BOND power=0 ",
            "BULBASAUR CAN'T USE DESTINY BOND AFTER THE TAUNT!",
        )
    } else if s.contains("battle trainer wins=1 map=1000 | GOLDEEN L8 HP 14/30 HUGE POWER ")
        && s.contains("vs BULBASAUR L9 bar 37/48 ")
        && s.contains("2: DOUBLESLAP power=")
        && s.contains("3: LICK power=")
        && s.contains("4: BONEMERANG power=")
    {
        (
            "1: TAUNT power=0 ",
            "GOLDEEN CAN'T USE TAUNT AFTER THE TAUNT!",
        )
    } else {
        return None;
    };
    if !s.lines().any(|l| l == refusal)
        || !s
            .lines()
            .any(|l| l.starts_with(header) && !l.ends_with(" unavailable"))
        || !s.ends_with(if header.starts_with("4: ") {
            "legal: move4\n"
        } else if header.starts_with("2: ") {
            "legal: move2\n"
        } else {
            "legal: move1\n"
        })
        || s.contains(" USED ")
        || s.contains("WHAT WILL ")
        || s.contains("FAINTED!")
    {
        return None;
    }
    let id = s
        .split_whitespace()
        .next()?
        .strip_prefix('#')?
        .parse()
        .ok()?;
    Some((id, s.split_once("battle ")?.1))
}
fn close_refused(path: &Path, mut s: String) -> Result<()> {
    let (mut n, body) = locked_rejection(&s).ok_or("not a recognized blocked move picker")?;
    let body = body.to_string();
    let magby = body.starts_with("lab wins=0 map=4003 | MAGBY ");
    let venusaur = body.starts_with("trainer wins=1 map=1000 | VENUSAUR ");
    if magby != path.starts_with("coached267347") || venusaur != path.starts_with("coached395636") {
        return Err("wrong pinned menu".into());
    }
    let (slot, reason) = if venusaur {
        ("move2", "Imprison")
    } else if magby {
        ("move4", "Imprison")
    } else {
        ("move1", "Taunt")
    };
    for _ in 0..320 {
        if locked_rejection(&s) != Some((n, body.as_str())) {
            println!("{s}");
            return Ok(());
        }
        s = exchange(
            path,
            &format!(
                "{n}\t{slot}\tThe sole listed move is refused by {reason}. Confirm only this rejected slot up to the frozen input guard. No legal turn advances; preserve the hold for correction."
            ),
        )?;
        n += 1;
    }
    println!("{s}");
    Ok(())
}
#[test]
fn imprisoned_metal_claw_refuses_only_the_frozen_slot() {
    let prompt = "#34 frame 64988\nVENUSAUR CAN'T USE THE SEALED METAL CLAW!\nbattle trainer wins=1 map=1000 | VENUSAUR L8 HP 20/25 VOLT ABSORB effective\nvs GIRAFARIG L9 bar 17/48 public\n1: WISH power=0 unavailable\n2: METAL CLAW power=50 acc=95 type=8 prio=0 contact PP 33 physical ability-adjusted acc=95\n3: BATON PASS power=0 unavailable\n4: MUD SPORT power=0 unavailable\nlegal: move2\n";
    assert_eq!(locked_rejection(prompt).unwrap().0, 34);
    for other in [
        prompt.replace("move2", "move1"),
        prompt.replace("move2", "move2 move4"),
        prompt.replace("PP 33", "PP 32"),
        prompt.replace("SEALED METAL CLAW", "SEALED WISH"),
        prompt.replace("20/25", "19/25"),
        prompt.replace("VENUSAUR CAN'T", "FOE VENUSAUR CAN'T"),
        prompt.replace("17/48", "16/48"),
        prompt.replace("WISH power=0 unavailable", "WISH power=0"),
        format!("FOE GIRAFARIG USED IMPRISON!\n{prompt}"),
    ] {
        assert!(locked_rejection(&other).is_none());
    }
}
#[test]
fn sealed_slot_must_be_the_sole_entry() {
    let prompt = "#13 frame 11583\nMAGBY CAN'T USE THE SEALED BLAZE KICK!\nbattle lab wins=0 map=4003 | MAGBY L5 HP 9/24 STENCH effective\nvs MILTANK L8 bar 18/48 public\n1: BLIZZARD power=120 PP 0 special unavailable\n2: SNATCH power=0 unavailable\n3: SNORE power=40 unavailable\n4: BLAZE KICK power=85 PP 9 special ready\nlegal: move4\n";
    assert_eq!(locked_rejection(prompt).unwrap().0, 13);
    for alt in [
        prompt.replace("legal: move4", "legal: move1"),
        prompt.replace("legal: move4", "legal: move3 move4"),
        prompt.replace("SEALED BLAZE KICK!", "SEALED SNATCH!"),
        prompt.replace("9/24", "8/24"),
    ] {
        assert!(locked_rejection(&alt).is_none());
    }
}
fn main() -> Result<()> {
    let path = std::path::PathBuf::from(env::args().nth(1).ok_or("need prompt directory")?)
        .join("turn.sock");
    let mut s = exchange(&path, "show")?;
    if env::args().nth(2).as_deref() == Some("--refused-hold") {
        if !matches!(
            env::args().nth(1).as_deref(),
            Some("coached161241" | "coached176972" | "coached267347" | "coached395636")
        ) {
            return Err("only pinned frozen menus".into());
        }
        return close_refused(&path, s);
    }
    let mut previous = None;
    for _ in 0..80 {
        if s.contains("battle trainer wins=1 map=1000 | NIDOKING ")
            && s.contains("vs WEEDLE ")
            && s.contains("1: SAFEGUARD power=")
            && s.contains("3: TAUNT power=")
            && s.contains("4: EXTREMESPEED power=")
            && s.contains(" PP 0 physical")
            && s.contains("legal: move1 move3\n")
            && !s.contains("NIDOKING CAN'T USE")
            && !s.contains("EFFECT ALLOWS ONLY")
        {
            let number = s
                .split_whitespace()
                .next()
                .and_then(|x| x.strip_prefix('#'))
                .ok_or("prompt")?
                .parse::<usize>()?;
            s = exchange(
                &path,
                &format!(
                    "{number}\tmove1\tMaintain Safeguard without renewing Taunt while attacks are depleted. Let Weedle spend status PP rather than forcing super-effective Confusion."
                ),
            )?;
            continue;
        }
        let strategy = if s.contains("legal: move1 move2 move4\n")
            && s.contains("battle lab ")
            && s.contains("1: MEMENTO power=")
            && s.contains("4: ICE PUNCH power=")
        {
            Some((
                "move4",
                "Keep attacking with Ice Punch; Memento would end the run and the opponent has already used Taunt.",
            ))
        } else if s.contains("battle lab ")
            && s.contains("2: REVENGE power=")
            && s.contains("4: LUSTER PURGE power=")
            && s.contains("legal: move1 move2 move4\n")
        {
            Some((
                "move4",
                "Luster Purge can drop Special Defense and deals neutral damage without relying on the opponent attacking.",
            ))
        } else if s.contains("battle lab ")
            && s.contains("2: REVENGE power=")
            && s.contains("legal: move1 move2\n")
        {
            Some((
                "move2",
                "Use remaining neutral attack after exhausting the special option; avoid Taunt failures.",
            ))
        } else if s.contains("legal: move2 move3\n")
            && s.contains("battle trainer ")
            && s.contains("2: RAIN DANCE power=")
            && s.contains("3: LOVELY KISS power=")
            && s.contains("4: MIST BALL power=")
            && s.contains(" PP 0 special")
        {
            if s.contains("FAST ASLEEP") || s.contains("FELL ASLEEP") {
                Some((
                    "move2",
                    "Spend Rain Dance PP while asleep; retain the sleep move for when the target wakes.",
                ))
            } else {
                Some((
                    "move3",
                    "Sleep the opponent while exhausting the remaining PP after Mist Ball ran out.",
                ))
            }
        } else {
            None
        };
        if let Some((act, why)) = strategy {
            let i = s
                .split_whitespace()
                .next()
                .ok_or("no number")?
                .strip_prefix('#')
                .ok_or("bad number")?
                .parse::<usize>()?;
            if s.contains("CAN'T USE") || s.contains("EFFECT ALLOWS ONLY") {
                break;
            }
            s = exchange(&path, &format!("{i}\t{act}\t{why}"))?;
            continue;
        }
        if s.contains("legal: move1 move4\n")
            && s.contains("1: FLATTER power=")
            && s.contains("4: PSYCH UP power=")
            && s.contains("battle trainer ")
            && s.contains("3: NEEDLE ARM power=")
            && s.contains(" PP 0 special")
            && !s.contains("CAN'T USE")
        {
            let number = s
                .lines()
                .next()
                .ok_or("prompt")?
                .split_whitespace()
                .next()
                .ok_or("number")?
                .strip_prefix('#')
                .ok_or("bad number")?
                .parse::<usize>()?;
            let (action, objective) = if s.contains(" IS CONFUSED!") && !s.contains("SNAPPED OUT") {
                (
                    "move4",
                    "Spend Psych Up PP without raising an already confused opponent's Special Attack again.",
                )
            } else {
                (
                    "move1",
                    "Use confusion as the only available way to deal damage after Needle Arm ran out.",
                )
            };
            s = exchange(&path, &format!("{number}\t{action}\t{objective}"))?;
            continue;
        }
        let Some((n, act, pp)) = forced(&s) else {
            break;
        };
        if let Some((last, slot, left)) = previous
            && (n != last + 1 || slot != act.as_bytes()[4] || pp >= left)
        {
            break;
        }
        previous = Some((n, act.as_bytes()[4], pp));
        s = exchange(
            &path,
            &format!(
                "{n}\t{act}\tOnly legal trainer move; spend its PP to progress toward Struggle rather than abandon the fight."
            ),
        )?;
    }
    println!("{s}");
    Ok(())
}
#[test]
fn blocked_hold_never_replies_after_a_turn_or_a_menu_change() {
    let p = "#37 frame 60408\nGOLDEEN CAN'T USE TAUNT AFTER THE TAUNT!\nbattle trainer wins=1 map=1000 | GOLDEEN L8 HP 14/30 HUGE POWER effective\nvs BULBASAUR L9 bar 37/48 public types\n1: TAUNT power=0 acc=100 PP 11 status\n2: DOUBLESLAP power=15 unavailable\n3: LICK power=20 unavailable\n4: BONEMERANG power=50 unavailable\nlegal: move1\n";
    assert_eq!(locked_rejection(p).unwrap().0, 37);
    for s in [
        p.replace("legal: move1", "legal: move1 move3"),
        p.replace("14/30", "13/30"),
        p.replace("GOLDEEN CAN'T", "FOE GOLDEEN CAN'T"),
        p.replace("1: TAUNT power=0", "1: TAUNT power=10"),
        format!("FOE BULBASAUR USED TAUNT!\n{p}"),
    ] {
        assert!(locked_rejection(&s).is_none());
    }
}
#[test]
fn singleton_only() {
    let s = "#59 frame 25545\nbattle lab wins=0\n2: AGILITY power=0 PP 27 status\nlegal: move2\n";
    assert_eq!(forced(s), Some((59, "move2", 27)));
    for bad in [
        s.replace("legal: move2", "legal: move2 move1"),
        s.replace("battle lab", "wild"),
        s.replace("27", "0"),
        s.replace("status", "unavailable"),
    ] {
        assert!(forced(&bad).is_none());
    }
}
