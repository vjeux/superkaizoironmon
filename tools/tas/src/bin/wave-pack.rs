//! Archive ONLY the checked records for an assigned partition. No cartridge,
//! executable, preset, screenshot, profile or state. For private transfer to
//! the ledger keeper. Only print names from a closed allowlist to tar.
use std::{
    env, fs,
    io::{BufWriter, Write},
    path::Path,
};
type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;
fn main() -> Result<()> {
    let a = env::args().skip(1).collect::<Vec<_>>();
    let [first, count, part, parts] = a.as_slice() else {
        return Err("FIRST COUNT PART PARTS".into());
    };
    let (f, n, p, k) = (
        first.parse::<usize>()?,
        count.parse::<usize>()?,
        part.parse::<usize>()?,
        parts.parse::<usize>()?,
    );
    if k > 3 || p >= k || n > 20000 || n == 0 || f < 259 {
        return Err("invalid stripe".into());
    }
    let list = format!("wave-{f}-{p}.ordered");
    let rows = fs::read_to_string(&list)?;
    let mut rows = rows.lines();
    let mut names = vec![list, format!("wave-{f}-{p}.receipts")];
    let mut total = 0;
    for i in (f + p..f + n).step_by(k) {
        let d = format!("coached{i:02}");
        let row = rows.next().ok_or("incomplete shard")?;
        let (num, rest) = row.split_once('\t').ok_or("malformed receipt")?;
        if num != i.to_string() {
            return Err("out of order".into());
        }
        let path = Path::new(&d);
        let end = fs::read_to_string(path.join("000001.result"))?;
        let count = end
            .strip_prefix("frames=")
            .and_then(|s| s.split_once(' '))
            .ok_or("terminal")?
            .0
            .parse::<usize>()?;
        let check = fs::read_to_string(path.join("reference.check"))?;
        if !check
            .lines()
            .last()
            .is_some_and(|s| s.starts_with(&format!("end {count} ")))
            || check != fs::read_to_string(path.join("native.check"))?
        {
            return Err(format!("{i} missing replay").into());
        }
        names.push(format!("{d}.tsv"));
        for name in [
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
            "review-input.txt",
            "wave-sign.txt",
            "wave-review.tsv",
        ] {
            let q = path.join(name);
            if matches!(rest, "REVIEW" | "ERROR")
                && matches!(
                    name,
                    "review-input.txt" | "wave-review.tsv" | "wave-sign.txt"
                )
                && !q.exists()
            {
                continue;
            }
            if !q.symlink_metadata()?.is_file() {
                return Err("refuse symbolic or special file".into());
            }
            names.push(format!("{d}/{name}"));
        }
        total += 1;
    }
    if rows.next().is_some() {
        return Err("extra game".into());
    }
    let out = fs::File::create_new(format!("wave-{f}-{p}.transfer"))?;
    let mut file = BufWriter::new(out);
    for name in names {
        if !fs::symlink_metadata(&name)?.is_file() {
            return Err("not a regular file".into());
        }
        writeln!(file, "{name}")?;
    }
    file.flush()?;
    file.get_ref().sync_all()?;
    println!("{total} verified, ordered receipts");
    Ok(())
}
