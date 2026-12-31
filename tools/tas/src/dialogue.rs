//! Player-facing battle text only. A passive replay can also print this
//! stream to diagnose a previous attempt without exposing any hidden data.
use crate::{Result, core::Core, start, tape};
const TEXT: u32 = 0x202298c;
#[derive(Default, Clone)]
pub struct Dialogue {
    last: u32,
    previous: String,
}
impl Dialogue {
    pub fn line(&mut self, c: &Core) -> Result<Option<&str>> {
        // Look at the displayed string, never at the AI's selected move,
        // input buffers, or the parameters of a still-pending message.
        let signature = c.read(TEXT, 4)?
            ^ c.read(TEXT + 8, 4)?.rotate_left(13)
            ^ c.read(TEXT + 16, 4)?.rotate_left(19)
            ^ c.read(TEXT + 20, 4)?.rotate_left(5);
        if signature == self.last {
            return Ok(None);
        }
        self.last = signature;
        let mut line = String::new();
        for i in 0..300 {
            let b = c.read(TEXT + i, 1)? as u8;
            match b {
                255 => break,
                0xbb..=0xd4 => line.push((b - 0xbb + b'A') as char),
                0xd5..=0xee => line.push((b - 0xd5 + b'A') as char),
                0xa1..=0xaa => line.push((b - 0xa1 + b'0') as char),
                0xad => line.push('.'),
                0xae => line.push('-'),
                0xb4 => line.push('\''),
                0xab => line.push('!'),
                0 | 0xfa | 0xfb | 0xfe => line.push(' '),
                _ => (),
            }
        }
        if line.is_empty() || line == self.previous {
            return Ok(None);
        }
        self.previous = line;
        Ok(Some(&self.previous))
    }
}
pub fn replay(rom: &str, path: &str, after: usize) -> Result<()> {
    let inputs = tape::expand(&std::fs::read_to_string(path)?)?;
    let (mut c, _) = start("./core.so", rom)?;
    c.forward_only();
    let mut d = Dialogue::default();
    for (i, k) in inputs.into_iter().enumerate() {
        c.frame(k);
        if i >= after
            && c.read(0x30030f4, 4)? == 0x8011115
            && let Some(line) = d.line(&c)?
        {
            println!("{i}\t{line}");
        }
    }
    Ok(())
}
