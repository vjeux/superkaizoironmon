//! Read the full fixed opponent book, with an AI move forecast for a specified
//! starting matchup. These probabilities are not observations of game RNG.
#[path = "../mind.rs"]
mod mind;
#[path = "../rom.rs"]
#[allow(dead_code)]
mod rom;
#[path = "../scout.rs"]
#[allow(dead_code)]
mod scout;
use crate::{
    mind::{Context, Info},
    rom::Rom,
    scout::Actor,
};
use std::{env, fs};
type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;
fn main() -> Result<()> {
    let a = env::args().skip(1).collect::<Vec<_>>();
    if a.len() < 3 {
        return Err("atlas ROM LEAD_ID LEVEL [TRAINER...]".into());
    }
    let data = fs::read(&a[0])?;
    let r = Rom::open(&data)?;
    let lead = r.species(a[1].parse()?)?;
    let l = a[2].parse()?;
    let me = Actor::new(&lead, l, 15, lead.abilities[0]);
    let mut p = Info::fresh(me);
    p.possibilities = lead.abilities;
    let ids = if a.len() == 3 {
        (1..=742).collect()
    } else {
        a[3..]
            .iter()
            .map(|x| x.parse())
            .collect::<std::result::Result<Vec<usize>, _>>()?
    };
    let mut n = 0;
    let mut t = 0;
    let mut omitted = vec![];
    println!(
        "trainer\tflags\tbag\tposition\tfoe\tlevel\tstats\tability\theld\txp\testimated_move_weights_if_attacking"
    );
    for id in ids {
        let ai = mind::flags(&r, id);
        let team = match mind::squad(&r, id) {
            Ok(x) => x,
            Err(e) if a.len() == 3 && e.to_string().contains("expected Smart AI") => {
                omitted.push(id);
                continue;
            }
            Err(e) => return Err(e),
        };
        t += 1;
        for (i, (f, e)) in team.iter().enumerate() {
            let mut q = Info::fresh(*e);
            q.reserves = (team.len() - i - 1) as u32;
            let ctx = Context {
                side: [p, q],
                moves: &f.moves,
                pp: [1; 4],
                ai,
                turn: 0,
                weather: 0,
            };
            let prob = mind::forecast(&r, &ctx, if a.len() == 3 { 16 } else { 256 })?;
            let options = f
                .moves
                .iter()
                .enumerate()
                .map(|(j, m)| format!("{}:{:.2}%", m.name, 100. * prob[j]))
                .collect::<Vec<_>>()
                .join("/");
            println!(
                "{id}\t{ai:x}\t{:?}\t{}\t{}\t{}\t{:?}\t{}\t{}\t{}\t{options}",
                mind::bag(&r, id),
                i + 1,
                f.species.name,
                f.level,
                e.stats,
                r.ability(e.ability)?,
                f.item,
                mind::exp(&r, f)
            );
            n += 1
        }
    }
    eprintln!(
        "{t} trainers {n} foes vs {} L{l} @ {} XP — excluded records without Smart AI or an active party: {omitted:?}",
        lead.name,
        mind::threshold(&r, lead.id, l)
    );
    Ok(())
}
