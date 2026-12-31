//! Timing and equivalence for the exact same controller tape from power-on.
//! No decisions, future peeks or emulator restores in this path.
use crate::{Result, new_file, start, tape};
use std::{fmt::Write, fs, time::Instant};
pub fn run(so: &str, game: &str, route: &str, out: &str, n: &str, stride: &str) -> Result<()> {
    let keys = tape::expand(&fs::read_to_string(route)?)?;
    let limit = if n == "all" { keys.len() } else { n.parse()? };
    let stride = stride.parse::<usize>()?;
    if limit == 0 || limit > keys.len() {
        return Err("invalid frame count".into());
    }
    let (mut c, _) = start(so, game)?;
    c.forward_only();
    let mut log = String::new();
    let mut buttons = 0;
    let mut menu = false;
    let t = Instant::now();
    for (i, &k) in keys[..limit].iter().enumerate() {
        c.frame(k);
        if stride != 0 {
            if (i + 1) % stride == 0 {
                writeln!(log, "{} {}", i + 1, c.fingerprint())?;
            }
            let choosing = c.read(0x30030f4, 4)? == 0x8011115
                && c.read(0x2023bc8, 1)? & 1 != 0
                && matches!(
                    c.read(0x3004fe0, 4)?,
                    0x802ea25 | 0x80e799d | 0x802e44d | 0x80e7651
                );
            if choosing && !menu {
                buttons += 1;
                let bar = c.hud()?;
                writeln!(log, "menu {} {bar}", i + 1)?;
            }
            menu = choosing;
        }
    }
    let elapsed = t.elapsed().as_secs_f64();
    let end = c.fingerprint();
    writeln!(log, "end {limit} {end}")?;
    if out != "-" {
        new_file(out, log.as_bytes())?
    }
    println!(
        "frames={limit} time={elapsed:.6}s fps={:.1} ns/frame={:.1} menus={buttons} end={end}",
        limit as f64 / elapsed,
        elapsed * 1e9 / limit as f64
    );
    Ok(())
}
