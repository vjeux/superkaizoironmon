//! Plan a seed without emulation. No favorable damage rolls are assumed.
#[path = "../rom.rs"]
#[allow(dead_code)]
mod rom;
#[path = "../scout.rs"]
#[allow(dead_code)]
mod scout;
use rom::{Chart, Foe, Move, Rom, Species};
use scout::Actor;
use std::{
    collections::{BTreeMap, BTreeSet},
    env,
    fmt::Write,
    fs,
};
type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;
fn safe(m: &Move) -> bool {
    m.usable()
        && !matches!(
            m.id,
            36 | 38 | 66 | 99 | 117 | 195 | 251 | 255 | 265 | 276 | 303 | 311 | 344
        )
        && m.accuracy >= 80
        || m.id == 216
}
fn power(m: &Move, level: u32, age: u32) -> Move {
    let mut m = m.clone();
    m.power = match m.id {
        216 => {
            if age > 10 {
                90
            } else {
                36
            }
        }
        284 | 323 => 110,
        222 => 68,
        206 => 0,
        67 => 60,
        2 | 3 | 4 | 31 | 42 | 131 | 140 | 154 | 198 | 292 | 331 | 333 | 350 => {
            m.power.saturating_mul(2)
        }
        _ => m.power,
    };
    if level < 10 && m.id == 216 {
        m.power = 28
    }
    m
}
fn actor(s: &Species, l: u32, age: u32, badges: u8, ab: u8) -> Actor {
    let mut a = Actor::new(s, l, 15 + (age / 2).min(20), ab);
    for ix in 1..6 {
        if badges >= [0, 1, 5, 3, 7, 7][ix] {
            a.stats[ix] = a.stats[ix] * 11 / 10
        }
    }
    a
}
fn moveset(r: &Rom, s: &Species, start: u32, l: u32, badges: usize) -> Vec<Move> {
    r.pool(s.id, start, l, badges)
        .unwrap()
        .into_iter()
        .filter(safe)
        .map(|x| power(&x, l, l - start))
        .collect()
}
fn eval(a: Actor, m: &Move, e: &Actor, f: &Foe, chart: &Chart) -> (u32, u32) {
    let dmg = a.hit(m, e, chart, false);
    let hp = e.stats[0];
    if dmg == 0 {
        return (100000, 99);
    }
    let turns = hp.div_ceil(dmg);
    let fast = (a.stats[3] * 100 > e.stats[3] * 103 && m.priority >= 0) || m.priority > 0;
    let extras = if m.accuracy == 0 {
        0
    } else {
        100 - u32::from(m.accuracy)
    };
    let wait = 100 * (turns - u32::from(fast)) + extras * turns;
    let mut worst = 0;
    let mut status = 0;
    let mut danger = 0;
    let mut prio = 0;
    for reply in &f.moves {
        let can = reply.power > 1;
        let dam = if can {
            e.hit(reply, &a, chart, false) * 110 / a.stats[0].max(1)
        } else {
            0
        };
        worst = worst.max(dam);
        if reply.priority > 0 && reply.priority > m.priority {
            prio = prio.max(dam)
        }
        if matches!(reply.id, 12 | 32 | 90 | 329) && a.level <= f.level && a.ability != 5 {
            danger += 200
        }
        if matches!(reply.id, 68 | 243 | 194 | 195 | 153 | 120 | 283) {
            danger += 130
        }
        if matches!(
            reply.id,
            47 | 48 | 77
                ..=79
                    | 86
                    | 92
                    | 95
                    | 109
                    | 137
                    | 142
                    | 147
                    | 186
                    | 207
                    | 227
                    | 244
                    | 260
                    | 261
                    | 281
                    | 320
                    | 342
        ) {
            status += 42
        }
    }
    let contact = if m.contact {
        match e.ability {
            9 | 27 | 38 | 49 | 56 => 55,
            24 => 12,
            _ => 0,
        }
    } else {
        0
    };
    let risk = 5 * turns
        + (wait * (13 + worst + status + danger + worst.saturating_sub(70) * 2)) / 100
        + prio
        + contact * turns
        + extras
        + if dmg * 10 < hp * 11 { 4 } else { 0 };
    (risk, turns * if e.ability == 46 { 2 } else { 1 })
}
fn best(a: Actor, moves: &[Move], foes: &[Foe], chart: &Chart) -> (u32, String) {
    if moves.is_empty() {
        return (999999, "none".into());
    }
    let rows: Vec<Vec<_>> = foes
        .iter()
        .map(|f| {
            let e = Actor::new(&f.species, f.level, f.iv, f.species.abilities[0]);
            moves.iter().map(|m| eval(a, m, &e, f, chart)).collect()
        })
        .collect();
    let mut min = 999999;
    let mut names = String::new();
    let size = moves.len();
    if size > 20 {
        return (min, names);
    }
    for mask in 1..(1u32 << size) {
        if mask.count_ones() != size.min(4) as u32 {
            continue;
        }
        let mut score = 0;
        let mut pp = [0; 20];
        for row in &rows {
            let (cost, j) = row
                .iter()
                .enumerate()
                .filter(|(i, _)| mask >> i & 1 != 0)
                .map(|(i, (risk, n))| {
                    (
                        *risk
                            + if pp[i] + n > moves[i].pp as u32 {
                                45
                            } else {
                                0
                            },
                        i,
                    )
                })
                .min()
                .unwrap();
            score += cost;
            pp[j] += row[j].1;
            if score >= min {
                break;
            }
        }
        if score < min {
            min = score;
            names = moves
                .iter()
                .enumerate()
                .filter(|(i, _)| mask >> i & 1 != 0)
                .map(|(i, m)| {
                    format!(
                        "{}{}:{}/{}",
                        m.name,
                        m.tm.map(|t| format!("[TM{t}]")).unwrap_or_default(),
                        pp[i],
                        m.pp
                    )
                })
                .collect::<Vec<_>>()
                .join("/")
        }
    }
    (min, names)
}
fn teams(r: &Rom, ids: &[usize]) -> Result<Vec<Foe>> {
    let mut foes = Vec::new();
    for &id in ids {
        foes.extend(r.team(id)?);
    }
    Ok(foes)
}
fn roster() -> Vec<(usize, u32, bool)> {
    let mut trainers = BTreeMap::new();
    let mut ids = Vec::new();
    for row in include_str!("../../../../routes/26281796.turns.tsv")
        .lines()
        .skip(1)
    {
        let cols: Vec<_> = row.split('\t').collect();
        if let Ok(t) = cols[1].parse::<usize>()
            && trainers.insert(t, ()).is_none()
        {
            ids.push((t, cols[3].parse().unwrap(), cols[2] == "LAPRAS"))
        }
    }
    ids
}
fn broad(
    r: &Rom,
    s: &Species,
    arrival: u32,
    ab: u8,
    early: bool,
    roster: &[(usize, u32, bool)],
    detail: bool,
) -> Result<u32> {
    let mut scores = vec![];
    let mut badges = if early { 0 } else { 4 };
    let mut total = 0;
    for &(id, l, pre) in roster {
        if early != pre || rom::LEAGUE.contains(&id) {
            continue;
        }
        let l = if early { l } else { (l + 3).max(arrival) };
        let a = actor(s, l, l - arrival, badges, ab);
        let m = moveset(r, s, arrival, l, if early { 0 } else { badges as usize });
        let team = r.team(id)?;
        let (risk, mv) = best(a, &m, &team, &r.chart);
        if rom::GYMS.contains(&id) {
            badges += 1
        }
        let scale = if id == 327 {
            3
        } else if rom::GYMS.contains(&id) {
            2
        } else {
            1
        };
        scores.push((risk, id, l, mv));
        total += risk.min(10000) * scale;
    }
    if detail {
        scores.sort_by(|a, b| b.cmp(a));
        for (risk, id, l, m) in scores.into_iter().take(12) {
            println!("  trainer={id} L{l} risk={risk} {m}")
        }
    }
    Ok(total)
}
fn plan(path: &str, roster: &[(usize, u32, bool)], detail: bool) -> Result<Vec<(u32, String)>> {
    let data = fs::read(path)?;
    let r = Rom::open(&data)?;
    let start = r.middle()?;
    let seed = std::path::Path::new(path)
        .parent()
        .unwrap()
        .file_name()
        .unwrap()
        .to_string_lossy();
    if start.choices().is_empty()
        || start.evolves
        || !start.eligible()
        || start
            .abilities
            .iter()
            .any(|x| matches!(x, 4 | 25 | 37 | 54 | 74 | 75))
    {
        return Ok(vec![]);
    }
    let ab = start.abilities[0];
    let opening = broad(&r, &start, 5, ab, true, roster, detail)?;
    let lab = best(
        actor(&start, 5, 0, 0, ab),
        &moveset(&r, &start, 5, 5, 0),
        &r.team(327)?,
        &r.chart,
    )
    .0;
    let league = teams(&r, &rom::LEAGUE)?;
    let mut seen = BTreeSet::new();
    let mut rows = vec![];
    for slot in r.safari(55)? {
        let s = r.species(slot.id)?;
        if !s.eligible()
            || s.evolves
            || s.id == start.id
            || s.choices().is_empty()
            || s.base[3] < 78
            || s.base[1].max(s.base[4]) < 80
            || !seen.insert((slot.id, slot.level))
        {
            continue;
        }
        for ab in s.choices() {
            let l = 80;
            let a = actor(&s, l, l - slot.level, 8, ab);
            let m = moveset(&r, &s, slot.level, l, 8);
            let (cost, plan) = best(a, &m, &league, &r.chart);
            if cost > 20000 {
                continue;
            }
            let late = broad(&r, &s, slot.level, ab, false, roster, false)?;
            let total = opening
                + late * 2
                + cost * 6
                + lab * 4
                + if s.abilities[1] != 0 && s.abilities[0] != s.abilities[1] {
                    150
                } else {
                    0
                };
            let summary = format!(
                "{seed}\t{}#{:?} {:?} {}\tlab={lab} early={opening} late={late} e4={cost}\t{}#{} L{} {}:{} {} {:?} {plan}",
                start.name,
                start.id,
                start.base,
                r.ability(start.abilities[0])?,
                s.name,
                s.id,
                slot.level,
                slot.map,
                slot.slot,
                r.ability(ab)?,
                s.base
            );
            rows.push((total, summary, s.id, slot.level, ab));
        }
    }
    rows.sort();
    if detail {
        for (score, info, id, level, ab) in rows.iter().take(3) {
            println!("{score} {info}");
            broad(&r, &r.species(*id)?, *level, *ab, false, roster, true)?;
        }
    }
    Ok(rows.into_iter().take(1).map(|(a, b, ..)| (a, b)).collect())
}
fn main() -> Result<()> {
    let args: Vec<_> = env::args().skip(1).collect();
    let route = roster();
    if args.len() == 1 {
        plan(&args[0], &route, true)?;
        return Ok(());
    }
    let mut files = vec![];
    for b in &args[1..] {
        for d in fs::read_dir(b)? {
            let p = d?.path().join("game.gba");
            if p.is_file() {
                files.push(p.to_str().unwrap().to_owned())
            }
        }
    }
    files.sort();
    let mut scores = Vec::new();
    std::thread::scope(|scope| {
        let mut jobs = vec![];
        for chunk in files.chunks(files.len().div_ceil(16)) {
            let route = &route;
            jobs.push(scope.spawn(move || {
                let mut out = vec![];
                for file in chunk {
                    out.extend(plan(file, route, false).unwrap())
                }
                out
            }))
        }
        for j in jobs {
            scores.extend(j.join().unwrap());
        }
    });
    scores.sort();
    let mut out = String::new();
    for (s, r) in &scores {
        writeln!(out, "{s}\t{r}")?
    }
    fs::write(&args[0], &out)?;
    println!("{} full cartridges, {} ranked", files.len(), scores.len());
    for row in out.lines().take(12) {
        println!("{row}")
    }
    Ok(())
}
