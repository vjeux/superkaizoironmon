//! The last foe in Cerulean gym locked both slots that still had PP.
//! Replay the exact public controller prefix and continue inside that fight.
use super::*;

pub(crate) fn resume(clean: &str) -> Result<()> {
    let old = "../coached84548";
    let cart = fs::read(clean)?;
    let source = fs::read_to_string(format!("{old}/000001.route"))?;
    let prior = fs::read_to_string(format!("{old}/results.tsv"))?;
    let checks = fs::read(format!("{old}/reference.check"))?;
    if !crate::coach::active()
        || digest(&cart) != STOCK
        || std::env::var_os("SKIM_RUN").is_some()
        || digest(source.as_bytes())
            != "6ff57eccda7bf0dbcd37ee18cb2678741b358f9b9503a60912d2e8839b1f0516"
        || digest(prior.as_bytes())
            != "530c18db4ef0f0ed416ba9f24afc598fdeae6850a9bac107f0d29e2a7b9baaab"
        || digest(&checks) != "7c7d545c6257c9da0543cb6db791a55845bc328ea074c8ef1341f31660fabc1d"
        || fs::read(format!("{old}/native.check"))? != checks
        || digest(&fs::read(format!("{old}/000001.log"))?)
            != "7a0e7521faaa62aa97ad931272c5a355d54e28b75167855e6297cb141255de02"
        || digest(&fs::read("draws.tsv")?)
            != "f4572dd5e7e2fdc98e8fef4b9c73abd58dab24b0303adf33943878bd51fb9ab1"
        || fs::read(format!("{old}/000001.start"))? != b"231"
        || digest(&fs::read(format!("{old}/000001.result"))?)
            != "f79f1039a76fc8562dd105be21f90d919cfcaa3d4cb36a9667eb66687886de0c"
    {
        return Err("not the Cerulean move lock".into());
    }
    let (mut c, h) = start("./core.so", "adapter/game.gba")?;
    if h != "SKIM1 886f662a08c109412c6c89964eab17a5c9067135be8c7e054b0782e953ad6828 a6166491282a490e4a1544544616675208d493ceace4d7cc5fb987203d2280b4"
    {
        return Err("wrong gym replay core or game".into());
    }
    c.forward_only();
    let inputs = crate::tape::expand(&source)?;
    let committed = fs::read(format!("{old}/committed.keys"))?;
    if inputs.len() != 268775
        || committed.len() != 268445 * 2
        || !inputs
            .iter()
            .flat_map(|k| k.to_le_bytes())
            .take(committed.len())
            .eq(committed)
    {
        return Err("changed Hypno commitments".into());
    }
    for (i, &key) in inputs.iter().enumerate() {
        c.frame(key);
        if (i + 1) % 128 == 0 {
            crate::speed::mirror::send(&inputs[..=i]);
        }
        if i >= 268444 && c.read(MY + 40, 2)? == 0 {
            return Err("prior faint".into());
        }
    }
    if c.fingerprint() != "74f38dc2b08dbb2e87491dde293b4201a2d709a2baafc82a95e96a35e9edf048" {
        return Err("wrong interruption fingerprint".into());
    }
    let mut p = Play {
        c,
        inputs,
        cart,
        straight: Some(Policy {
            blind: Some(Blind {
                wins: 28,
                pewter_wins: 2,
                cerulean_wins: 2,
                runners: vec![97],
                route_balls: true,
                bought_balls: 6,
                ..Default::default()
            }),
            ..Default::default()
        }),
    };
    if p.map() != 7005
        || p.cb() != 0x8011115
        || p.control() != 0x802e44d
        || p.r(0x2022b4c, 4) & 8 == 0
        || p.r(0x2024029, 1) != 1
        || p.r(p.sb() + 0xfe4, 1) != 1
        || p.r(MY, 2) != 97
        || !p.medicine_actions().is_empty()
    {
        return Err("expected the solo trainer command prompt".into());
    }
    let (v, _) = p.visible()?;
    if v.hp != 35
        || v.pixels != 10
        || v.foe.name != "SEADRA"
        || v.level != 27
        || v.pp != [6, 0, 0, 14]
        || v.disabled != v.moves[3].id
        || v.last_forbidden != v.moves[0].id
    {
        return Err("wrong public move lock".into());
    }
    new_file("000001.start", b"231")?;
    let res = (|| -> Result<()> {
        p.settle(false)?;
        if p.blind_mut().wins != 29 {
            return Err("gym victory unconfirmed".into());
        }
        let (_, path) = include_str!("../../../../routes/blind/ship.inputs")
            .split_once("t8,6 done badge:03 ")
            .ok_or("missing Cerulean checkpoint")?;
        p.fixed("badge:03")?;
        p.fixed(path)?;
        p.fixed(include_str!("../../../../routes/blind/erika.inputs"))?;
        p.late_game()
    })();
    write_extension(p, &source, &prior, res)
}
