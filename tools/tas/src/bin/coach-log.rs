//! Export only the public decision points, not raw game dialogue or files.
//! Check saved key prefixes against the final movie before publishing logs.
use std::{env, fs, io::Write, path::Path};
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let [dir, out]: [String; 2] = env::args()
        .skip(1)
        .collect::<Vec<_>>()
        .try_into()
        .map_err(|_| "coach-log FINISHED_DIR NEW_FILE")?;
    let d = Path::new(&dir);
    let end = fs::read_to_string(d.join("000001.result"))?;
    let key = fs::read(d.join("committed.keys"))?;
    let route = fs::read_to_string(d.join("000001.route"))?;
    let mut frames = 0;
    for row in route.lines() {
        let mut fields = row.split_ascii_whitespace();
        let kind = fields.next().ok_or("kind")?;
        let n = fields.next().ok_or("count")?.parse::<usize>()?;
        let mut mask = 0u16;
        for button in fields.next().ok_or("buttons")?.split('+') {
            mask |= match button {
                "-" => 0,
                "B" => 1,
                "Select" => 4,
                "Start" => 8,
                "Up" => 16,
                "Down" => 32,
                "Left" => 64,
                "Right" => 128,
                "A" => 256,
                "L" => 1024,
                "R" => 2048,
                _ => return Err("unknown button".into()),
            };
        }
        if !matches!(kind, "hold" | "mash") || fields.next().is_some() || n == 0 {
            return Err("expected a pure input route".into());
        }
        for i in 0..n {
            let k = if kind == "mash" && i % 2 == 1 {
                0
            } else {
                mask
            };
            if frames * 2 < key.len()
                && key.get(frames * 2..frames * 2 + 2) != Some(k.to_le_bytes().as_slice())
            {
                return Err(format!("changed input at {frames}").into());
            }
            frames += 1;
        }
    }
    let text = fs::read_to_string(d.join("decisions.txt"))?;
    let mut open = false;
    let mut num = 0;
    let mut last = 0;
    let mut summary = String::new();
    for line in text.lines() {
        if let Some(pair) = line.strip_prefix('#').and_then(|l| l.split_once(" frame ")) {
            num += 1;
            let now = pair.1.parse::<usize>()?;
            if open || pair.0.parse::<usize>()? != num || now <= last {
                return Err("prompt sequence".into());
            }
            last = now;
            open = true;
        } else if let Some(rest) = line.strip_prefix("commit\t") {
            if !open || rest.split('\t').next().unwrap().parse::<usize>()? != num {
                return Err("commit sequence".into());
            }
            open = false;
        } else if ![
            "ended: ",
            "battle ",
            "vs ",
            "legal: ",
            "1: ",
            "2: ",
            "3: ",
            "4: ",
            "level-up: ",
            "Bedroom PC ",
            "item",
            "wild ",
        ]
        .iter()
        .any(|prefix| line.starts_with(prefix))
            && !line.contains(" | map ")
        {
            continue;
        }
        summary.push_str(line.trim_end());
        summary.push('\n');
    }
    if open
        || last * 2 != key.len()
        || last > frames
        || !end.starts_with(&format!("frames={frames} "))
        || !summary.ends_with(&format!("ended: {end}\n"))
    {
        return Err("incomplete tape or journal".into());
    }
    let mut f = fs::File::create_new(out)?;
    f.write_all(summary.as_bytes())?;
    println!("{num} decisions, {last} prefix masks checked, {frames} total frames");
    Ok(())
}
