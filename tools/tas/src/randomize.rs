//! Drive the upstream randomizer with its explicit seed overload, not the time-based CLI path.
use crate::{Result, digest, new_file};
use std::{
    fs,
    os::unix::fs::DirBuilderExt,
    path::{Path, PathBuf},
    process::Command,
};
const JAR: &str = "4796fd7535fa6cd18ea426afed67408fdf5dff6ab27cb4366c32a6091cd11cb4";
const CLI: &str = "f3bfb7dffd17b9a2650c9a7fe5eafa869b41b082e6352f0a71f139dbe92ad928";
const PATCHES: [&str; 2] = [
    "446e2e14a4a046d951a41f134f10ccc815b2d360bcf8217fcd6832ea8e33f70f",
    "eaf67d1f6d1881129c95c407570dbd49eb8acbbc498f198b84ccaf8a5ee508a5",
];
const CLEAN: [&str; 2] = [
    "41cb23d8dccc8ebd7c649cd8fbb58eeace6e2fdc",
    "dd5945db9b930750cb39d00c84da8571feebf417",
];
// ZX reserializes the final four bytes using its own custom trainer name list.
// The embedded list in the pinned release differs from the preset author's.
const STOCK_SUFFIX: &str = "48M4ig==";
const SETTINGS: &str = "321WRIEEjIBAAQABwCRAAKeBhsECQEAFAACCQAuEgAAAAAABRi45ATkAYoICTIGBAIyHwUYEEZpcmUgUmVkIChVKSAxLjHjmp2iXnUrtQ==";
#[link(name = "crypto")]
unsafe extern "C" {
    fn SHA1(data: *const u8, n: usize, out: *mut u8) -> *mut u8;
}
fn checked(p: &Path, hash: &str) -> Result<Vec<u8>> {
    let bytes = fs::read(p)?;
    if digest(&bytes) != hash {
        return Err(format!("unexpected SHA-256: {}", p.display()).into());
    }
    Ok(bytes)
}
fn take<'a>(buf: &mut &'a [u8], n: usize) -> Result<&'a [u8]> {
    let (a, rest) = buf.split_at_checked(n).ok_or("truncated IPS")?;
    *buf = rest;
    Ok(a)
}
fn be(buf: &mut &[u8], n: usize) -> Result<usize> {
    Ok(take(buf, n)?
        .iter()
        .fold(0, |v, b| v * 256 + usize::from(*b)))
}
fn apply(mut p: &[u8], b: &mut [u8]) -> Result<usize> {
    if take(&mut p, 5)? != b"PATCH" {
        return Err("not IPS".into());
    }
    let mut records = 0;
    loop {
        let i = be(&mut p, 3)?;
        if i == 0x454f46 {
            if !p.is_empty() {
                return Err("unexpected IPS trailer".into());
            }
            return Ok(records);
        }
        let len = be(&mut p, 2)?;
        if len == 0 {
            let len = be(&mut p, 2)?;
            let value = take(&mut p, 1)?[0];
            b.get_mut(i..i + len).ok_or("IPS outside ROM")?.fill(value);
        } else {
            b.get_mut(i..i + len)
                .ok_or("IPS outside ROM")?
                .copy_from_slice(take(&mut p, len)?);
        }
        records += 1;
    }
}
fn rnqs() -> Vec<u8> {
    let setting = &SETTINGS.as_bytes()[3..];
    let mut bytes = 321u32.to_be_bytes().to_vec();
    bytes.extend((setting.len() as u32).to_be_bytes());
    bytes.extend(setting);
    bytes
}
fn private_dir(path: &Path) -> Result<PathBuf> {
    fs::DirBuilder::new().mode(0o700).create(path)?;
    Ok(path.canonicalize()?)
}
// Offline only. Audit the upstream patch before ZX and outside any live game.
pub fn smart_flags(stock: &str, tools: &str) -> Result<()> {
    let mut b = checked(
        Path::new(stock),
        "729041b940afe031302d630fdbe57c0c145f3f7b6d9b8eca5e98678d0ca4d059",
    )?;
    let fields = |b: &[u8]| {
        (1..=742)
            .map(|id| {
                let off = 0x23eb38 + 40 * id + 28;
                u32::from_le_bytes(b[off..off + 4].try_into().unwrap())
            })
            .collect::<Vec<_>>()
    };
    let old = fields(&b);
    patch(Path::new(tools), 1, &mut b)?;
    if digest(&b) != "0089346a03fdb807560257352d38cb7e99951180e83977aa7226e4126ababbaf" {
        return Err("unexpected patched ROM".into());
    }
    let new = fields(&b);
    for id in [102, 103, 326, 327, 328, 414] {
        println!("trainer {id} AI flags {} -> {}", old[id - 1], new[id - 1]);
    }
    let all = new.iter().filter(|&&x| x & 7 == 7).count();
    let changed = old.iter().zip(&new).filter(|(x, y)| x != y).count();
    println!(
        "{all}/742 have CheckBadMove, CheckViability and TryToFaint; {changed} flag words changed."
    );
    if all != 742 {
        return Err("not all trainer flags pass".into());
    }
    Ok(())
}
fn patch(tools: &Path, rev: usize, b: &mut [u8]) -> Result<usize> {
    let ips = checked(&tools.join(format!("smart-1.{rev}.ips")), PATCHES[rev])?;
    apply(&ips, b)
}
fn zx(tools: &Path, out: &Path, seed: u64) -> Result<std::process::Output> {
    if seed >= (1u64 << 48) {
        return Err("UPR seeds are 48-bit".into());
    }
    let jar = tools.join("PokeRandoZX.jar");
    checked(&jar, JAR)?;
    let cli = String::from_utf8(checked(&tools.join("CliRandomizer.java"), CLI)?)?;
    let from = "randomizer.randomize(filename, verboseLog);";
    if cli.matches(from).count() != 1 {
        return Err("unrecognized ZX CLI".into());
    }
    // Single call-site adaptation to a local copy of ZX. All game logic remains upstream.
    let patched=cli.replace(from,"randomizer.randomize(filename, verboseLog, Long.parseLong(System.getProperty(\"skim.seed\")));");
    new_file(out.join("CliRandomizer.java"), patched.as_bytes())?;
    new_file(out.join("super.rnqs"), &rnqs())?;
    let status = Command::new("javac")
        .current_dir(out)
        .args(["-encoding", "UTF-8", "-proc:none", "-cp"])
        .arg(&jar)
        .args(["-d", ".", "CliRandomizer.java"])
        .status()?;
    if !status.success() {
        return Err("ZX seed adapter did not compile".into());
    }
    let cp = std::env::join_paths([out, jar.as_path()])?;
    Ok(Command::new("java")
        .current_dir(out)
        .args([
            "-Djava.awt.headless=true",
            "-Duser.language=en",
            "-Duser.country=US",
            "-Dfile.encoding=UTF-8",
        ])
        .arg(format!("-Dskim.seed={seed}"))
        .arg("-cp")
        .arg(cp)
        .args([
            "com.dabomstew.pkrandom.newgui.NewRandomizerGUI",
            "cli",
            "-s",
            "super.rnqs",
            "-i",
            "smart.gba",
            "-o",
            "game.gba",
            "-l",
        ])
        .output()?)
}
pub fn doctor(dir: &str, out: &str) -> Result<()> {
    let d = Path::new(dir).canonicalize()?;
    let out = private_dir(Path::new(out))?;
    for rev in 0..=1 {
        let mut blank = vec![0; 1 << 24];
        let n = patch(&d, rev, &mut blank)?;
        println!("Smart AI v2 US 1.{rev}: {n} records on blank buffer");
    }
    // A negative control: the real ZX parser must get past the settings and reject this non-game.
    new_file(out.join("smart.gba"), &vec![0; 1 << 20])?;
    let res = zx(&d, &out, 83462)?;
    let why = String::from_utf8_lossy(&res.stderr);
    if res.status.success() || !why.contains("smart.gba") || out.join("game.gba").exists() {
        return Err(format!("ZX control failed: {why}").into());
    }
    println!("ZX negative control: {why}");
    Ok(())
}
/// Reconstruct only the cartridge for a banked Route 3 hold. The original
/// worker is gone. No launcher, gameplay command, or new draw is involved;
/// the single committed draw stays in the adapter process. The output is
/// not usable for an extension until both old replay streams match again.
pub(crate) fn rebuild_route3(tools: &str, clean: &str) -> Result<()> {
    let draw = checked(
        Path::new("../coached254897/draws.tsv"),
        "a053c7a3153d99b362293610a1b07376d3877313f710434fa41a0da5a8e4d983",
    )?;
    if draw != fs::read("../coached254897.tsv")?
        || draw != fs::read("draws.tsv")?
        || fs::read_to_string("../coached254897/000001.result")?
            != "frames=149451 wins=16 status=t40,11: failed to face target"
    {
        return Err("not the banked Route 3 interruption".into());
    }
    checked(
        Path::new("../coached254897/000001.route"),
        "8d3e059a7fc86c582454055f452f085a89c8b93b6efcedf369e4ac0190ee12b8",
    )?;
    for name in ["native.check", "reference.check"] {
        checked(
            &Path::new("../coached254897").join(name),
            "21a147654e71dfdb644dd48930bb147cd8f057c514ffd8cbdb72ba82e2a5ba98",
        )?;
    }
    let seed = std::str::from_utf8(&draw)?
        .split_whitespace()
        .nth(1)
        .ok_or("no draw")?;
    let o = Command::new(std::env::current_exe()?)
        .args(["roll", tools, clean, seed, "adapter"])
        .output()?;
    if !o.status.success() {
        return Err("Route 3 adapter failed".into());
    }
    fs::remove_file("adapter/game.gba.log")?;
    println!(
        "Rebuilt one committed cartridge for passive verification: {}",
        digest(&fs::read("adapter/game.gba")?)
    );
    Ok(())
}

pub fn roll(dir: &str, clean: &str, seed: &str, out: &str) -> Result<()> {
    let seed = seed.parse::<u64>()?;
    let mut b = fs::read(clean)?;
    if b.len() != 1 << 24 || &b[0xac..0xb0] != b"BPRE" || b[0xbc] > 1 {
        return Err("expected clean US FireRed 1.0/1.1".into());
    }
    let rev = usize::from(b[0xbc]);
    let mut h = [0u8; 20];
    // Match the published cartridge revision identifiers. No patching on a mismatch.
    assert!(!unsafe { SHA1(b.as_ptr(), b.len(), h.as_mut_ptr()) }.is_null());
    if h.iter().map(|x| format!("{x:02x}")).collect::<String>() != CLEAN[rev] {
        return Err("wrong clean cartridge hash".into());
    }
    let d = Path::new(dir).canonicalize()?;
    patch(&d, rev, &mut b)?;
    let out = private_dir(Path::new(out))?;
    new_file(out.join("smart.gba"), &b)?;
    let res = zx(&d, &out, seed)?;
    if !res.status.success() {
        return Err(format!(
            "ZX failed: {} {}",
            String::from_utf8_lossy(&res.stderr),
            String::from_utf8_lossy(&res.stdout)
        )
        .into());
    }
    let log = fs::read_to_string(out.join("game.gba.log"))?;
    let normalized = SETTINGS.replace("XnUrtQ==", STOCK_SUFFIX);
    for key in [
        format!("Random Seed: {seed}"),
        format!("Settings String: {normalized}"),
    ] {
        if !log.lines().any(|s| s == key) {
            return Err(format!("ZX log did not confirm {key}; do not use output").into());
        }
    }
    let game = fs::read(out.join("game.gba"))?;
    if game.len() != 1 << 24 || game[0xbc] != rev as u8 || &game[0xac..0xb0] != b"BPRE" {
        return Err("unexpected randomized cartridge".into());
    }
    let report = format!(
        "US 1.{rev}\nclean SHA-1 {}\nSmart AI v2 SHA-256 {}\npatched SHA-256 {}\nZX 4.6.0 SHA-256 {JAR}\nseed {seed}\nsettings {SETTINGS}\nrandomized SHA-256 {}\n",
        CLEAN[rev],
        PATCHES[rev],
        digest(&b),
        digest(&game)
    );
    new_file(out.join("manifest.txt"), report.as_bytes())?;
    print!("{report}");
    Ok(())
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn patch_bounds() {
        let mut b = [0; 5];
        let p = b"PATCH\0\0\0\0\x02ab\0\0\x02\0\0\0\x03xEOF";
        assert_eq!(apply(p, &mut b).unwrap(), 2);
        assert_eq!(&b, b"abxxx");
        for n in 0..p.len() {
            assert!(apply(&p[..n], &mut b).is_err())
        }
        assert!(apply(p, &mut b[..4]).is_err());
    }
    #[test]
    fn settings() {
        let b = rnqs();
        assert_eq!(&b[0..4], &[0, 0, 1, 65]);
        assert_eq!(b.len(), 8 + usize::from(b[7]));
        assert_eq!(&b[8..], &SETTINGS.as_bytes()[3..])
    }
}
