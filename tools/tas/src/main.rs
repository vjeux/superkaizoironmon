mod audit;
mod battle;
mod blind;
#[cfg(test)]
mod blind_tests;
mod campaign;
mod capture;
mod coach;
mod core;
mod dialogue;
mod early_pivot;
mod eleven_trial;
mod field;
#[cfg(test)]
mod fixtures;
#[allow(dead_code)] // assignment is deliberately used only by the outer runner
mod forest_trial;
mod horizon;
mod late;
mod medicine;
mod mind;
mod movie;
mod play;
mod player;
mod randomize;
mod rom;
mod safari;
mod school;
mod scout;
mod shop;
mod speed;
mod straight;
mod tape;
mod think;
mod turns;
mod walk;
mod what_if;
use std::{env, fs, io::Write, path::Path, process::Command};
type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;
#[link(name = "crypto")]
unsafe extern "C" {
    fn SHA256(data: *const u8, n: usize, out: *mut u8) -> *mut u8;
}
fn digest(data: &[u8]) -> String {
    let mut hash = [0; 32];
    // OpenSSL one-shot API, with a caller-owned output buffer.
    assert!(!unsafe { SHA256(data.as_ptr(), data.len(), hash.as_mut_ptr()) }.is_null());
    hash.iter().map(|x| format!("{x:02x}")).collect()
}
fn new_file(p: impl AsRef<Path>, b: &[u8]) -> Result<()> {
    use std::os::unix::fs::OpenOptionsExt;
    fs::OpenOptions::new()
        .create_new(true)
        .write(true)
        .mode(0o600)
        .open(p)?
        .write_all(b)?;
    Ok(())
}
/// An original 8-instruction ARM keypad probe. No game, firmware, or logo data.
fn probe() -> Vec<u8> {
    let mut b = vec![0; 0x400];
    b[..4].copy_from_slice(&0xea00002eu32.to_le_bytes());
    b[0xb2] = 0x96;
    let words: [u32; 8] = [
        0xe59f0014, 0xe3a01402, 0xe1d020b0, 0xe5812000, 0xe2833001, 0xe5813004, 0xeafffffa,
        0x04000130,
    ];
    for (i, w) in words.iter().enumerate() {
        b[0xc0 + i * 4..0xc4 + i * 4].copy_from_slice(&w.to_le_bytes())
    }
    b
}

const USAGE: &str = "skim commands:
  capture CORE ROM ROUTE REFERENCE_CHECKS OUTPUT_DIR [FRAMES]
  school STOCK SYNTHETIC_BLOCKS     (offline policy training and holdout)
  audit-catch ROM ROUTE WILD_PROMPT_FRAME (passive loss detection)
  menus ROM ROUTE FROM NEW_DIR       (passive stock-core UI diagnosis)
  finish-field STOCK ROM OLD_PREFIX OUT_PREFIX (only the two pinned field stops)
  speed CORE ROM ROUTE OUT FRAMES_OR_all STRIDE  (0 = timing only)
  watch CORE ROM ROUTE [FIRST_FRAME SPEED]
  prove CORE ROM ROUTE OUT_PREFIX [REFERENCE_CHECKS]
  build CORE ROM ROUTE OUT.movie
  replay CORE ROM MOVIE
  audit CORE ROM MOVIE OUT.tsv
  audit-route CORE ROM ROUTE OUT.tsv
  list ROUTE FROM TO                (print non-neutral input intervals)
  join OUT.route FILE:FROM:TO ...   (TO may be 'end')
  drive ROM FROM TO STEPS...       (use ./core.so)
  turn DIR [NUMBER ACTION OBJECTIVE] (inspect or commit one coach action)
  blind STOCK ROM BALL_ORDER OUT   (from boot; player information only)
  straight ROM FROM TO STEPS...    (retired open-book research; not blind)
  roll TOOLS CLEAN SEED OUT_DIR
  doctor TOOLS OUT_DIR
  scout LEAD_LEVEL GOAL_LEVEL ROM ...
  bosses ROM | supplies ROM | probe OUT.gba";
const CART: &str = "4fa64471ce4c0a367abef1b5da19df893bd0ee1ee9b17304cfd867b24a5afff5";
const BUTTONS: &str = "54a3d261966c24510635bea66ddd9749b514a2f4f1bbb229856d1ec7f6d1897b";
const END: usize = 882_221;

/// No warm start, script language or emulator state loads. Cross-check the
/// actual controller masks, independent of how the text file was compressed.
fn prove(so: &str, cart: &str, route: &str, out: &str, reference: Option<&str>) -> Result<()> {
    use std::fmt::Write;
    let keys = tape::expand(&fs::read_to_string(route)?)?;
    if keys.len() != END || tape::hash(&keys) != BUTTONS {
        return Err("not the selected button stream".into());
    }
    let rom_bytes = fs::read(cart)?;
    if digest(&rom_bytes) != CART {
        return Err("not the pinned randomization of seed 26281796".into());
    }
    let cart = rom::Rom::open(&rom_bytes)?;
    for id in rom::GYMS.into_iter().chain(rom::LEAGUE) {
        cart.team(id)?;
    }
    let mut c = core::Core::open(so, &rom_bytes)?;
    let mut audit = audit::Audit::default();
    let mut checks = String::new();
    let mut turns = turns::Turns::new();
    let expected = reference.map(fs::read_to_string).transpose()?;
    let mut lines = expected.as_deref().map(str::lines);
    for (i, mask) in keys.into_iter().enumerate() {
        audit.tick(&c, i, mask)?;
        turns.tick(&c, &cart, i, mask)?;
        c.frame(mask);
        let frame = i + 1;
        if frame.is_multiple_of(600) || frame == END {
            let mark = format!("@ {frame} {}", c.fingerprint());
            if let Some(ref mut reference) = lines
                && reference.next() != Some(&mark)
            {
                return Err(format!("desync at frame {frame}").into());
            }
            writeln!(checks, "{mark}")?;
        }
    }
    if lines.is_some_and(|mut r| r.next().is_some()) {
        return Err("trailing reference checkpoints".into());
    }
    audit.victory(&c)?;
    let report = audit.finish()?;
    if turns.count != report.lines().filter(|s| s.contains("\tmove\t")).count() {
        return Err("turn trace disagrees with audit".into());
    }
    println!(
        "{} attack choices; {} with observed critical damage",
        turns.count, turns.crits
    );
    new_file(format!("{out}.turns.tsv"), turns.text.as_bytes())?;
    new_file(format!("{out}.tsv"), report.as_bytes())?;
    new_file(format!("{out}.checks"), checks.as_bytes())?;
    c.screenshot(Path::new(&format!("{out}.png")))?;
    println!(
        "{END} frames, {} checks, {:.3} seconds at GBA cadence; {}",
        checks.lines().count(),
        END as f64 * 280896.0 / 16777216.0,
        report.lines().last().unwrap()
    );
    println!("Hall of Fame; final WRAM {}", c.fingerprint());
    Ok(())
}

fn bosses(path: &str) -> Result<()> {
    let bytes = fs::read(path)?;
    let r = rom::Rom::open(&bytes)?;
    for t in rom::LEAGUE {
        for f in r.team(t)? {
            let moves = f
                .moves
                .iter()
                .map(|m| m.name.as_str())
                .collect::<Vec<_>>()
                .join("/");
            println!(
                "{} {} {} L{} {:?} slot-1-ability={} {}",
                t,
                f.species.id,
                f.species.name,
                f.level,
                f.species.base,
                r.ability(f.species.abilities[0])?,
                moves
            );
        }
    }
    Ok(())
}

fn run() -> Result<()> {
    let args: Vec<_> = env::args().skip(1).collect();
    let a: Vec<_> = args.iter().map(String::as_str).collect();
    match &a[..] {
        ["capture", so, rom, route, checks, out] => {
            capture::capture(so, rom, route, checks, out, END)
        }
        ["capture", so, rom, route, checks, out, n] => {
            capture::capture(so, rom, route, checks, out, n.parse()?)
        }
        ["smart-flags", stock, tools] => randomize::smart_flags(stock, tools),
        ["school", stock, count] => school::run(stock, count.parse()?, 0, 0, "school"),
        [
            mode @ ("insurance-close-smart"
            | "insurance-close-shift"
            | "insurance-smart"
            | "insurance-shift"
            | "reflex"
            | "arena"
            | "opponents"
            | "checkpoints"
            | "opening"
            | "smart-opening"
            | "smart-shift"
            | "smart-save"
            | "shift-save"
            | "potion-save"
            | "potion-shift-save"
            | "berry-save"
            | "berry-shift-save"
            | "crossing"
            | "crossing-check"
            | "pewter-smart"
            | "pewter-shift"
            | "pewter-value"
            | "carry-smart"
            | "carry-shift"
            | "spend-smart"
            | "spend-shift"
            | "scout-recovery"
            | "snorlax-smart"
            | "snorlax-shift"
            | "rage-lesson"
            | "shared-smart"
            | "shared-shift"
            | "pp-smart"
            | "pp-shift"
            | "badge-smart"
            | "badge-shift"
            | "badge-equal-smart"
            | "badge-equal-shift"
            | "catch-smart"
            | "catch-shift"
            | "stop-smart"
            | "stop-shift"
            | "extend-smart"
            | "extend-shift"
            | "forest-carry-smart"
            | "forest-carry-shift"
            | "forest-sets-smart"
            | "forest-sets-shift"),
            stock,
            count,
            budget,
            offset,
        ] => school::run(
            stock,
            count.parse()?,
            budget.parse()?,
            offset.parse()?,
            mode,
        ),
        [
            mode @ ("frontier-smart" | "frontier-shift" | "frontier-xp-smart" | "frontier-xp-shift"
            | "rival-xp-smart" | "rival-xp-shift" | "vermilion-xp-smart"
            | "vermilion-xp-shift"),
            stock,
            bank,
            count,
            budget,
            offset,
        ] => school::frontier(
            stock,
            bank,
            count.parse()?,
            budget.parse()?,
            offset.parse()?,
            mode,
        ),
        ["audit-medicine", rom, route, from] => medicine::audit_return(rom, route, from.parse()?),
        ["audit-badges", rom, route, stock, native] => speed::badges(rom, route, stock, native),
        ["audit-lock", rom, route] => medicine::audit_lock(rom, route),
        ["audit-bag", rom, route, from] => medicine::audit_bag(rom, route, from.parse()?),
        ["audit-catch", rom, route, from] => field::audit_capture(rom, route, from.parse()?),
        ["menus", rom, route, from, out] => speed::menus(rom, route, from.parse()?, out),
        ["mirror", so, rom, route, out] => speed::mirror::consume(so, rom, route, out),
        ["mirror-test", stock, native, game, route] => {
            speed::mirror::fixture(stock, native, game, route)
        }
        ["speed", so, rom, route, out, frames, stride] => {
            speed::run(so, rom, route, out, frames, stride)
        }
        ["watch", so, rom, route, opts @ ..] => {
            let (from, speed) = match *opts {
                [] => (0, 1),
                [first, rate] => (first.parse()?, rate.parse()?),
                _ => return Err(USAGE.into()),
            };
            let keys = tape::expand(&fs::read_to_string(route)?)?;
            let (mut c, _) = start(so, rom)?;
            c.watch(&keys, from, speed)
        }
        ["list", route, from, to] => {
            let keys = tape::expand(&fs::read_to_string(route)?)?;
            let mut at = from.parse::<usize>()?;
            let until = to.parse::<usize>()?;
            for line in tape::encode(keys.get(at..until).ok_or("invalid frame range")?).lines() {
                let n = line.split_whitespace().nth(1).unwrap().parse::<usize>()?;
                if !line.ends_with(" -") {
                    println!("{at}..{} {line}", at + n);
                }
                at += n;
            }
            Ok(())
        }
        ["join", out, parts @ ..] => tape::join(out, parts),
        ["supplies", path] => rom::Rom::open(&fs::read(path)?)?.supplies(),
        ["bosses", path] => bosses(path),
        ["scout", lead, goal, roms @ ..] if !roms.is_empty() => {
            for rom in roms {
                scout::scout(rom, lead.parse()?, goal.parse()?, roms.len() == 1)?;
            }
            Ok(())
        }
        ["field-test", clean, game, from, case, out] => late::fixture(clean, game, from, case, out),
        ["finish-field", clean, rom, old, out] => blind::finish_field(clean, rom, old, out),
        ["finish-lab", clean, rom, old, out] => blind::finish_lab(clean, rom, old, out),
        ["dialogue", rom, route, after] => dialogue::replay(rom, route, after.parse()?),
        ["resume-block-120", clean] => {
            coach::serve(clean, "adapter/game.gba", "block120", "000001")
        }
        ["rebuild-route3-254897", tools, clean] => randomize::rebuild_route3(tools, clean),
        ["resume-moon-471607", clean] => {
            coach::serve(clean, "adapter/game.gba", "moon471607", "000001")
        }
        ["resume-moon-453671", clean] => {
            coach::serve(clean, "adapter/game.gba", "moon453671", "000001")
        }
        ["resume-moon-424916", clean] => {
            coach::serve(clean, "adapter/game.gba", "moon424916", "000001")
        }
        ["resume-route3-254897", clean] => {
            coach::serve(clean, "adapter/game.gba", "route3254897", "000001")
        }
        ["resume-power-161241", clean] => {
            coach::serve(clean, "adapter/game.gba", "power161241", "000001")
        }
        ["resume-celadon-141709", clean] => {
            coach::serve(clean, "adapter/game.gba", "celadon141709", "000001")
        }
        ["resume-restock-100286", clean] => {
            coach::serve(clean, "adapter/game.gba", "restock100286", "000001")
        }
        ["resume-torment-84548", clean] => {
            coach::serve(clean, "adapter/game.gba", "torment84548", "000001")
        }
        ["resume-road-57093", clean] => {
            coach::serve(clean, "adapter/game.gba", "road57093", "000001")
        }
        ["resume-helper-34786", clean] => {
            coach::serve(clean, "adapter/game.gba", "helper34786", "000001")
        }
        ["resume-vortex-258", clean] => {
            coach::serve(clean, "adapter/game.gba", "vortex258", "000001")
        }
        ["resume-thief-192", clean] => {
            coach::serve(clean, "adapter/game.gba", "thief192", "000001")
        }
        ["resume-pickup-151", clean] => {
            coach::serve(clean, "adapter/game.gba", "pickup151", "000001")
        }
        ["resume-trapped-45", clean] => coach::serve(clean, "adapter/game.gba", "trap45", "000001"),
        ["coach", clean, rom, order, out] => coach::serve(clean, rom, order, out),
        ["turn", dir, fields @ ..] => coach::client(dir, fields),
        ["blind", clean, rom, order, out] => blind::run(clean, rom, order, out),
        ["drive", rom, from, out, steps @ ..] => play::drive(rom, from, out, steps, false),
        ["straight", rom, from, out, steps @ ..] => play::drive(rom, from, out, steps, true),
        ["doctor", tools, dir] => randomize::doctor(tools, dir),
        ["roll", tools, clean, seed, dir] => randomize::roll(tools, clean, seed, dir),
        ["probe", file] => new_file(file, &probe()),
        ["build", so, rom, route, out] => {
            let (mut c, h) = start(so, rom)?;
            let text = movie::search(&mut c, &h, &fs::read_to_string(route)?)?;
            // Reboot in a fresh process. Do not leave a movie behind if replay fails.
            let mut child = Command::new(env::current_exe()?)
                .args(["replay", so, rom, "-"])
                .stdin(std::process::Stdio::piped())
                .spawn()?;
            child
                .stdin
                .take()
                .ok_or("no verifier stdin")?
                .write_all(text.as_bytes())?;
            if !child.wait()?.success() {
                return Err("fresh-process replay failed".into());
            }
            new_file(out, text.as_bytes())
        }
        ["prove", so, rom, route, out] => prove(so, rom, route, out, None),
        ["prove", so, rom, route, out, reference] => prove(so, rom, route, out, Some(reference)),
        [mode @ ("audit" | "audit-route"), so, rom, movie, out] => {
            let (mut c, h) = start(so, rom)?;
            let mut audit = audit::Audit::default();
            let src = fs::read_to_string(movie)?;
            let n = if *mode == "audit" {
                movie::replay(&mut c, &h, &src, Some(&mut audit))?
            } else {
                let buttons = tape::expand(&src)?;
                for (i, &k) in buttons.iter().enumerate() {
                    audit.tick(&c, i, k)?;
                    c.frame(k);
                }
                buttons.len()
            };
            if n == END {
                audit.victory(&c)?;
            }
            let report = audit.finish()?;
            new_file(out, report.as_bytes())?;
            println!("{n} frames {}", report.lines().last().unwrap());
            Ok(())
        }
        ["replay", so, rom, movie] => {
            let (mut c, h) = start(so, rom)?;
            let src = if *movie == "-" {
                std::io::read_to_string(std::io::stdin())?
            } else {
                fs::read_to_string(movie)?
            };
            let n = movie::replay(&mut c, &h, &src, None)?;
            println!(
                "verified inputs: {n} frames from power-on, WRAM {}",
                c.fingerprint()
            );
            Ok(())
        }
        ["--help" | "-h"] => {
            println!("{USAGE}");
            Ok(())
        }
        _ => Err(USAGE.into()),
    }
}
fn start(so: &str, rom: &str) -> Result<(core::Core, String)> {
    let b = fs::read(rom)?;
    let h = format!("SKIM1 {} {}", digest(&b), digest(&fs::read(so)?));
    Ok((core::Core::open(so, &b)?, h))
}
fn main() {
    if let Err(e) = run() {
        eprintln!("error: {e}");
        std::process::exit(1)
    }
}
