//! Timing and equivalence for the exact same controller tape from power-on.
//! No decisions, future peeks or emulator restores in this path.
#[cfg(all(target_os = "linux", target_env = "gnu"))]
mod host;
use crate::{Result, new_file, start, tape};
use std::{fmt::Write, fs, time::Instant};
/// Inspect only public bag/menu cursor transitions and the requested final
/// screen of a fixed tape. No game input generation or state restoration.
pub fn menus(game: &str, route: &str, from: usize, out: &str) -> Result<()> {
    let keys = tape::expand(&fs::read_to_string(route)?)?;
    if from >= keys.len() {
        return Err("past end".into());
    }
    let (mut c, _) = start("./core.so", game)?;
    c.forward_only();
    if std::path::Path::new(out).exists() {
        return Err("need a fresh private diagnostic directory".into());
    }
    use std::os::unix::fs::DirBuilderExt;
    fs::DirBuilder::new().mode(0o700).create(out)?;
    let mut last = None;
    let mut key = 0;
    for (i, &k) in keys.iter().enumerate() {
        c.frame(k);
        if i + 1 < from {
            continue;
        }
        let cb = c.read(0x30030f4, 4)?;
        let start = c.read(0x20370f4, 1)?;
        let bag = if cb == 0x8107f59 {
            let pocket = c.read(0x203ad02, 2)?;
            if pocket > 2 {
                return Err("unknown bag pocket".into());
            }
            Some((
                pocket,
                c.read(0x203ad04 + 2 * pocket, 2)?,
                c.read(0x203ad0a + 2 * pocket, 2)?,
            ))
        } else {
            None
        };
        let prompt = (cb, start, bag);
        if last != Some(prompt) {
            println!("{} callback={cb:08x} start={start} bag={bag:?}", i + 1);
            last = Some(prompt);
        }
        if k == 256 && key != k && bag.is_some() {
            c.screenshot(std::path::Path::new(&format!("{out}/{}.png", i + 1)))?;
        }
        key = k;
    }
    if c.read(0x30030f4, 4)? == 0x80565c9 {
        c.screenshot(std::path::Path::new(&format!("{out}/end.png")))?;
    }
    Ok(())
}
pub fn run(so: &str, game: &str, route: &str, out: &str, n: &str, stride: &str) -> Result<()> {
    let keys = tape::expand(&fs::read_to_string(route)?)?;
    let limit = if n == "all" { keys.len() } else { n.parse()? };
    let stride = stride.parse::<usize>()?;
    if limit == 0 || limit > keys.len() {
        return Err("invalid frame count".into());
    }
    replay(
        so,
        game,
        out,
        keys[..limit].iter().copied().map(Ok),
        stride,
        None,
    )
}

pub mod mirror;
fn replay(
    so: &str,
    game: &str,
    out: &str,
    keys: impl Iterator<Item = Result<u16>>,
    stride: usize,
    compare: Option<&str>,
) -> Result<()> {
    let (mut c, _) = start(so, game)?;
    c.forward_only();
    let mut log = String::new();
    let mut buttons = 0;
    let mut menu = false;
    #[cfg(all(target_os = "linux", target_env = "gnu"))]
    let samples = host::Samples::start(so)?;
    let t = Instant::now();
    let mut received = Vec::new();
    let mut limit = 0;
    for (i, key) in keys.enumerate() {
        let k = key?;
        if compare.is_some() {
            if i >= 10_000_000 {
                return Err("mirror too long".into());
            }
            received.push(k);
        }
        limit = i + 1;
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
    if let Some(path) = compare {
        let canonical = tape::expand(&fs::read_to_string(path)?)?;
        if received != canonical {
            return Err("stream disagrees with sealed controller tape".into());
        }
    }
    #[cfg(all(target_os = "linux", target_env = "gnu"))]
    if let Some(s) = samples {
        s.report()?;
    }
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
