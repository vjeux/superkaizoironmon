//! Event-driven notification when a worker is down to its last few games.
//! Read only completed receipt rows. No emulators, prompts, seeds, timers,
//! path scans or automatic re-launch of a worker.
use std::{collections::HashSet, fs::File, io::Read};
type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;

struct Stripe {
    first: usize,
    count: usize,
    part: usize,
    parts: usize,
    seen: HashSet<usize>,
    pending: String,
}
impl Stripe {
    fn new(first: usize, count: usize, part: usize, parts: usize) -> Result<Self> {
        if first < 259
            || !(1..=3).contains(&parts)
            || part >= parts
            || count <= part
            || count > 4096 * parts
            || first.checked_add(count).is_none()
        {
            return Err("invalid wave stripe".into());
        }
        Ok(Self {
            first,
            count,
            part,
            parts,
            seen: HashSet::new(),
            pending: String::new(),
        })
    }
    fn remaining(&self) -> usize {
        (self.count - self.part).div_ceil(self.parts) - self.seen.len()
    }
    fn append(&mut self, data: &mut impl Read) -> Result<()> {
        data.read_to_string(&mut self.pending)?;
        let Some(last) = self.pending.rfind('\n') else {
            return Ok(());
        };
        for row in self.pending[..=last].lines() {
            let (n, outcome) = row.split_once('\t').ok_or("invalid receipt")?;
            let n = n.parse::<usize>()?;
            if !(self.first..self.first + self.count).contains(&n)
                || (n - self.first) % self.parts != self.part
                || !self.seen.insert(n)
            {
                return Err("wrong stripe or duplicate receipt".into());
            }
            if outcome != "REVIEW" {
                let fields: Vec<_> = outcome.split('\t').collect();
                if fields.len() != 8 {
                    return Err(format!("worker error or invalid receipt for {n}").into());
                }
                for (i, f) in fields.iter().enumerate() {
                    if (3..=5).contains(&i) {
                        f.parse::<bool>()?;
                    } else {
                        f.parse::<usize>()?;
                    }
                }
            }
        }
        self.pending.drain(..=last);
        Ok(())
    }
}

#[cfg(target_os = "linux")]
pub(super) fn watch(file: &File) -> Result<File> {
    use std::{
        ffi::CString,
        io::Error,
        os::fd::{AsRawFd, FromRawFd},
    };
    unsafe extern "C" {
        fn inotify_init1(flags: i32) -> i32;
        fn inotify_add_watch(fd: i32, path: *const std::ffi::c_char, mask: u32) -> i32;
    }
    // Install the watch on the descriptor's inode *before* consuming any
    // buffered rows. A write at the boundary will wake the next blocking read.
    let link = CString::new(format!("/proc/self/fd/{}", file.as_raw_fd()))?;
    // SAFETY: no pointers; a successful call returns a fresh descriptor.
    let fd = unsafe { inotify_init1(0) };
    if fd < 0 {
        return Err(Error::last_os_error().into());
    }
    // SAFETY: this is the sole owner of the new descriptor.
    let events = unsafe { File::from_raw_fd(fd) };
    // SAFETY: link lives through the syscall. IN_MODIFY | IN_CLOSE_WRITE.
    if unsafe { inotify_add_watch(fd, link.as_ptr(), 2 | 8) } < 0 {
        return Err(Error::last_os_error().into());
    }
    Ok(events)
}
#[cfg(not(target_os = "linux"))]
pub(super) fn watch(_: &File) -> Result<File> {
    Err("receipt notifications require Linux".into())
}

pub(super) fn notify(first: usize, count: usize, part: usize, parts: usize) -> Result<()> {
    let mut stripe = Stripe::new(first, count, part, parts)?;
    let mut file = File::open(format!("wave-{first}-{part}.receipts"))?;
    if !file.metadata()?.is_file() {
        return Err("expected a receipts file".into());
    }
    let mut events = watch(&file)?;
    let mut closed = false;
    loop {
        stripe.append(&mut file)?;
        if stripe.remaining() <= 32 && stripe.pending.is_empty() {
            println!(
                "wave {first} stripe {part}/{parts}: {} receipts; {} outstanding. Check the next sealed assignment. This is not completion.",
                stripe.seen.len(),
                stripe.remaining()
            );
            return Ok(());
        }
        if closed {
            return Err("worker closed before a valid tail".into());
        }
        let mut event = [0u8; 16]; // one fixed-size Linux inotify event for a file, no child name
        events.read_exact(&mut event)?;
        let mask = u32::from_ne_bytes(event[4..8].try_into()?);
        if mask & !(2 | 8) != 0 || event[12..] != [0; 4] {
            return Err("receipt watch interrupted".into());
        }
        closed = mask & 8 != 0;
    }
}
#[test]
fn notifications_use_only_complete_unique_receipts() {
    let mut s = Stripe::new(301, 8, 1, 3).unwrap();
    assert_eq!(s.remaining(), 3);
    s.append(&mut &b"305\tREVIEW\n302\t1\t123\t6\ttrue\tfalse\tfalse\t3\t0"[..])
        .unwrap();
    assert_eq!(s.remaining(), 2);
    s.append(&mut &b"\n308\tREVIEW\n"[..]).unwrap();
    assert_eq!(s.remaining(), 0);
    for bad in [
        "302\tREVIEW\n",
        "301\tREVIEW\n",
        "311\tREVIEW\n",
        "309\tERROR\n",
    ] {
        assert!(s.append(&mut bad.as_bytes()).is_err());
    }
    let mut fresh = Stripe::new(301, 8, 1, 3).unwrap();
    assert!(fresh.append(&mut &b"302\tERROR\n"[..]).is_err());
}
#[cfg(target_os = "linux")]
#[test]
fn file_event_wakes_reader_without_a_timer() {
    use std::io::Write;
    let path = std::env::temp_dir().join(format!("skim-event-{}", std::process::id()));
    let mut writer = File::create_new(&path).unwrap();
    let file = File::open(&path).unwrap();
    let mut events = watch(&file).unwrap();
    writeln!(writer, "259\tREVIEW").unwrap();
    let mut msg = [0; 16];
    events.read_exact(&mut msg).unwrap();
    std::fs::remove_file(path).unwrap();
    assert_eq!(u32::from_ne_bytes(msg[4..8].try_into().unwrap()), 2);
}
