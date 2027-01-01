//! Audit the surviving terminal stream. This command is offline only: it
//! never opens an emulator, starts a draw or writes a receipt. The sender
//! only begins a directory after both mirrors close, and the final mandatory
//! file in each directory is native.check. Never trust a torn last record.
use super::{Job, Path, Result, fs, hash, parse};
pub(super) const FIRST: usize = 311299;
pub(super) const SHA: &str = "47554e76587058a7b2d17b45dee23c5809f532c719cec87cd6709701b56abedb";
#[derive(Debug, PartialEq, Eq)]
pub(super) enum State {
    Absent,
    Fragment,
    Pair,
}
fn exists(p: &Path) -> Result<bool> {
    match fs::symlink_metadata(p) {
        Ok(m) if m.is_file() => Ok(true),
        Ok(_) => Err("special file in evidence bank".into()),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(false),
        Err(e) => Err(e.into()),
    }
}
pub(super) fn state(j: &Job) -> Result<State> {
    let name = format!("coached{}", j.n);
    let d = Path::new(&name);
    let marker = d.with_extension("tsv");
    let has_marker = exists(&marker)?;
    if !d.try_exists()? {
        return Ok(if has_marker {
            State::Fragment
        } else {
            State::Absent
        });
    }
    if !d.symlink_metadata()?.is_dir() || !has_marker {
        return Err(format!("{}: invalid bank directory", j.n).into());
    }
    if !exists(&d.join("native.check"))? {
        return Ok(State::Fragment);
    }
    for file in [
        "000001.start",
        "000001.log",
        "000001.route",
        "000001.result",
        "results.tsv",
        "draws.tsv",
        "decisions.txt",
        "committed.keys",
        "reference.check",
    ] {
        if !exists(&d.join(file))? {
            return Err(format!("{}: hole before native.check", j.n).into());
        }
    }
    let stock = fs::read_to_string(d.join("reference.check"))?;
    let native = fs::read(d.join("native.check"))?;
    if stock.as_bytes() != native {
        if stock.as_bytes().starts_with(&native) {
            return Ok(State::Fragment);
        }
        return Err(format!("{}: divergent replay bank", j.n).into());
    }
    let end = fs::read_to_string(d.join("000001.result"))?;
    let frames = end
        .strip_prefix("frames=")
        .and_then(|s| s.split_once(' '))
        .ok_or("invalid terminal")?
        .0
        .parse::<usize>()?;
    let fp = stock
        .lines()
        .last()
        .and_then(|s| s.strip_prefix(&format!("end {frames} ")))
        .ok_or("bad replay termination")?;
    if fp.len() != 64
        || !fp.bytes().all(|c| c.is_ascii_hexdigit())
        || fs::read_to_string(&marker)? != j.row
        || fs::read_to_string(d.join("draws.tsv"))? != j.row
        || fs::read_to_string(d.join("results.tsv"))? != format!("{}\t{end}\n", j.row.trim_end())
        || !fs::read_to_string(d.join("decisions.txt"))?.ends_with(&format!("ended: {end}\n"))
    {
        return Err(format!("{}: bad bank identity or terminal", j.n).into());
    }
    Ok(State::Pair)
}
/// A complete controller tape and stock replay but an interrupted copy of
/// the native check. Rebuild only the committed cartridge, using the pinned
/// adapter outside the game. No policy, emulator input or draw selection.
pub(crate) fn rebuild_fragment() -> Result<()> {
    let old = Path::new("coached318738");
    let row = fs::read_to_string(old.join("draws.tsv"))?;
    let manifest = "../../wave311299/committed.tsv";
    let input = fs::read_to_string(manifest)?;
    let job = parse(&input, FIRST, 2, 3)?
        .into_iter()
        .find(|j| j.n == 318738)
        .ok_or("not assigned")?;
    if hash(manifest)? != SHA
        || fs::read_to_string(manifest)? != input
        || row != job.row
        || row != fs::read_to_string("coached318738.tsv")?
        || state(&job)? != State::Fragment
    {
        return Err("wrong fragment".into());
    }
    for (file, h) in [
        (
            "coached318738/000001.route",
            "e9f089e9ccfb4cfa154588a6f5bc075edfb5465b09cae42707b840844ce53c7f",
        ),
        (
            "coached318738/000001.result",
            "93dc3f88bf84c5c486e71d1b5cddf524b3756f7803587aa47b7c36a88fb72405",
        ),
        (
            "coached318738/decisions.txt",
            "0f2190ba904c68495fa39d2cd53298622b4eacf1c0f8b0871e4f69d17f3f67e4",
        ),
        (
            "coached318738/committed.keys",
            "dc706394c1da162112abf3d44eb532db1a52d863bb9b97a7c6205df00af836da",
        ),
        (
            "coached318738/native.check",
            "488b4a536a79e1991189357f81789c74057cb3d6c2e7570822d4b9c4b16f2921",
        ),
        (
            "coached318738/reference.check",
            "8b83432b327c4d5f754372c113ec64c4ee5369d02a8147a68576ab579dd0105e",
        ),
        (
            "../../wave311299/skim",
            "9983b1e5ab6cd264f8512b03978dff23e83799fc20154ceec1aabb023d5c34f7",
        ),
    ] {
        if hash(file)? != h {
            return Err("changed evidence".into());
        }
    }
    let out = Path::new("../partial311299/recheck318738/adapter");
    let seed = row.split_whitespace().nth(1).ok_or("missing draw")?;
    let result = std::process::Command::new("../../wave311299/skim")
        .args([
            "roll",
            "../../zx",
            "../../skim-private/fair/stock.gba",
            seed,
        ])
        .arg(out)
        .output()?;
    if !result.status.success() {
        return Err("cartridge rebuild failed".into());
    }
    fs::remove_file(out.join("game.gba.log"))?;
    println!(
        "Recreated one cartridge for an immutable tape, no gameplay. Verify both cores before counting it."
    );
    Ok(())
}
pub(crate) const PAIRED: &str = "7995b478203105e3dd301c2fce5bafe93ee42cc452b4af961eb63362410d9d5b";
pub(crate) const FRAGMENT: usize = 318738;
pub(super) const RECHECK: &str = "../partial311299/recheck318738/native.check";
fn recovered_fragment() -> Result<()> {
    let stock = fs::read("coached318738/reference.check")?;
    let torn = fs::read("coached318738/native.check")?;
    if hash("coached318738/000001.route")?
        != "e9f089e9ccfb4cfa154588a6f5bc075edfb5465b09cae42707b840844ce53c7f"
        || hash("coached318738/reference.check")?
            != "8b83432b327c4d5f754372c113ec64c4ee5369d02a8147a68576ab579dd0105e"
        || hash("coached318738/native.check")?
            != "488b4a536a79e1991189357f81789c74057cb3d6c2e7570822d4b9c4b16f2921"
        || hash("coached318738/decisions.txt")?
            != "0f2190ba904c68495fa39d2cd53298622b4eacf1c0f8b0871e4f69d17f3f67e4"
        || hash("coached318738/committed.keys")?
            != "dc706394c1da162112abf3d44eb532db1a52d863bb9b97a7c6205df00af836da"
        || hash("../partial311299/recheck318738/adapter/game.gba")?
            != "c5adddb4b227f27c7d273f28bef25ab73b941d7971413a0e8fdc287e657d446c"
        || !stock.starts_with(&torn)
        || fs::read(RECHECK)? != stock
        || fs::read("../partial311299/recheck318738/reference.check")? != stock
    {
        return Err("cannot authenticate torn record".into());
    }
    Ok(())
}
/// No receipt is inferred or written: terminal stream provenance is distinct
/// from a worker sign-off. The exported review is always recomputed below.
pub(super) fn surviving(group: Vec<Job>) -> Result<Vec<(Job, String)>> {
    if group.len() != 4096
        || Path::new("wave-311299-2.ordered").try_exists()?
        || Path::new("wave-311299-2.receipts").try_exists()?
    {
        return Err("unexpected original partition".into());
    }
    let mut ids = String::new();
    let mut rows = Vec::with_capacity(4096);
    let mut torn = false;
    for j in group {
        let tag = match state(&j)? {
            State::Absent => "",
            State::Pair => {
                ids.push_str(&format!("{}\n", j.n));
                "BANKED"
            }
            State::Fragment if j.n == FRAGMENT => {
                recovered_fragment()?;
                torn = true;
                "BANKED"
            }
            State::Fragment => return Err("unexpected additional fragment".into()),
        };
        rows.push((j, tag.to_owned()));
    }
    if !torn || ids.lines().count() != 2855 || super::super::bank_ids_digest(&ids)? != PAIRED {
        return Err("surviving assignment set changed".into());
    }
    Ok(rows)
}
pub(crate) fn inventory(manifest: &str) -> Result<()> {
    let input = fs::read_to_string(manifest)?;
    if hash(manifest)? != SHA
        || input != fs::read_to_string(manifest)?
        || Path::new("wave-311299-2.ordered").try_exists()?
        || Path::new("wave-311299-2.receipts").try_exists()?
    {
        return Err("wrong manifest or original ledger available".into());
    }
    let mut paired = [0; 2];
    let mut missing = [0; 2];
    let mut fragments = vec![];
    let mut deep = vec![];
    let mut signed = 0;
    let mut ids = String::new();
    for j in parse(&input, FIRST, 2, 3)? {
        let n = j.n;
        let arm = (n - FIRST) % 2;
        match state(&j)? {
            State::Absent => missing[arm] += 1,
            State::Fragment => {
                missing[arm] += 1;
                fragments.push(n);
            }
            State::Pair => {
                paired[arm] += 1;
                ids.push_str(&format!("{n}\n"));
                signed += usize::from(exists(Path::new(&format!("coached{n}/wave-sign.txt")))?);
                let end = fs::read_to_string(format!("coached{n}/000001.result"))?;
                let wins = end
                    .split_once(" wins=")
                    .and_then(|(_, s)| s.split_once(' '))
                    .ok_or("missing win count")?
                    .0
                    .parse::<usize>()?;
                if wins >= 45 {
                    deep.push((n, wins));
                }
            }
        }
    }
    println!(
        "bank inventory only; pairs by arm {paired:?}, absent or torn by arm {missing:?}; partial IDs {fragments:?}; sign files {signed}; 45+ wins {deep:?}"
    );
    println!(
        "paired IDs, ordered decimal LF: {}",
        super::super::bank_ids_digest(&ids)?
    );
    Ok(())
}
