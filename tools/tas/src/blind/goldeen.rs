//! The original worker stopped at the move picker: it excluded all of
//! Goldeen's physical attacks even though the runner has only 320 BST.
use super::*;

pub(crate) fn resume(clean: &str) -> Result<()> {
    let old = "../coached161241";
    let cart = fs::read(clean)?;
    let source = fs::read_to_string(format!("{old}/000001.route"))?;
    let prior = fs::read_to_string(format!("{old}/results.tsv"))?;
    let checks = fs::read(format!("{old}/reference.check"))?;
    if !crate::coach::active()
        || digest(&cart) != STOCK
        || std::env::var_os("SKIM_RUN").is_some()
        || digest(source.as_bytes())
            != "29732b800eeca3f915a8e298b0e39865fce5b8e3875b484d437d4be699a5e863"
        || digest(prior.as_bytes())
            != "cbcfaf85b417350f81f34fac416ebb560b9a854814423e801b648a6d1dd7ad58"
        || digest(&checks) != "935256ee997035274dfa8d0e0c3a7bd8c12eab87f7682a846bcf7c1564159db7"
        || fs::read(format!("{old}/native.check"))? != checks
        || digest(&fs::read(format!("{old}/000001.log"))?)
            != "3967e53a23190a4cf9c15bc0907e3216ecfed69816f29e95e319b2826d218d86"
        || digest(&fs::read("draws.tsv")?)
            != "9c7bbe34cac27740b635d069f539a375eb5bb2b4b3a1574649ca71b0d003b8e1"
        || fs::read(format!("{old}/000001.start"))? != b"213"
        || fs::read_to_string(format!("{old}/000001.result"))?
            != "frames=65952 wins=1 status=t47,45: too many turns"
        || digest(&fs::read(format!("{old}/controller"))?)
            != "ae55cfec84cb498c9a9ffcbc6d193819ba1283b5424f380c3bbb286e5ee042b9"
    {
        return Err("not the Goldeen picker interruption".into());
    }
    let (mut c, h) = start("./core.so", "adapter/game.gba")?;
    if h != "SKIM1 84efd323de616d90818ebb477133f1c69e5e75a84ae499f48154226b6da6bb15 a6166491282a490e4a1544544616675208d493ceace4d7cc5fb987203d2280b4"
    {
        return Err("wrong Goldeen replay core or game".into());
    }
    c.forward_only();
    let inputs = crate::tape::expand(&source)?;
    let committed = fs::read(format!("{old}/committed.keys"))?;
    if inputs.len() != 65952
        || committed.len() != 65934 * 2
        || !inputs
            .iter()
            .flat_map(|k| k.to_le_bytes())
            .take(committed.len())
            .eq(committed)
    {
        return Err("changed Goldeen commitments".into());
    }
    for (i, &key) in inputs.iter().enumerate() {
        c.frame(key);
        if (i + 1) % 128 == 0 {
            crate::speed::mirror::send(&inputs[..=i]);
        }
        if i >= 65933 && c.read(MY + 40, 2)? == 0 {
            return Err("prior faint".into());
        }
    }
    if c.fingerprint() != "ab74f6761d0a73c69675564dceecf6271f9cc87cfca462c04bdc04ebd44192e8" {
        return Err("wrong Goldeen interruption fingerprint".into());
    }
    let mut p = Play {
        c,
        inputs,
        cart,
        straight: Some(Policy {
            blind: Some(Blind {
                wins: 1,
                runners: vec![118],
                route_balls: true,
                bought_balls: 6,
                ..Default::default()
            }),
            ..Default::default()
        }),
    };
    if p.map() != 1000
        || p.cb() != 0x8011115
        || !matches!(p.control(), 0x802ea25 | 0x80e799d)
        || p.r(0x2022b4c, 4) & 8 == 0
        || p.r(0x2024029, 1) != 1
        || p.r(p.sb() + 0xfe4, 1) != 0
        || p.r(MY, 2) != 118
        || p.r(0x2023bce, 2) != 0
        || p.r(0x2023bcc, 1) != 2
    {
        return Err("expected the Forest singles move picker".into());
    }
    let (v, _) = p.visible()?;
    if v.hp != 14
        || v.mine.level != 8
        || v.mine.ability != 37
        || v.mine.stats != [30, 14, 19, 4, 11, 9]
        || v.pixels != 37
        || v.foe.name != "BULBASAUR"
        || v.level != 9
        || v.pp != [11, 10, 30, 10]
        || v.moves.each_ref().map(|m| m.id) != [269, 3, 122, 155]
    {
        return Err("wrong public Goldeen menu".into());
    }
    p.blind_mut().notes.incoming = 5;
    new_file("000001.start", b"213")?;
    let res = (|| -> Result<()> {
        p.settle(false)?;
        if p.blind_mut().wins != 2 {
            return Err("first Forest victory not confirmed".into());
        }
        let (_, road) = ROAD
            .split_once("t47,45 done ")
            .ok_or("missing Forest checkpoint")?;
        let (to_rival, after) = road
            .split_once("w g33,5 done e v26,26 heal")
            .ok_or("missing rival choice")?;
        p.fixed(to_rival)?;
        if p.field_choice("Route 22 rival: trade a full-health optional battle for XP before the locked Pewter gym",&["rival","skip"])?=="rival" {p.fixed("w g33,5 done e v26,26 heal")?;}
        p.fixed(after)?;
        p.fixed(include_str!("../../../../routes/blind/ship.inputs"))?;
        p.fixed(include_str!("../../../../routes/blind/erika.inputs"))?;
        p.late_game()
    })();
    write_extension(p, &source, &prior, res)
}
