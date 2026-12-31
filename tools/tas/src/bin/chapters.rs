//! Use the audit timestamps to make a plain-text chapter list for video players.
use std::{collections::BTreeMap, env, fs};
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let path = env::args().nth(1).ok_or("chapters EVENTS.tsv")?;
    let events = fs::read_to_string(path)?;
    let mut by_frame = BTreeMap::new();
    let mut seen = std::collections::BTreeSet::new();
    by_frame.insert(0, "Power-on and setup");
    for line in events.lines() {
        let fields = line.split('\t').collect::<Vec<_>>();
        let [frame, kind, id, ..] = fields[..] else {
            continue;
        };
        let label = match (kind, id) {
            ("map", "4.3") => "Oak’s lab — Lapras",
            ("map", "6.2") => "Pewter Gym — Brock",
            ("map", "1.1") => "Mt. Moon",
            ("trainer", "333") => "Cerulean rival and Nugget Bridge",
            ("map", "7.5") => "Cerulean Gym — Misty",
            ("map", "1.4") => "S.S. Anne",
            ("map", "9.6") => "Vermilion Gym — Lt. Surge",
            ("map", "1.81") => "Rock Tunnel",
            ("map", "1.88") => "Pokémon Tower rival",
            ("map", "10.16") => "Celadon Gym — Erika",
            ("map", "1.42") => "Rocket Hideout",
            ("map", "1.90") => "Return to Pokémon Tower",
            ("map", "1.63") => "Safari Zone",
            ("safari-ball", _) => "The Crawdaunt pivot",
            ("map", "14.2") => "Fighting Dojo",
            ("map", "1.47") => "Silph Co.",
            ("map", "14.3") => "Saffron Gym — Sabrina",
            ("map", "11.3") => "Fuchsia Gym — Koga",
            ("map", "1.59") => "Pokémon Mansion",
            ("map", "12.0") => "Cinnabar Gym — Blaine",
            ("map", "5.1") => "Viridian Gym — Giovanni",
            ("map", "1.39") => "Victory Road",
            ("map", "1.75") => "Elite Four — Lorelei",
            ("map", "1.76") => "Bruno",
            ("map", "1.77") => "Agatha",
            ("map", "1.78") => "Lance",
            ("map", "1.79") => "Champion",
            ("map", "1.80") => "Hall of Fame",
            _ => continue,
        };
        if seen.insert(label) {
            by_frame.insert(frame.parse::<u64>()?, label);
        }
    }
    if by_frame.len() != 29 {
        return Err(format!("unexpected chapter count {}", by_frame.len()).into());
    }
    for (frame, label) in by_frame {
        let t = (frame * 4389 / 262144).saturating_sub(1);
        println!("{:02}:{:02}:{:02} {label}", t / 3600, t / 60 % 60, t % 60);
    }
    Ok(())
}
