//! Coarse host-only sampling for single-threaded, finished tape replays.
//! Uses glibc's process-wide ITIMER_PROF, not perf_event or the guest clock.
use crate::Result;
use std::{collections::BTreeMap, fs, path::Path, process::Command};

unsafe extern "C" {
    fn profil(buf: *mut u16, bytes: usize, offset: usize, scale: u32) -> i32;
}

pub struct Samples {
    active: bool,
    bins: Vec<u16>,
    offset: usize,
    symbols: Vec<(usize, usize, String)>,
}

fn family(name: &str) -> &str {
    if name.starts_with("loop_") {
        return "ARM whole loops";
    }
    if name.starts_with("jit_Arm_") {
        return "ARM hot pages";
    }
    if name.starts_with("jit_Thumb_") {
        return "Thumb hot pages";
    }
    if name.starts_with("_ARMInstruction") {
        return "ARM ISA";
    }
    if name.starts_with("_ThumbInstruction") {
        return "Thumb ISA";
    }
    name.split('.').next().unwrap_or("?")
}

impl Samples {
    pub fn start(so: &str) -> Result<Option<Self>> {
        if std::env::var_os("SKIM_HOST_SAMPLE").is_none() {
            return Ok(None);
        }
        let so = Path::new(so).canonicalize()?;
        let maps = fs::read_to_string("/proc/self/maps")?;
        let line = maps
            .lines()
            .find(|l| l.contains("r-xp") && l.ends_with(so.to_string_lossy().as_ref()))
            .ok_or("can't locate executable mapping")?;
        let mut fields = line.split_whitespace();
        let (lo, hi) = fields
            .next()
            .ok_or("mapping range")?
            .split_once('-')
            .ok_or("mapping end")?;
        let lo = usize::from_str_radix(lo, 16)?;
        let hi = usize::from_str_radix(hi, 16)?;
        let offset = usize::from_str_radix(fields.nth(1).ok_or("mapping offset")?, 16)?;
        let nm = Command::new("nm")
            .args(["-nS", "--defined-only", "--"])
            .arg(so)
            .output()?;
        if !nm.status.success() {
            return Err("nm failed".into());
        }
        let mut symbols = vec![];
        for line in std::str::from_utf8(&nm.stdout)?.lines() {
            let mut words = line.split_whitespace();
            if let (Some(at), Some(size), Some("t" | "T"), Some(name)) =
                (words.next(), words.next(), words.next(), words.next())
            {
                symbols.push((
                    usize::from_str_radix(at, 16)?,
                    usize::from_str_radix(size, 16)?,
                    family(name).to_owned(),
                ));
            }
        }
        if symbols.is_empty() {
            return Err("need unstripped shared library".into());
        }
        let mut bins = vec![0; (hi - lo).div_ceil(2)];
        // SAFETY: the backing allocation does not move and stays exclusively
        // owned by the sampler until SIGPROF sampling is disabled below.
        if unsafe { profil(bins.as_mut_ptr(), bins.len() * 2, lo, 65536) } != 0 {
            return Err(std::io::Error::last_os_error().into());
        }
        Ok(Some(Self {
            active: true,
            bins,
            offset,
            symbols,
        }))
    }
    fn stop(&mut self) {
        if !self.active {
            return;
        }
        self.active = false;
        // SAFETY: glibc accepts a null buffer to disarm the sampler. Never
        // return the allocation to the allocator while it might be active.
        if unsafe { profil(std::ptr::null_mut(), 0, 0, 0) } != 0 {
            std::process::abort();
        }
    }
    pub fn report(mut self) -> Result<()> {
        self.stop();
        let mut count = BTreeMap::<&str, u64>::new();
        for (i, &hits) in self.bins.iter().enumerate().filter(|(_, n)| **n > 0) {
            if hits == u16::MAX {
                return Err("saturated sample bin, shorten replay".into());
            }
            let pc = self.offset + 2 * i;
            let idx = self.symbols.partition_point(|s| s.0 <= pc);
            let family = self.symbols[..idx]
                .last()
                .filter(|s| pc - s.0 < s.1)
                .map(|s| s.2.as_str())
                .unwrap_or("unknown");
            *count.entry(family).or_default() += u64::from(hits);
        }
        let total = count.values().sum::<u64>();
        if total == 0 {
            return Err("no core samples, use a longer tape".into());
        }
        let mut sorted = count.into_iter().collect::<Vec<_>>();
        sorted.sort_unstable_by_key(|&(_, n)| std::cmp::Reverse(n));
        eprintln!("{total} in-core samples (not wall-time percentages)");
        for (name, n) in sorted.iter().take(24) {
            eprintln!("{:5.1}% {n:6} {name}", 100. * *n as f64 / total as f64);
        }
        Ok(())
    }
}
impl Drop for Samples {
    fn drop(&mut self) {
        self.stop();
    }
}
