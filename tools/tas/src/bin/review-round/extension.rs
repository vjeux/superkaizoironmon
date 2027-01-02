//! An extension lives next to the original hold, never in place of it. This
//! utility runs after the appended controller and both replay processes exit.
//! It cannot send input or start an emulator.
use super::{Result, classify, decision, exe, reflect};
use std::{fs, path::Path, process::Command};

fn checked(dir: &Path, dest: &Path) -> Result<(usize, usize, String, String)> {
    let end = fs::read_to_string(dir.join("000001.result"))?;
    let (frames, rest) = end
        .strip_prefix("frames=")
        .and_then(|x| x.split_once(" wins="))
        .ok_or("frame count")?;
    let frames = frames.parse::<usize>()?;
    let wins = rest
        .split_once(" status=")
        .ok_or("outcome")?
        .0
        .parse::<usize>()?;
    let pair = fs::read_to_string(dir.join("reference.check"))?;
    let fingerprint = pair
        .lines()
        .last()
        .and_then(|s| s.strip_prefix(&format!("end {frames} ")))
        .ok_or("replay endpoint")?;
    if fingerprint.len() != 64
        || !fingerprint.bytes().all(|x| x.is_ascii_hexdigit())
        || pair != fs::read_to_string(dir.join("native.check"))?
    {
        return Err("extension replay mismatch".into());
    }
    let row = fs::read_to_string(dir.join("draws.tsv"))?;
    if fs::read_to_string(dir.join("results.tsv"))? != format!("{}\t{end}\n", row.trim_end())
        || !fs::read_to_string(dir.join("decisions.txt"))?.ends_with(&format!("ended: {end}\n"))
    {
        return Err("extension identity".into());
    }
    if !Command::new(exe("coach-log")?)
        .arg(dir)
        .arg(dest)
        .status()?
        .success()
    {
        return Err("extension input audit failed".into());
    }
    Ok((frames, wins, fingerprint.to_owned(), end))
}

fn verify_prefix(
    before: &str,
    after: &str,
    old_check: &str,
    new_check: &str,
    old_masks: &[u8],
    new_masks: &[u8],
) -> Result<()> {
    // The final 'end' hash is separate from the periodic stream. The
    // continuation checks it at the exact handoff frame before any action.
    let (body, _) = before.rsplit_once("ended: ").ok_or("old status")?;
    let (records, _) = old_check.rsplit_once("end ").ok_or("old fingerprint")?;
    if body.is_empty()
        || records.is_empty()
        || old_masks.is_empty()
        || !after.starts_with(body)
        || !new_check.starts_with(records)
        || !new_masks.starts_with(old_masks)
    {
        return Err("earlier commitments or verification changed".into());
    }
    Ok(())
}

pub(super) fn export(n: usize, dest: &str) -> Result<()> {
    let (old, new, expected, fp_start, choices) = match n {
        34786 => (
            Path::new("coached34786"),
            Path::new("extended34786"),
            "frames=299082 wins=42 status=helper: five starter balls spent",
            "833fe61591fe6d5d685b8e2ad6c20a4e4d1d0cd9bc0fa875411d6ad28ae305c4",
            169,
        ),
        57093 => (
            Path::new("coached57093"),
            Path::new("extended57093"),
            "frames=234788 wins=34 status=v51,4: unexpected Route 25 recovery path",
            "c59d7c74aca0ad21585df146f269c1195a3dbceda34ddae9f9cf8a64ccebea04",
            149,
        ),
        84548 => (
            Path::new("coached84548"),
            Path::new("extended84548"),
            "frames=268775 wins=28 status=done: no permitted actions: battle trainer wins=28 map=7005 | HYPNO L33 HP 35/114 COMPOUNDEYES",
            "74f38dc2b08dbb2e87491dde293b4201a2d709a2baafc82a95e96a35e9edf048",
            184,
        ),
        100286 => (
            Path::new("coached100286"),
            Path::new("extended100286"),
            "frames=320055 wins=45 status=helper: field partner ball budget spent",
            "3326f3b830d0636c14b32e58cd9db4d9aeb628291ebc2923a02e3fa0759698ce",
            193,
        ),
        141709 => (
            Path::new("coached141709"),
            Path::new("extended141709"),
            "frames=449480 wins=74 status=t5,4: no path from (5, 6) to t(5, 4), tile (0, 3, 0)",
            "3e974329d078975e29ad8dedd6f90f262a9aa177c22efb9030dc6e9720ec4729",
            288,
        ),
        161241 => (
            Path::new("coached161241"),
            Path::new("extended161241"),
            "frames=65952 wins=1 status=t47,45: too many turns",
            "ab74f6761d0a73c69675564dceecf6271f9cc87cfca462c04bdc04ebd44192e8",
            344,
        ),
        254897 => (
            Path::new("coached254897"),
            Path::new("extended254897"),
            "frames=149451 wins=16 status=t40,11: failed to face target",
            "3f7c3658b0dcbf1dea29c7ffe39c37c1451bc5e407624cdcc9de14d0db10c0e1",
            80,
        ),
        424916 => (
            Path::new("coached424916"),
            Path::new("extended424916"),
            "frames=178679 wins=18 status=v5,6: confirmed wild escape lock: review remaining legal resources",
            "d4d233642c17824a5df1dc741ca7caa565bb0ebc2b0f57fea05259a3b89cf80f",
            85,
        ),
        453671 => (
            Path::new("coached453671"),
            Path::new("extended453671"),
            "frames=209198 wins=18 status=v22,18: confirmed wild escape lock: review remaining legal resources",
            "bacd7eddac99fb65ed215945e7558eb6846e390cf14af364165984868cc26a89",
            93,
        ),
        471607 => (
            Path::new("coached471607"),
            Path::new("extended471607"),
            "frames=179882 wins=17 status=v5,6: field timeout, callback 8011115",
            "81bffa2f0eb3f912c20827a86314ad09015ecb70b51d644efcf50dee1a0ad7de",
            95,
        ),
        _ => return Err("unsupported extension".into()),
    };
    let out = Path::new(dest);
    let stage = out.with_extension("part");
    if out.exists() {
        return Err("extension already exists".into());
    }
    fs::create_dir(&stage)?;
    for name in ["draws.tsv", "000001.start"] {
        if fs::read(old.join(name))? != fs::read(new.join(name))? {
            return Err("draw changed".into());
        }
    }
    let oldtxt = stage.join("prefix.txt");
    let newtxt = stage.join(format!("{n}.txt"));
    let (initial, wins0, fp0, stop) = checked(old, &oldtxt)?;
    let (frames, wins, fp, end) = checked(new, &newtxt)?;
    let stop_matches = if n == 84548 {
        stop.starts_with(expected)
            && stop.contains("\nvs SEADRA L27 bar 10/48 ")
            && stop.contains("\n4: STOMP power=65 ")
    } else {
        stop == expected
    };
    if !stop_matches || fp0 != fp_start || frames <= initial || wins < wins0 {
        return Err("not the expected field extension".into());
    }
    let public = fs::read_to_string(&newtxt)?;
    let original = fs::read_to_string(&oldtxt)?;
    verify_prefix(
        &original,
        &public,
        &fs::read_to_string(old.join("reference.check"))?,
        &fs::read_to_string(new.join("reference.check"))?,
        &fs::read(old.join("committed.keys"))?,
        &fs::read(new.join("committed.keys"))?,
    )?;
    let prefix = stage.join("prefix.route");
    if !Command::new(exe("skim")?)
        .arg("join")
        .arg(&prefix)
        .arg(format!("extended{n}/000001.route:0:{initial}"))
        .status()?
        .success()
        || fs::read(&prefix)? != fs::read(old.join("000001.route"))?
    {
        return Err("expanded tape prefix does not match".into());
    }
    let r = decision::review(&public)?;
    let r0 = decision::review(&original)?;
    if r0.choices != choices
        || r.choices <= r0.choices
        || !r.rows.starts_with(&r0.rows)
        || reflect::validate(&public, &r.rows)? != r.choices
    {
        return Err("prior what-if changed or no extension".into());
    }
    fs::remove_file(prefix)?;
    fs::remove_file(oldtxt)?;
    fs::copy(new.join("000001.route"), stage.join(format!("{n}.route")))?;
    fs::write(stage.join(format!("{n}.tsv")), r.rows)?;
    let state = if classify(&end).is_ok() {
        "faint"
    } else {
        "hold"
    };
    let row = format!(
        "{n}\t{initial}\t{frames}\t{wins}\t{}\t{}\t{state}\t{fp0}\t{fp}\n",
        r0.choices, r.choices
    );
    fs::write(
        stage.join("index.tsv"),
        format!(
            "game\told_frames\tframes\twins\told_decisions\tdecisions\tstate\told_fingerprint\tlast_fingerprint\n{row}"
        ),
    )?;
    fs::rename(stage, out)?;
    print!("{row}");
    Ok(())
}
#[test]
fn reject_a_changed_history() {
    let old = "decision\nended: hold\n";
    let valid = |journal: &str, check: &str, mask: &[u8]| {
        verify_prefix(
            old,
            journal,
            "120 hash\nend 123 digest\n",
            check,
            b"AB",
            mask,
        )
        .is_ok()
    };
    assert!(valid(
        "decision\nmore",
        "120 hash\nend 130 digest\n",
        b"ABC"
    ));
    assert!(!valid("revised\nmore", "120 hash\n", b"ABC"));
    assert!(!valid("decision\nmore", "120 hash\n", b"AXC"));
    assert!(!valid("decision\nmore", "120 other\n", b"ABC"));
}
