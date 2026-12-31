mod audit;
mod battle;
mod core;
mod movie;
mod play;
mod randomize;
mod rom;
mod scout;
mod walk;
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
fn run() -> Result<()> {
    let args: Vec<_> = env::args().skip(1).collect();
    let a: Vec<_> = args.iter().map(String::as_str).collect();
    match &a[..]{
        ["scout",lead,goal,roms @ ..] if !roms.is_empty()=> {for rom in roms {scout::scout(rom,lead.parse()?,goal.parse()?,roms.len()==1)?;}},
        ["drive",rom,from,out,steps @ ..]=>return play::drive(rom,from,out,steps),
        ["doctor",tools,dir] => return randomize::doctor(tools,dir),
        ["roll",tools,clean,seed,dir] => return randomize::roll(tools,clean,seed,dir),
        ["probe",file]=>return new_file(file,&probe()),
        ["build",so,rom,route,out]=>{
            let (mut c,h)=start(so,rom)?;
            let text=movie::search(&mut c,&h,&fs::read_to_string(route)?)?;
            // Reboot in a fresh process. Do not leave a movie behind if replay fails.
            let mut child=Command::new(env::current_exe()?).args(["replay",so,rom,"-"]).stdin(std::process::Stdio::piped()).spawn()?;
            child.stdin.take().ok_or("no verifier stdin")?.write_all(text.as_bytes())?;
            if !child.wait()?.success(){return Err("fresh-process replay failed".into())}
            new_file(out,text.as_bytes())?;
        },
        ["audit",so,rom,movie,out]=>{
            let (mut c,h)=start(so,rom)?;
            let mut audit=audit::Audit::default();let n=movie::replay(&mut c,&h,&fs::read_to_string(movie)?,Some(&mut audit))?;
            let report=audit.finish()?;new_file(out,report.as_bytes())?;
            println!("{n} frames {}",report.lines().last().unwrap());
        },
        ["replay",so,rom,movie]=>{
            let (mut c,h)=start(so,rom)?;
            let src=if *movie=="-"{std::io::read_to_string(std::io::stdin())?}else{fs::read_to_string(movie)?};
            let n=movie::replay(&mut c,&h,&src,None)?;
            println!("verified inputs: {n} frames from power-on, WRAM {}",c.fingerprint());
        },
        _=>return Err("usage: skim probe OUT.gba | build CORE.so ROM.gba ROUTE OUT.movie | replay CORE.so ROM.gba MOVIE".into())
    }
    Ok(())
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
