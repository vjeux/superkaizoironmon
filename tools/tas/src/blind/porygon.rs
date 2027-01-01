//! Exact extension of #141709 at the Celadon gym. The seventh trainer
//! moved into the aisle. No step or decision from before the stop is editable.
use super::*;

pub(crate) fn resume(clean: &str) -> Result<()> {
    let old = "../coached141709";
    let cart = fs::read(clean)?;
    let source = fs::read_to_string(format!("{old}/000001.route"))?;
    let prior = fs::read_to_string(format!("{old}/results.tsv"))?;
    let checks = fs::read(format!("{old}/reference.check"))?;
    if !crate::coach::active()
        || digest(&cart) != STOCK
        || std::env::var_os("SKIM_RUN").is_some()
        || digest(source.as_bytes())
            != "8707d29eb26dccf53d97f99d58b146258f13bc06ae6acf149dbdfe146f34d427"
        || digest(prior.as_bytes())
            != "58669b5829730a47fffbf3d2b49a7c642c63876c5fa7cfa70f326aae2ea9e4ea"
        || digest(&checks) != "4abe437449886c1ad5754b8ebdad25591dce597167b1313275451e3b57a4c014"
        || fs::read(format!("{old}/native.check"))? != checks
        || digest(&fs::read(format!("{old}/000001.log"))?)
            != "6cc2909907c1689c36875449512374ebbc301352bb802c6e815e9d9721b8c245"
        || digest(&fs::read("draws.tsv")?)
            != "15b80379340431d24c5a0ea6298b3733b22a0ab210f00ee3d6752ba4ada9c0b0"
        || fs::read(format!("{old}/000001.start"))? != b"231"
        || fs::read_to_string(format!("{old}/000001.result"))?
            != "frames=449480 wins=74 status=t5,4: no path from (5, 6) to t(5, 4), tile (0, 3, 0)"
    {
        return Err("not the Celadon gym path interruption".into());
    }
    let log = fs::read_to_string(format!("{old}/decisions.txt"))?;
    let (_, gym) = log
        .split_once("battle trainer wins=67 map=10016 ")
        .ok_or("missing Celadon entrance")?;
    if gym.lines().filter(|s| *s == "Trainer defeated.").count() != 7
        || !gym.contains("PLAYER DEFEATED WRITER JASMINE!")
    {
        return Err("seven gym victories not attested".into());
    }
    let (mut c, h) = start("./core.so", "adapter/game.gba")?;
    if h != "SKIM1 60d91c1cf4412ac8d31e68cd6b521d9a29240dac22b40b13136b0032b77eae72 a6166491282a490e4a1544544616675208d493ceace4d7cc5fb987203d2280b4"
    {
        return Err("wrong Celadon replay core or game".into());
    }
    c.forward_only();
    let inputs = crate::tape::expand(&source)?;
    let committed = fs::read(format!("{old}/committed.keys"))?;
    if inputs.len() != 449480
        || committed.len() != 448291 * 2
        || !inputs
            .iter()
            .flat_map(|k| k.to_le_bytes())
            .take(committed.len())
            .eq(committed)
    {
        return Err("changed Porygon2 commitments".into());
    }
    for (i, &key) in inputs.iter().enumerate() {
        c.frame(key);
        if (i + 1) % 128 == 0 {
            crate::speed::mirror::send(&inputs[..=i]);
        }
        if i >= 448290 && c.read(0x20242da, 2)? == 0 {
            return Err("prior gym faint".into());
        }
    }
    if c.fingerprint() != "3e974329d078975e29ad8dedd6f90f262a9aa177c22efb9030dc6e9720ec4729" {
        return Err("wrong Celadon interruption fingerprint".into());
    }
    let rom = Rom::open(&cart)?;
    let starter = (277..=411)
        .find(|&i| rom.species(i).is_ok_and(|s| s.name == "WHISCASH"))
        .ok_or("missing starter")?;
    if rom.species(233)?.name != "PORYGON2" {
        return Err("wrong public species table".into());
    }
    let mut p = Play {
        c,
        inputs,
        cart,
        straight: Some(Policy {
            blind: Some(Blind {
                wins: 74,
                pewter_wins: 2,
                cerulean_wins: 3,
                vermilion_wins: 4,
                celadon_wins: 7,
                runners: vec![starter, 233],
                pivoted: true,
                must_pivot: true,
                route_balls: true,
                bought_balls: 6,
                rescue_throws: 1,
                ..Default::default()
            }),
            ..Default::default()
        }),
    };
    p.expect_party(2)?;
    if p.map() != 10016
        || p.pos() != (5, 6)
        || p.locked()
        || p.r(p.sb() + 0xfe4, 1) != 7
        || p.r(0x20242d8, 1) != 50
        || p.r(0x20242dc, 2) != 195
    {
        return Err("not the free Celadon aisle after Clefable".into());
    }
    new_file("000001.start", b"231")?;
    let res = (|| -> Result<()> {
        let (_, path) = include_str!("../../../../routes/blind/erika.inputs")
            .split_once("t7,4 done t6,4 done badge:0f ")
            .ok_or("missing Erika checkpoint")?;
        p.fixed("t6,4 done badge:0f")?;
        if p.blind_mut().celadon_wins != 8 {
            return Err("unverified Celadon clear".into());
        }
        p.fixed(path)?;
        p.late_game()
    })();
    write_extension(p, &source, &prior, res)
}
