//! Cartridge-free release checks. Compare the masks and checkpoints directly;
//! only the emulator-based `prove` command can establish what these inputs do.
use crate::{BUTTONS, CART, END, movie, tape};
use std::{collections::BTreeSet, fs, path::Path};

fn file(name: &str) -> String {
    fs::read_to_string(
        Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../routes")
            .join(name),
    )
    .unwrap()
}

fn stream(name: &str) -> Vec<u16> {
    tape::expand(&file(&format!("{name}.route"))).unwrap()
}

#[test]
fn canonical_buttons_and_prefixes() {
    let keys = stream("26281796");
    assert_eq!(keys.len(), END);
    assert_eq!(tape::hash(&keys), BUTTONS);
    for name in [
        "parcel", "brock", "misty", "anne", "surge", "lavender", "erika", "flute", "safari",
        "pivot",
    ] {
        let prefix = stream(name);
        assert!(keys.starts_with(&prefix), "{name} not a prefix");
    }
    assert_eq!(keys[58289], 0);
    assert_eq!(keys[58290], movie::key("A").unwrap());
    assert_eq!(keys[484921], movie::key("A").unwrap());
    assert_eq!(keys[875084], movie::key("A").unwrap());
}

#[test]
fn witnesses_describe_the_same_run() {
    let keys = stream("26281796");
    let core = "8603e0c957d126e710aa43618e8f79dc678b1e4145a2c20efdf36ec63918dc95";
    let text = file("26281796.movie");
    let mut rows = text.lines();
    assert_eq!(rows.next().unwrap(), format!("SKIM1 {CART} {core}"));
    let mut pos = 0;
    let mut checked = 0;
    let mut marks = String::new();
    for line in rows {
        let (n, k) = line.split_once(' ').unwrap();
        if n == "@" {
            let (at, hash) = k.split_once(' ').unwrap();
            assert_eq!(at.parse::<usize>().unwrap(), pos);
            assert_eq!(pos, (checked + 600).min(END));
            assert!(
                pos > checked && hash.len() == 64 && hash.bytes().all(|c| c.is_ascii_hexdigit())
            );
            checked = pos;
            marks.push_str(line);
            marks.push('\n');
        } else {
            let count = n.parse::<usize>().unwrap();
            let mask = movie::key(k).unwrap();
            assert!((1..=600).contains(&count));
            assert!(
                keys[pos..pos + count].iter().all(|&key| key == mask),
                "movie differs near {pos}"
            );
            pos += count;
        }
    }
    assert_eq!(pos, END);
    assert_eq!(checked, END);
    assert_eq!(marks, file("26281796.checks"));
    let events = file("26281796.tsv");
    let digest = marks.split_whitespace().last().unwrap();
    assert!(events.contains(&format!("WRAM={digest}\n")));
    assert!(events.contains("\tsafari-entry\tparty=1\n"));
    assert!(events.contains("\tsafari-capture\tWest\tL41 Speed=136 SpA=159\n"));
    assert!(events.contains("\twin\t439\tL73 HP 30/139\n"));
    assert!(events.contains("\tgame-clear\t1\n"));
    let turns = file("26281796.turns.tsv");
    let selections: Vec<_> = events
        .lines()
        .filter(|l| l.contains("\tmove\t"))
        .map(|l| l.split('\t').next().unwrap())
        .collect();
    let frames: Vec<_> = turns
        .lines()
        .skip(1)
        .map(|l| l.split('\t').next().unwrap())
        .collect();
    assert_eq!(frames, selections);
    assert_eq!(frames.len(), 531);
    let mut trainers = BTreeSet::new();
    for row in events.lines().filter(|l| l.contains("\twin\t")) {
        assert!(trainers.insert(row.split('\t').nth(2).unwrap()));
    }
    assert_eq!(trainers.len(), 172);
}

#[test]
fn league_budget_and_champion_tactics() {
    let turns = file("26281796.turns.tsv");
    let rows: Vec<_> = turns
        .lines()
        .skip(1)
        .map(|s| s.split('\t').collect::<Vec<_>>())
        .collect();
    assert!(rows.iter().all(|r| r.len() == 15));
    assert_eq!(rows.iter().filter(|r| r[14] == "1").count(), 119);
    let mut pp = [5, 15, 15, 5];
    let mut attacks = [0; 5];
    let mut crits = [0; 5];
    for r in rows {
        let Some(i) = ["410", "411", "412", "413", "439"]
            .iter()
            .position(|id| *id == r[1])
        else {
            continue;
        };
        assert_eq!(r[2], "CRAWDAUNT");
        let slot = ["WATER SPOUT", "CRUNCH", "FLAMETHROWER", "HYDRO PUMP"]
            .iter()
            .position(|m| *m == r[9])
            .unwrap();
        assert_eq!(r[10].parse::<i32>().unwrap(), pp[slot]);
        assert!(pp[slot] > 0);
        pp[slot] -= 1;
        attacks[i] += 1;
        crits[i] += i32::from(r[14] == "1");
        if r[0] == "877906" {
            assert_eq!((r[5], r[11], r[13]), ("SLOWBRO", "TRANSFORM", "134"));
        }
    }
    assert_eq!(pp, [0, 1, 5, 0]);
    assert_eq!(attacks, [7, 6, 6, 7, 8]);
    assert_eq!(crits, [2, 2, 1, 3, 4]);
}

#[test]
fn seed_search_shortlist() {
    let text = file("shortlist.tsv");
    let mut seen = BTreeSet::new();
    let mut last = None;
    let mut sweeps = 0;
    for (i, l) in text.lines().skip(1).enumerate() {
        let r: Vec<usize> = l.split('\t').map(|s| s.parse().unwrap()).collect();
        assert_eq!(r.len(), 10);
        assert_eq!(r[0], i + 1);
        if i == 0 {
            assert_eq!((r[2], r[3], r[6]), (26281796, 131, 327));
        }
        assert!(seen.insert(r[2]) && r[2] < 28_000_000);
        let rank = (r[1], r[2]);
        assert!(last.is_none_or(|x| x < rank));
        last = Some(rank);
        sweeps += usize::from(r[5] == 1 && r[8] == 30);
    }
    assert_eq!(seen.len(), 1760);
    assert_eq!(sweeps, 6);
}
