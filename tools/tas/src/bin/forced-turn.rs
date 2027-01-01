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
fn main() -> Result<()> {
    let path = std::path::PathBuf::from(env::args().nth(1).ok_or("need prompt directory")?)
        .join("turn.sock");
    let mut s = exchange(&path, "show")?;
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
