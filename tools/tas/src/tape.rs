//! Edit controller tapes without loading a cartridge or an emulator. All frame
//! numbers are zero-based, end-exclusive. Cuts can fall inside a mash.
use crate::{Result, digest, movie, new_file};
use std::{fmt::Write, fs};

pub fn expand(src: &str) -> Result<Vec<u16>> {
    let mut keys = Vec::new();
    for (line, row) in src.lines().enumerate() {
        let fields: Vec<_> = row.split_whitespace().collect();
        let [op @ ("hold" | "mash"), n, buttons] = fields[..] else {
            return Err(
                format!("expected unbranched controller input at line {}", line + 1).into(),
            );
        };
        let mask = movie::key(buttons)?;
        let n = n.parse::<usize>()?;
        if n == 0 || n > 10_000_000 - keys.len() {
            return Err("bad run length".into());
        }
        keys.extend((0..n).map(|i| if op == "mash" && i % 2 == 1 { 0 } else { mask }));
    }
    if keys.is_empty() {
        return Err("empty tape".into());
    }
    Ok(keys)
}

pub fn encode(inputs: &[u16]) -> String {
    let mut text = String::new();
    let mut i = 0;
    while i < inputs.len() {
        let k = inputs[i];
        let rest = &inputs[i..];
        let reps = rest.iter().take_while(|&&x| x == k).count();
        let taps = if k == 0 || reps > 1 {
            0
        } else {
            rest.iter()
                .enumerate()
                .take_while(|&(j, &x)| x == if j % 2 == 0 { k } else { 0 })
                .count()
        };
        let (op, n) = if taps >= 4 {
            ("mash", taps)
        } else {
            ("hold", reps)
        };
        writeln!(text, "{op} {n} {}", movie::name(k)).unwrap();
        i += n;
    }
    text
}

pub fn hash(keys: &[u16]) -> String {
    digest(
        &keys
            .iter()
            .flat_map(|k| k.to_le_bytes())
            .collect::<Vec<_>>(),
    )
}

pub fn join(out: &str, pieces: &[&str]) -> Result<()> {
    let mut keys = Vec::new();
    for piece in pieces {
        let mut fields = piece.rsplitn(3, ':');
        let to = fields.next().unwrap();
        let from = fields
            .next()
            .ok_or("expected FILE:FROM:TO")?
            .parse::<usize>()?;
        let src = expand(&fs::read_to_string(
            fields.next().ok_or("expected FILE:FROM:TO")?,
        )?)?;
        let to = if to == "end" { src.len() } else { to.parse()? };
        if from >= to || to > src.len() || to - from > 10_000_000 - keys.len() {
            return Err("invalid segment".into());
        }
        keys.extend_from_slice(&src[from..to]);
    }
    let text = encode(&keys);
    if expand(&text)? != keys {
        return Err("tape edit failed round trip".into());
    }
    println!(
        "{} frames; SHA-256 of u16 LE masks {}",
        keys.len(),
        hash(&keys)
    );
    new_file(out, text.as_bytes())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn nested_cuts_and_untrusted_tapes() {
        let samples = expand("mash 7 A\nhold 3 Right+B\nhold 1 -\nmash 4 Start\n").unwrap();
        assert_eq!(samples[..4], [256, 0, 256, 0]);
        for i in 0..samples.len() {
            for j in i + 1..=samples.len() {
                assert_eq!(expand(&encode(&samples[i..j])).unwrap(), samples[i..j]);
            }
        }
        for bad in [
            "",
            "hold 0 -",
            "hold 10000001 -",
            "hold 2 Down+Up",
            "search 3 A",
            "mash 1 Start+Select+A+B",
        ] {
            assert!(expand(bad).is_err())
        }
    }
}
