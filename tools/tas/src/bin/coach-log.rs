//! Export only the public decision points, not raw game dialogue or files.
//! Check saved key prefixes against the final movie before publishing logs.
use std::{env, fs, io::Write, path::Path};
#[path = "coach-log/audit.rs"]
mod audit;
#[path = "coach-log/reflect.rs"]
mod reflect;
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args = env::args().skip(1).collect::<Vec<_>>();
    let (dir, out, review) = match args.as_slice() {
        [dir, mode, _, _] if mode=="file"=>(dir,None,None),
        [dir, mode] if mode=="what-if"=>(dir,None,None),
        [dir, mode,_] if mode=="reflect"=>(dir,None,None),
        [dir, out] => (dir, Some(out), None),
        [dir] => (dir, None, None),
        [dir, mode, lesson, change, test] if mode == "review" => {
            (dir, None, Some([lesson, change, test]))
        }
        _ => return Err("coach-log FINISHED_DIR [NEW_FILE | what-if | reflect FILE.tsv | review EVIDENCE CHANGE CHECK]".into()),
    };
    let d = Path::new(&dir);
    // A stopped menu can contain a second rendering of the prompt in the
    // diagnostic. Do not export that diagnostic verbatim or turn the stop
    // into a loss. Validate its original journal suffix before truncation.
    let mut end = fs::read_to_string(d.join("000001.result"))?;
    let restricted_end = end.contains('\n') && end.contains("no permitted actions: battle ");
    if restricted_end {
        if out.is_none()
            || !fs::read_to_string(d.join("decisions.txt"))?.ends_with(&format!("ended: {end}\n"))
        {
            return Err("invalid interrupted menu".into());
        }
        end.truncate(
            end.find("no permitted actions: battle ").unwrap() + "no permitted actions".len(),
        );
    }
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
        if restricted_end && line.starts_with("ended: ") {
            summary.push_str(&format!("ended: {end}\n"));
            break;
        }
        if let Some(pair) = line.strip_prefix('#').and_then(|l| l.split_once(" frame ")) {
            num += 1;
            let now = pair.1.parse::<usize>()?;
            if open || pair.0.parse::<usize>()? != num || now < last {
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
            "Tempo prior ",
            "Checkpoint: ",
            "Safari: ",
            "Tree: ",
            "Alternative: ",
            "Exposure: ",
            "item",
            "wild ",
        ]
        .iter()
        .any(|prefix| line.starts_with(prefix))
            && !line.contains(" | map ")
        {
            continue;
        }
        // Old journals can contain a sleep counter in the low three bits.
        // Export a boolean asleep badge instead; never rewrite the original.
        let mut sanitized = line.trim_end().to_owned();
        if (line.starts_with("battle ") || line.starts_with("wild ") || line.contains(" | map "))
            && let Some(at) = line.find("status=").or_else(|| line.find("status "))
        {
            let pos = at + 7;
            if let Some(bits) = line
                .get(pos..pos + 2)
                .and_then(|s| u8::from_str_radix(s, 16).ok())
                && bits & 7 != 0
            {
                sanitized.replace_range(pos..pos + 2, &format!("{:02x}", (bits & 0xf8) | 1));
            }
        }
        summary.push_str(&sanitized);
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
    let report = audit::audit(&text).report();
    println!("{num} decisions, {last} prefix masks checked, {frames} total frames\n{report}");
    if let [_, mode, root, number] = args.as_slice()
        && mode == "file"
    {
        let number = number.parse::<usize>()?;
        let root = Path::new(root);
        let ledger = root.join("coached.tsv");
        let data = fs::read_to_string(&ledger)?;
        if number != data.lines().count() + 1 {
            return Err("not the next coached game".into());
        }
        let row = fs::read_to_string(d.join("results.tsv"))?;
        let rest = row
            .trim_end()
            .strip_prefix("1\t")
            .ok_or("not a single game")?;
        if row.lines().count() != 1
            || !rest.ends_with(&end)
            || data
                .lines()
                .any(|l| l.split('\t').nth(1) == rest.split('\t').next())
        {
            return Err("duplicate or incomplete game".into());
        }
        let verified = fs::read_to_string(d.join("reference.check"))?;
        if !verified
            .lines()
            .last()
            .is_some_and(|l| l.starts_with(&format!("end {frames} ")))
            || verified != fs::read_to_string(d.join("native.check"))?
        {
            return Err("mismatched or missing stock replay".into());
        }
        let refs = fs::read_to_string(d.join("reflection.tsv"))?;
        reflect::validate(&summary, &refs)?;
        let notes = fs::read_to_string(d.join("review.txt"))?;
        if !notes.starts_with(&format!("{end}\n")) || !notes.contains("\nCheck: ") {
            return Err("review missing".into());
        }
        for (name, contents) in [
            (format!("coach-{number:02}.route"), &route),
            (format!("coach-{number:02}.txt"), &summary),
            (format!("what-if-{number:02}.tsv"), &refs),
        ] {
            let path = root.join(name);
            if path.exists() {
                if fs::read_to_string(&path)? != *contents {
                    return Err("conflicting published evidence".into());
                }
            } else {
                fs::File::create_new(path)?.write_all(contents.as_bytes())?;
            }
        }
        let mut f = fs::OpenOptions::new().append(true).open(ledger)?;
        writeln!(f, "{number}\t{rest}")?;
        f.sync_all()?;
        println!("game {number} reviewed; native and stock checks match");
    }
    if let Some(out) = out {
        let mut f = fs::File::create_new(out)?;
        f.write_all(summary.as_bytes())?;
    }
    if args.get(1).is_some_and(|x| x == "what-if") {
        print!("{}", reflect::worksheet(&summary)?);
    }
    if let [_, mode, path] = args.as_slice()
        && mode == "reflect"
    {
        let rows = fs::read_to_string(path)?;
        let checked = reflect::validate(&summary, &rows)?;
        let mut report = fs::File::create_new(d.join("reflection.tsv"))?;
        report.write_all(rows.as_bytes())?;
        report.sync_all()?;
        println!("{checked} decisions covered by what-if review");
    }
    if let Some(fields) = review {
        reflect::validate(
            &summary,
            &fs::read_to_string(d.join("reflection.tsv"))
                .map_err(|_| "complete the what-if step before signing the review")?,
        )?;
        if !fs::read_to_string(d.join("results.tsv"))?
            .trim_end()
            .ends_with(&end)
        {
            return Err("batch not finalized".into());
        }
        if fields
            .iter()
            .any(|s| s.trim().len() < 10 || s.len() > 500 || s.chars().any(char::is_control))
        {
            return Err("expected three substantive one-line entries".into());
        }
        let mut notes = format!("{end}\n{report}\n");
        for (field, value) in ["Evidence", "Change", "Check"].into_iter().zip(fields) {
            notes.push_str(&format!("{field}: {value}\n"));
        }
        let mut f = fs::File::create_new(d.join("review.txt"))?;
        f.write_all(notes.as_bytes())?;
        f.sync_all()?;
    }
    Ok(())
}
