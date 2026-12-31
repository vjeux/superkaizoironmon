//! Run independent UI fixtures on the one disqualified cartridge only.
//! Keep the last public diagnostic of every case, and fail on any stop.
use std::{env, fs, path::Path, process::Command, thread};
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let a = env::args().skip(1).collect::<Vec<_>>();
    if a.len() < 4 {
        return Err("field-tests CLEAN ORIGINAL NEW_DIR STATE:CASE ...".into());
    }
    let root = Path::new(&a[2]);
    std::os::unix::fs::DirBuilderExt::mode(&mut fs::DirBuilder::new(), 0o700).create(root)?;
    let bin = env::current_exe()?.with_file_name("skim");
    let mut bad = 0;
    for chunk in a[3..].chunks(12) {
        let mut probes = vec![];
        for pair in chunk {
            let (start, test) = pair.split_once(':').ok_or("expected prefix:case")?;
            let mut cmd = Command::new(&bin);
            cmd.args(["field-test", &a[0], &a[1], start, test])
                .arg(root.join(format!("{test}.png")));
            probes.push((test, thread::spawn(move || cmd.output())));
        }
        for (test, p) in probes {
            let r = p.join().expect("probe thread")?;
            fs::write(root.join(format!("{test}.log")), &r.stdout)?;
            println!(
                "{test}: {} {}",
                String::from_utf8_lossy(&r.stdout)
                    .lines()
                    .last()
                    .unwrap_or("no result"),
                String::from_utf8_lossy(&r.stderr).trim()
            );
            if !r.status.success() {
                bad += 1
            }
        }
    }
    if bad != 0 {
        return Err(format!("{bad} failed, inspect individual logs").into());
    }
    Ok(())
}
