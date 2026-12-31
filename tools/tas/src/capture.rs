//! Lossless, private master from a cold replay. Audio comes from the core's
//! 32768 Hz stereo callback, not a replacement soundtrack.
use crate::{BUTTONS, CART, END, Result, audit::Audit, core::Core, digest, tape};
use std::{
    fs,
    io::{BufWriter, Write},
    os::unix::fs::OpenOptionsExt,
    path::Path,
    process::{Command, Stdio},
};

fn reserve(dir: &Path, n: u64) -> Result<()> {
    let df = Command::new("df").arg("-Pk").arg(dir).output()?;
    if !df.status.success() {
        return Err("could not measure space".into());
    }
    let kb = std::str::from_utf8(&df.stdout)?
        .lines()
        .last()
        .and_then(|s| s.split_whitespace().nth(3))
        .ok_or("no available KiB")?
        .parse::<u64>()?;
    if kb < n * 1024 * 1024 {
        return Err(format!("need at least {n} GiB free").into());
    }
    Ok(())
}

pub fn capture(
    so: &str,
    game: &str,
    route: &str,
    reference: &str,
    out: &str,
    limit: usize,
) -> Result<()> {
    let path = Path::new(out);
    if !(1..=END).contains(&limit) {
        return Err("invalid capture length".into());
    }
    let keys = tape::expand(&fs::read_to_string(route)?)?;
    let rom = fs::read(game)?;
    if keys.len() != END || tape::hash(&keys) != BUTTONS || digest(&rom) != CART {
        return Err("expected the published run and cartridge".into());
    }
    let expected = fs::read_to_string(reference)?;
    let mut marks = expected.lines();
    fs::create_dir(path)?;
    reserve(path, 48)?;
    let mut c = Core::open(so, &rom)?;
    c.record_audio();
    let mut audit = Audit::default();
    let mut pcm = Vec::new();
    let mut samples = 0usize;
    let mut max_skew = 0usize;
    let mut peak = 0u16;
    let mut checks = 0;
    let mut audio = BufWriter::with_capacity(
        1 << 20,
        fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .mode(0o600)
            .open(path.join("audio.s16le"))?,
    );
    let mut child = None;
    let result = (|| -> Result<()> {
        let mut sink = None;
        for (i, &k) in keys[..limit].iter().enumerate() {
            audit.tick(&c, i, k)?;
            c.frame(k);
            let frame = i + 1;
            if frame == 1 {
                let mut encoder = Command::new("ffmpeg")
                    .args([
                        "-nostdin",
                        "-v",
                        "error",
                        "-n",
                        "-f",
                        "rawvideo",
                        "-pixel_format",
                        c.video_format()?,
                        "-video_size",
                        "240x160",
                        "-framerate",
                        "262144/4389",
                        "-i",
                        "pipe:0",
                        "-an",
                        "-filter_threads",
                        "1",
                        "-c:v",
                        "libx264rgb",
                        "-preset",
                        "veryfast",
                        "-crf",
                        "0",
                        "-pix_fmt",
                        "bgr0",
                        "-g",
                        "300",
                        "-threads",
                        "4",
                        "-video_track_timescale",
                        "262144",
                        "-fs",
                        "17179869184",
                    ])
                    .arg(path.join("native.mp4"))
                    .stdin(Stdio::piped())
                    .spawn()?;
                sink = Some(BufWriter::with_capacity(
                    240 * 160 * 4,
                    encoder.stdin.take().ok_or("missing FFmpeg stdin")?,
                ));
                child = Some(encoder);
            }
            c.pixels(sink.as_mut().unwrap())?;
            pcm.clear();
            c.drain_audio(&mut pcm);
            samples += pcm.len() / 4;
            let skew = samples.abs_diff((frame * 4389 + 4) / 8);
            max_skew = max_skew.max(skew);
            if skew > 16384 || samples > 500_000_000 {
                return Err(
                    format!("audio timing error at {frame}: {samples} stereo frames").into(),
                );
            }
            peak = peak.max(
                pcm.chunks_exact(2)
                    .map(|p| i16::from_le_bytes([p[0], p[1]]).unsigned_abs())
                    .max()
                    .unwrap_or(0),
            );
            audio.write_all(&pcm)?;
            if frame.is_multiple_of(600) || frame == END {
                if marks.next() != Some(&format!("@ {frame} {}", c.fingerprint())) {
                    return Err(format!("replay desync at {frame}").into());
                }
                checks += 1;
            }
            if frame.is_multiple_of(30000) {
                reserve(path, 30)?;
            }
        }
        if peak == 0 || max_skew > 4096 {
            return Err("silent or out-of-sync audio".into());
        }
        if limit == END {
            if marks.next().is_some() {
                return Err("trailing checkpoints".into());
            }
            audit.victory(&c)?;
        }
        sink.as_mut().unwrap().flush()?;
        audio.flush()?;
        Ok(())
    })();
    if let Some(mut child) = child
        && !child.wait()?.success()
    {
        return Err("FFmpeg capture failed".into());
    }
    result?;
    let probe = Command::new("ffprobe")
        .args([
            "-v",
            "error",
            "-select_streams",
            "v:0",
            "-show_entries",
            "stream=nb_frames",
            "-of",
            "csv=p=0",
        ])
        .arg(path.join("native.mp4"))
        .output()?;
    if !probe.status.success() {
        return Err(format!("ffprobe failed: {}", String::from_utf8_lossy(&probe.stderr)).into());
    }
    if std::str::from_utf8(&probe.stdout)?
        .trim()
        .parse::<usize>()?
        != limit
    {
        return Err("wrong frame count in master".into());
    }
    let report = format!(
        "frames={limit} audio_frames={samples} peak={peak} max_skew_samples={max_skew} checkpoints={checks} final_wram={}\n",
        c.fingerprint()
    );
    if limit == END {
        fs::write(path.join("events.tsv"), audit.finish()?)?;
    }
    fs::write(path.join("verified.txt"), &report)?;
    print!("{report}");
    Ok(())
}
