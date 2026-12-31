//! Both passive, independent replay processes follow inputs that have already
//! been executed. No command/observation channel in the opposite direction.
//! EOF comes after .route is closed; both children require identical masks.
use crate::{Result, tape};
use std::{
    cell::RefCell,
    fs,
    io::{self, Read, Write},
    process::{Child, Command, Stdio},
    time::Instant,
};
#[derive(Default)]
struct Streams {
    children: Vec<Child>,
    sent: usize,
    failed: bool,
}
thread_local! {static ACTIVE:RefCell<Option<Streams>>=const{RefCell::new(None)};}
impl Drop for Streams {
    fn drop(&mut self) {
        for c in &mut self.children {
            drop(c.stdin.take());
        }
        for c in &mut self.children {
            let _ = c.wait();
        }
    }
}
pub fn start(stock: &str, native: &str, game: &str, route: &str) -> Result<()> {
    if ACTIVE.with_borrow(Option::is_some) || fs::read(stock)? == fs::read(native)? {
        return Err("need independent replay cores and no previous mirrors".into());
    }
    let mut pair = Streams::default();
    for (core, out) in [(stock, "reference.check"), (native, "native.check")] {
        if std::path::Path::new(out).exists() {
            return Err("existing replay check".into());
        }
        pair.children.push(
            Command::new(std::env::current_exe()?)
                .args(["mirror", core, game, route, out])
                .env_remove("SKIM_MIRROR_STOCK")
                .env_remove("SKIM_HOST_SAMPLE")
                .stdin(Stdio::piped())
                .stdout(Stdio::null())
                .spawn()?,
        );
    }
    ACTIVE.set(Some(pair));
    Ok(())
}
pub fn send(keys: &[u16]) {
    ACTIVE.with_borrow_mut(|state| {
        let Some(s) = state else { return };
        if keys.len() < s.sent {
            s.failed = true;
            return;
        }
        if keys.len() == s.sent {
            return;
        }
        let b = keys[s.sent..]
            .iter()
            .flat_map(|x| x.to_le_bytes())
            .collect::<Vec<_>>();
        for child in &mut s.children {
            if let Some(pipe) = &mut child.stdin
                && pipe.write_all(&b).is_err()
            {
                s.failed = true;
                drop(child.stdin.take());
            }
        }
        s.sent = keys.len();
    });
}
pub fn finish() -> Result<()> {
    let mut pair = ACTIVE.take().ok_or("no replay workers")?;
    for child in &mut pair.children {
        drop(child.stdin.take());
    }
    let mut ok = !pair.failed && pair.children.len() == 2 && pair.sent != 0;
    for c in &mut pair.children {
        ok &= c.wait()?.success();
    }
    if !ok {
        return Err("passive replay or input delivery failed".into());
    }
    let stock = fs::read("reference.check")?;
    if stock.is_empty() || stock != fs::read("native.check")? {
        return Err("native/stock disagreement".into());
    }
    Ok(())
}
fn masks(mut source: impl Read) -> impl Iterator<Item = Result<u16>> {
    std::iter::from_fn(move || {
        let mut bytes = [0; 2];
        match source.read(&mut bytes[..1]) {
            Ok(0) => None,
            Err(e) => Some(Err(e.into())),
            Ok(_) => Some(
                source
                    .read_exact(&mut bytes[1..])
                    .map(|_| u16::from_le_bytes(bytes))
                    .map_err(Into::into),
            ),
        }
    })
}
pub fn consume(core: &str, game: &str, route: &str, out: &str) -> Result<()> {
    super::replay(core, game, out, masks(io::stdin().lock()), 120, Some(route))
}
/// A third copy plays an immutable historical tape as a stand-in for the
/// controller. It never asks a policy for an action, even in diagnostics.
pub fn fixture(stock: &str, native: &str, game: &str, route: &str) -> Result<()> {
    let keys = tape::expand(&fs::read_to_string(route)?)?;
    let t = Instant::now();
    start(stock, native, game, route)?;
    let (mut c, _) = crate::start(native, game)?;
    c.forward_only();
    for (i, &key) in keys.iter().enumerate() {
        c.frame(key);
        if (i + 1) % 128 == 0 {
            send(&keys[..=i]);
        }
    }
    send(&keys);
    let played = t.elapsed();
    finish()?;
    println!(
        "{} frames; played in {played:?}, including both independent replay checks {:?}",
        keys.len(),
        t.elapsed()
    );
    Ok(())
}
#[test]
fn refuses_partial_mask() {
    let mut data = masks(&[1, 0, 0, 1, 2][..]);
    assert_eq!(data.next().unwrap().unwrap(), 1);
    assert_eq!(data.next().unwrap().unwrap(), 256);
    assert!(data.next().unwrap().is_err());
    assert!(data.next().is_none());
}
