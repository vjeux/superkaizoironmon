//! Minimal synchronous libretro client for the pinned mGBA core. All core memory is read-only.
use crate::{Result, digest};
use std::{
    cell::Cell,
    ffi::{CStr, CString, c_char, c_void},
    marker::PhantomData,
    ptr,
    rc::Rc,
    slice,
    sync::atomic::{AtomicBool, Ordering},
};

#[repr(C)]
struct Descriptor {
    flags: u64,
    ptr: *const u8,
    offset: usize,
    start: usize,
    select: usize,
    disconnect: usize,
    len: usize,
    name: *const c_char,
}
#[repr(C)]
struct Map {
    descriptors: *const Descriptor,
    count: u32,
}
#[repr(C)]
struct Info {
    path: *const c_char,
    data: *const u8,
    size: usize,
    meta: *const c_char,
}
#[link(name = "dl")]
unsafe extern "C" {
    fn dlopen(path: *const c_char, flags: i32) -> *mut c_void;
    fn dlsym(handle: *mut c_void, name: *const c_char) -> *mut c_void;
    fn dlerror() -> *const c_char;
    fn dlclose(handle: *mut c_void) -> i32;
}
static LIVE: AtomicBool = AtomicBool::new(false);
thread_local! {
    static FORMAT: Cell<u32> = const {Cell::new(0)};
    static SCREEN: Cell<(*const u8,usize)> = const {Cell::new((ptr::null(),0))};
    static SOUND: std::cell::RefCell<Option<Vec<i16>>> = const {std::cell::RefCell::new(None)};
    static KEYS: Cell<u16> = const { Cell::new(0) };
    static RAM: Cell<[*const u8;2]> = const {Cell::new([ptr::null();2])};
}
const SIZES: [usize; 2] = [0x40000, 0x8000];
extern "C" fn environment(cmd: u32, data: *mut c_void) -> bool {
    if cmd == 10 && !data.is_null() {
        FORMAT.set(unsafe { *data.cast::<u32>() });
        return true;
    }
    if cmd != 0x10024 || data.is_null() {
        return false;
    }
    // mGBA's descriptors live on its stack. Only the pointed-to RAM survives this call.
    unsafe {
        let map = &*data.cast::<Map>();
        if map.descriptors.is_null() {
            return false;
        }
        let mut ram = [ptr::null(); 2];
        for d in slice::from_raw_parts(map.descriptors, map.count as usize) {
            let i = match d.start {
                0x02000000 => 0,
                0x03000000 => 1,
                _ => continue,
            };
            if d.len == SIZES[i] && d.offset == 0 && d.disconnect == 0 {
                ram[i] = d.ptr;
            }
        }
        RAM.set(ram);
    }
    true
}
extern "C" fn poll() {}
extern "C" fn input(port: u32, device: u32, index: u32, id: u32) -> i16 {
    if port != 0 || device != 1 || index != 0 || id >= 16 {
        return 0;
    }
    ((KEYS.get() >> id) & 1) as i16
}
extern "C" fn video(p: *const c_void, w: u32, h: u32, pitch: usize) {
    // mGBA 0.10.5 keeps its outputBuffer allocated until retro_unload_game.
    if w == 240 && h == 160 && !p.is_null() {
        SCREEN.set((p.cast(), pitch))
    }
}
extern "C" fn audio(samples: *const i16, n: usize) -> usize {
    // mGBA passes interleaved stereo frames. Copy before returning, when
    // recording only: libretro owns the callback's buffer.
    if !samples.is_null() && n <= 16_384 {
        SOUND.with_borrow_mut(|dst| {
            if let Some(buf) = dst {
                buf.extend_from_slice(unsafe { slice::from_raw_parts(samples, 2 * n) });
            }
        });
    }
    n
}

type Simple = unsafe extern "C" fn();
struct Library(*mut c_void);
impl Drop for Library {
    fn drop(&mut self) {
        unsafe {
            dlclose(self.0);
        }
        LIVE.store(false, Ordering::Release);
    }
}
pub struct Core {
    run: Simple,
    unload: Simple,
    deinit: Simple,
    size: unsafe extern "C" fn() -> usize,
    save: unsafe extern "C" fn(*mut u8, usize) -> bool,
    load: Option<unsafe extern "C" fn(*const u8, usize) -> bool>,
    _lib: Library,
    _local: PhantomData<Rc<()>>,
}
impl Drop for Core {
    fn drop(&mut self) {
        unsafe {
            (self.unload)();
            (self.deinit)();
        }
        SCREEN.set((ptr::null(), 0));
        SOUND.set(None);
        RAM.set([ptr::null(); 2]);
    }
}
// The type is private outside the crate; movie parsing can never construct a savestate.
pub struct Snapshot(pub(crate) Vec<u8>);
impl Core {
    pub fn open(path: &str, rom: &[u8]) -> Result<Self> {
        let path = CString::new(path)?;
        if LIVE.swap(true, Ordering::Acquire) {
            return Err("one mGBA per process".into());
        }
        // Only load a trusted native mGBA build. ABI: src/platform/libretro/libretro.h, 0.10.5.
        unsafe {
            let h = dlopen(path.as_ptr(), 2);
            if h.is_null() {
                LIVE.store(false, Ordering::Release);
                let why = dlerror();
                return Err(if why.is_null() {
                    "dlopen failed".into()
                } else {
                    CStr::from_ptr(why).to_string_lossy().into_owned().into()
                });
            }
            let lib = Library(h);
            macro_rules! sym {
                ($s:literal,$t:ty) => {{
                    let p = dlsym(h, concat!("retro_", $s, "\0").as_ptr().cast());
                    if p.is_null() {
                        return Err(concat!("missing retro_", $s).into());
                    }
                    std::mem::transmute::<*mut c_void, $t>(p)
                }};
            }
            let init = sym!("init", Simple);
            let deinit = sym!("deinit", Simple);
            let run = sym!("run", Simple);
            let unload = sym!("unload_game", Simple);
            let load_game = sym!("load_game", unsafe extern "C" fn(*const Info) -> bool);
            let size = sym!("serialize_size", unsafe extern "C" fn() -> usize);
            let save = sym!("serialize", unsafe extern "C" fn(*mut u8, usize) -> bool);
            let load = sym!(
                "unserialize",
                unsafe extern "C" fn(*const u8, usize) -> bool
            );
            sym!(
                "set_environment",
                unsafe extern "C" fn(extern "C" fn(u32, *mut c_void) -> bool)
            )(environment);
            sym!("set_input_poll", unsafe extern "C" fn(extern "C" fn()))(poll);
            sym!(
                "set_input_state",
                unsafe extern "C" fn(extern "C" fn(u32, u32, u32, u32) -> i16)
            )(input);
            sym!(
                "set_video_refresh",
                unsafe extern "C" fn(extern "C" fn(*const c_void, u32, u32, usize))
            )(video);
            sym!(
                "set_audio_sample_batch",
                unsafe extern "C" fn(extern "C" fn(*const i16, usize) -> usize)
            )(audio);
            KEYS.set(0);
            SCREEN.set((ptr::null(), 0));
            RAM.set([ptr::null(); 2]);
            init();
            // mGBA 0.10.5 copies this buffer, fills save RAM with FF, and uses HLE BIOS.
            if !load_game(&Info {
                path: c"input.gba".as_ptr(),
                data: rom.as_ptr(),
                size: rom.len(),
                meta: ptr::null(),
            }) {
                deinit();
                return Err("not a GBA image".into());
            }
            let core = Self {
                run,
                unload,
                deinit,
                size,
                save,
                load: Some(load),
                _lib: lib,
                _local: PhantomData,
            };
            if RAM.get().iter().any(|p| p.is_null()) {
                return Err("core did not map GBA work RAM".into());
            }
            Ok(core)
        }
    }
    pub fn frame(&mut self, keys: u16) {
        KEYS.set(keys);
        unsafe { (self.run)() }
    }
    fn bank(&self, i: usize) -> &[u8] {
        // Only read between runs. The slice cannot outlive the core or cross a mutable call.
        unsafe { slice::from_raw_parts(RAM.get()[i], SIZES[i]) }
    }
    pub fn read(&self, addr: u32, n: usize) -> Result<u32> {
        let i = match addr >> 24 {
            2 => 0,
            3 => 1,
            _ => return Err("not a RAM address".into()),
        };
        let a = (addr & 0xffffff) as usize;
        if !matches!(n, 1 | 2 | 4) {
            return Err("invalid read width".into());
        }
        let mut b = [0; 4];
        b[..n].copy_from_slice(self.bank(i).get(a..a + n).ok_or("outside RAM")?);
        Ok(u32::from_le_bytes(b))
    }
    fn screen(&self) -> Result<(&'static str, usize, *const u8, usize)> {
        let (p, pitch) = SCREEN.get();
        let (format, width) = match FORMAT.get() {
            0 => ("rgb555le", 480),
            1 => ("bgr0", 960),
            2 => ("rgb565le", 480),
            _ => return Err("unknown pixel format".into()),
        };
        if p.is_null() || pitch < width {
            return Err("no screen".into());
        }
        Ok((format, width, p, pitch))
    }
    pub fn record_audio(&mut self) {
        SOUND.set(Some(Vec::with_capacity(2048)));
    }
    pub fn drain_audio(&self, pcm: &mut Vec<u8>) {
        SOUND.with_borrow_mut(|dst| {
            if let Some(buf) = dst {
                pcm.extend(buf.drain(..).flat_map(i16::to_le_bytes));
            }
        });
    }
    pub fn video_format(&self) -> Result<&'static str> {
        Ok(self.screen()?.0)
    }
    pub fn pixels(&self, out: &mut impl std::io::Write) -> Result<()> {
        let (_, width, p, pitch) = self.screen()?;
        for y in 0..160 {
            // Read visible pixels only, between calls to the pinned core.
            out.write_all(unsafe { slice::from_raw_parts(p.add(y * pitch), width) })?;
        }
        Ok(())
    }
    /// Run every input, optionally dropping displayed frames for faster viewing.
    /// The seek is a headless boot and replay, never a savestate load.
    pub fn watch(&mut self, keys: &[u16], from: usize, speed: usize) -> Result<()> {
        use std::{
            io::BufWriter,
            process::{Command, Stdio},
        };
        if !(1..=256).contains(&speed) || from >= keys.len() {
            return Err("expected a valid starting frame and speed 1..256".into());
        }
        for &k in &keys[..=from] {
            self.frame(k)
        }
        let format = self.screen()?.0;
        let mut player = Command::new("ffplay")
            .args([
                "-v",
                "error",
                "-autoexit",
                "-f",
                "rawvideo",
                "-pixel_format",
                format,
                "-video_size",
                "240x160",
                "-framerate",
                "262144/4389",
                "-vf",
                "scale=720:480:flags=neighbor",
                "-window_title",
                "Super Kaizo IronMON | controller replay",
                "-i",
                "pipe:0",
            ])
            .stdin(Stdio::piped())
            .spawn()?;
        let mut input =
            BufWriter::with_capacity(240 * 160 * 4, player.stdin.take().ok_or("no player stdin")?);
        let show = (|| -> Result<()> {
            self.pixels(&mut input)?;
            for chunk in keys[from + 1..].chunks(speed) {
                for &k in chunk {
                    self.frame(k)
                }
                self.pixels(&mut input)?;
            }
            // Hold the last image, without advancing the cartridge any further.
            for _ in 0..120 {
                self.pixels(&mut input)?;
            }
            std::io::Write::flush(&mut input)?;
            Ok(())
        })();
        drop(input);
        if !player.wait()?.success() {
            return Err("ffplay failed".into());
        }
        show?;
        println!(
            "{} frames from power-on, WRAM {}",
            keys.len(),
            self.fingerprint()
        );
        Ok(())
    }
    pub fn screenshot(&self, path: &std::path::Path) -> Result<()> {
        use std::process::{Command, Stdio};
        let format = self.screen()?.0;
        let mut enc = Command::new("ffmpeg")
            .args([
                "-v",
                "error",
                "-y",
                "-f",
                "rawvideo",
                "-s",
                "240x160",
                "-pix_fmt",
                format,
                "-i",
                "-",
                "-frames:v",
                "1",
                "-vf",
                "scale=480:320:flags=neighbor",
                "-threads",
                "1",
            ])
            .arg(path)
            .stdin(Stdio::piped())
            .spawn()?;
        {
            let mut input = enc.stdin.take().ok_or("ffmpeg stdin")?;
            self.pixels(&mut input)?;
        }
        if !enc.wait()?.success() {
            return Err("screenshot failed".into());
        }
        Ok(())
    }
    pub fn fingerprint(&self) -> String {
        digest(&[self.bank(0), self.bank(1)].concat())
    }
    pub fn snapshot(&mut self) -> Result<Snapshot> {
        unsafe {
            let n = (self.size)();
            if !(1..=4_194_304).contains(&n) {
                return Err("bad state size".into());
            }
            let mut b = vec![0; n];
            if !(self.save)(b.as_mut_ptr(), n) {
                return Err("snapshot failed".into());
            }
            Ok(Snapshot(b))
        }
    }
    /// A forward-only authoring session gives up its restore capability before input.
    pub fn forward_only(&mut self) {
        self.load = None;
    }
    pub fn restore(&mut self, s: &Snapshot) -> Result<()> {
        let load = self.load.ok_or("forward-only session cannot restore")?;
        if !unsafe { load(s.0.as_ptr(), s.0.len()) } {
            return Err("restore failed".into());
        }
        Ok(())
    }
}
