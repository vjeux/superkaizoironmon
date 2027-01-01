//! Private, one-way bank of completed records. No gameplay or launch path.
//! Stream immutable, verified files to a separate host while this stripe is
//! running. Never depend on a whole partition surviving until collection.
use std::{
    collections::BTreeSet,
    fs::{self, File},
    io::{self, Read, Write},
    path::Path,
    process::{Command, Stdio},
};
type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;
const REQUIRED: [&str; 10] = [
    "000001.start",
    "000001.log",
    "000001.route",
    "000001.result",
    "results.tsv",
    "draws.tsv",
    "decisions.txt",
    "committed.keys",
    "reference.check",
    "native.check",
];
const OPTIONAL: [&str; 3] = ["review-input.txt", "wave-sign.txt", "wave-review.tsv"];
fn verified(path: &Path, row: &str) -> Result<Vec<String>> {
    if !path.symlink_metadata()?.is_dir() {
        return Err("expected ordinary result directory".into());
    }
    let marker = path.with_extension("tsv");
    let mut files = vec![marker];
    for name in REQUIRED {
        files.push(path.join(name));
    }
    for name in OPTIONAL {
        let p = path.join(name);
        if row != "REVIEW" || p.try_exists()? {
            files.push(p);
        }
    }
    for p in &files {
        if !p.symlink_metadata()?.is_file() {
            return Err("not a regular receipt file".into());
        }
    }
    let end = fs::read_to_string(path.join("000001.result"))?;
    let frames = end
        .strip_prefix("frames=")
        .and_then(|s| s.split_once(' '))
        .ok_or("invalid end")?
        .0
        .parse::<usize>()?;
    let stock = fs::read_to_string(path.join("reference.check"))?;
    let fp = stock
        .lines()
        .last()
        .and_then(|l| l.strip_prefix(&format!("end {frames} ")))
        .ok_or("no final fingerprint")?;
    if fp.len() != 64
        || !fp.bytes().all(|c| c.is_ascii_hexdigit())
        || stock != fs::read_to_string(path.join("native.check"))?
    {
        return Err("unverified or inconsistent replay".into());
    }
    Ok(files.iter().map(|p| p.display().to_string()).collect())
}
fn batch(
    pending: &mut String,
    first: usize,
    part: usize,
    seen: &mut BTreeSet<usize>,
    mut emit: impl FnMut(usize, &str) -> Result<()>,
) -> Result<()> {
    let Some(end) = pending.rfind('\n') else {
        return Ok(());
    };
    for line in pending[..=end].lines() {
        let (id, row) = line.split_once('\t').ok_or("malformed event")?;
        let n: usize = id.parse()?;
        if !(first..first + 12288).contains(&n)
            || (n - first) % 3 != part
            || !seen.insert(n)
            || !(row == "REVIEW" || row.split('\t').count() == 8)
        {
            return Err("misplaced or failed receipt".into());
        }
        emit(n, row)?;
    }
    pending.drain(..=end);
    Ok(())
}
/// The output is a gzip tar stream, not a final wave archive. On disconnect
/// recheck each complete pair from the sink before using it. Only normal
/// wave collection can attest identity, coverage and order.
pub(super) fn stream(first: usize, part: usize) -> Result<()> {
    if part > 2 || first < 259 || first.checked_add(12288).is_none() {
        return Err("bad bank stripe".into());
    }
    let name = format!("wave-{first}-{part}.receipts");
    if !fs::symlink_metadata(&name)?.is_file() {
        return Err("non-file ledger".into());
    }
    let mut file = File::open(&name)?;
    let mut events = super::tail::watch(&file)?;
    let mut tar = Command::new("tar")
        .args([
            "-czf",
            "-",
            "--no-recursion",
            "--verbatim-files-from",
            "-T",
            "-",
        ])
        .stdin(Stdio::piped())
        .spawn()?;
    let mut tx = tar.stdin.take().ok_or("missing tar pipe")?;
    let mut seen = BTreeSet::new();
    let mut pending = String::new();
    let mut closed = false;
    let result = (|| -> Result<()> {
        loop {
            file.read_to_string(&mut pending)?;
            batch(&mut pending, first, part, &mut seen, |n, row| {
                let name = format!("coached{n}");
                for p in verified(Path::new(&name), row)? {
                    writeln!(tx, "{p}")?;
                }
                Ok(())
            })?;
            tx.flush()?;
            if seen.len() == 4096 && pending.is_empty() {
                writeln!(tx, "{name}")?;
                return Ok(());
            }
            if closed {
                return Err("premature receipt close".into());
            }
            let mut buf = [0; 16];
            events.read_exact(&mut buf)?;
            let flags = u32::from_ne_bytes(buf[4..8].try_into()?);
            if flags & !(2 | 8) != 0 || buf[12..] != [0; 4] {
                return Err("bank watch interrupted".into());
            }
            closed = flags & 8 != 0;
        }
    })();
    drop(tx);
    if !tar.wait()?.success() {
        return Err(io::Error::other("backup stream failed").into());
    }
    result?;
    eprintln!(
        "banked {} independent replay pairs from wave {first} stripe {part}",
        seen.len()
    );
    Ok(())
}
#[test]
fn only_closed_receipts_once() {
    let mut seen = BTreeSet::new();
    let mut ids = vec![];
    let mut pending = String::from("262151\tREVIEW\n262148\tREV");
    batch(&mut pending, 262147, 1, &mut seen, |n, _| {
        ids.push(n);
        Ok(())
    })
    .unwrap();
    assert_eq!(ids, [262151]);
    pending.push_str("IEW\n");
    batch(&mut pending, 262147, 1, &mut seen, |n, _| {
        ids.push(n);
        Ok(())
    })
    .unwrap();
    assert_eq!(ids, [262151, 262148]);
    for bad in [
        "262148\tREVIEW\n",
        "262149\tREVIEW\n",
        "262154\tERROR\n",
        "274436\tREVIEW\n",
    ] {
        assert!(batch(&mut bad.to_owned(), 262147, 1, &mut seen, |_, _| Ok(())).is_err());
    }
    for name in REQUIRED.iter().chain(OPTIONAL.iter()) {
        assert!(
            !name.ends_with(".gba")
                && !name.ends_with(".so")
                && !name.contains('/')
                && *name != "controller"
        );
    }
}
