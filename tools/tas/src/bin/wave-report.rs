//! Inspect only public controller prompts, completion and review receipts.
//! Does not inspect inputs, games, journals, live manifests or RAM.
use std::{
    collections::BTreeMap,
    env, fs,
    io::{Read, Write},
    net::Shutdown,
    os::unix::net::UnixStream,
    path::Path,
    time::Duration,
};
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let prompts = env::args().any(|arg| arg == "--prompts");
    let args: Vec<usize> = env::args()
        .skip(1)
        .filter(|s| s != "--prompts")
        .map(|s| s.parse())
        .collect::<Result<_, _>>()?;
    let [first, count, part, parts] = args[..] else {
        return Err("FIRST COUNT PART PARTS".into());
    };
    let s = fs::read_to_string(format!("wave-{first}-{part}.receipts"))?;
    let mut table = BTreeMap::new();
    let mut unresolved = 0;
    let mut hist = [0; 6];
    for row in s.lines() {
        let (k, v) = row.split_once('\t').ok_or("truncated receipt")?;
        let n = k.parse::<usize>()?;
        if !(first..first + count).contains(&n)
            || (n - first) % parts != part
            || table.insert(n, v).is_some()
        {
            return Err("misplaced or duplicate receipt".into());
        }
    }
    for n in (first + part..first + count).step_by(parts) {
        let d = format!("coached{n:02}");
        let p = Path::new(&d);
        if let Some(row) = table.get(&n) {
            if prompts {
                continue;
            }
            if matches!(*row, "ERROR" | "REVIEW") {
                let result = fs::read_to_string(p.join("000001.result"))
                    .unwrap_or_else(|_| "no receipt".into());
                println!("{n} {row} {result}");
                unresolved += 1;
            } else {
                let won = row.split_once('\t').ok_or("wins")?.0.parse::<usize>()?;
                for (j, gate) in [1, 2, 3, 6, 8, 9].into_iter().enumerate() {
                    hist[j] += usize::from(won >= gate);
                }
                if won >= 9 {
                    println!("{n} {won} wins");
                }
            }
        } else if p.join("turn.sock").exists() {
            let mut stream = UnixStream::connect(p.join("turn.sock"))?;
            stream.set_read_timeout(Some(Duration::from_millis(500)))?;
            stream.write_all(b"show")?;
            stream.shutdown(Shutdown::Write)?;
            let mut msg = String::new();
            if stream.read_to_string(&mut msg).is_ok() && msg.starts_with('#') {
                println!(
                    "{n} {}",
                    msg.lines()
                        .filter(|l| l.starts_with('#')
                            || l.starts_with("battle ")
                            || l.starts_with("legal: ")
                            || l.starts_with("vs ")
                            || l.as_bytes().get(1) == Some(&b':'))
                        .collect::<Vec<_>>()
                        .join(" | ")
                );
            } else if !prompts {
                println!("{n} in play");
            }
        } else if !prompts {
            println!("{n} {}", if p.exists() { "started" } else { "not started" });
        }
    }
    if prompts {
        println!(
            "{} of {} jobs without terminal receipts",
            count.div_ceil(parts) - table.len(),
            count.div_ceil(parts)
        );
        return Ok(());
    }
    println!(
        "{} recorded, {} exceptions, >=[1,2,3,6,8,9] wins (ordinary receipts): {hist:?}",
        table.len(),
        unresolved
    );
    Ok(())
}
