//! Continue only game 57093 at the field after the paid recovery trip. The
//! trainer encountered while backtracking was fought and defeated. Nothing
//! before the guard (including that battle) can be chosen a second time.
use super::*;

pub(crate) fn resume(clean: &str) -> Result<()> {
    let old = "../coached57093";
    let cart = fs::read(clean)?;
    let source = fs::read_to_string(format!("{old}/000001.route"))?;
    let prior = fs::read_to_string(format!("{old}/results.tsv"))?;
    let checks = fs::read(format!("{old}/reference.check"))?;
    if !crate::coach::active()
        || digest(&cart) != STOCK
        || std::env::var_os("SKIM_RUN").is_some()
        || digest(source.as_bytes())
            != "a351e2812bfb22f107b644b798bf78d47a1cc20cf3702afe63c2b0ef95d0480d"
        || digest(prior.as_bytes())
            != "786a27158411a2b1a6a79d4d7a7bb8d8f26dbe762ce733a96f46972d85f918af"
        || digest(&checks) != "187111d698d27627179d65641f4bacf3f429cc86505676e659b0fac289b7b7d5"
        || fs::read(format!("{old}/native.check"))? != checks
        || digest(&fs::read(format!("{old}/000001.log"))?)
            != "bb6b0ba0a437854bb950b3b9cb3186f855dae04a385afd0663841da62438e31b"
        || digest(&fs::read("draws.tsv")?)
            != "7daf70a1d513439a607a809f0eeda905d22f1f6cd4755272fb1ee95c7239f5b9"
        || fs::read(format!("{old}/000001.start"))? != b"231"
        || fs::read_to_string(format!("{old}/000001.result"))?
            != "frames=234788 wins=34 status=v51,4: unexpected Route 25 recovery path"
    {
        return Err("not the verified Route 25 interruption".into());
    }
    let (mut c, h) = start("./core.so", "adapter/game.gba")?;
    if h != "SKIM1 d3b2b7e14107cd43122ea7489444bf01a2ad2e78ba5b68696d22a1ad53030e0f a6166491282a490e4a1544544616675208d493ceace4d7cc5fb987203d2280b4"
    {
        return Err("wrong Route 25 replay core or game".into());
    }
    c.forward_only();
    let inputs = crate::tape::expand(&source)?;
    let committed = fs::read(format!("{old}/committed.keys"))?;
    if inputs.len() != 234788
        || committed.len() != 228932 * 2
        || !inputs
            .iter()
            .flat_map(|k| k.to_le_bytes())
            .take(committed.len())
            .eq(committed)
    {
        return Err("changed Route 25 commitments".into());
    }
    for (i, &key) in inputs.iter().enumerate() {
        c.frame(key);
        if (i + 1) % 128 == 0 {
            crate::speed::mirror::send(&inputs[..=i]);
        }
        if i >= 228931 && c.read(0x20242da, 2)? == 0 {
            return Err("already fainted on Route 25".into());
        }
    }
    if c.fingerprint() != "c59d7c74aca0ad21585df146f269c1195a3dbceda34ddae9f9cf8a64ccebea04" {
        return Err("wrong interruption fingerprint".into());
    }
    let rom = Rom::open(&cart)?;
    let runner = (277..=411)
        .find(|&id| rom.species(id).is_ok_and(|s| s.name == "ALTARIA"))
        .ok_or("missing starter species")?;
    let mut p = Play {
        c,
        inputs,
        cart,
        straight: Some(Policy {
            blind: Some(Blind {
                wins: 34,
                pewter_wins: 2,
                cerulean_wins: 3,
                runners: vec![runner],
                route_balls: true,
                bought_balls: 6,
                ..Default::default()
            }),
            ..Default::default()
        }),
    };
    if p.map() != 3044
        || p.pos() != (0, 9)
        || p.locked()
        || p.r(0x2024029, 1) != 1
        || p.r(p.sb() + 0xfe4, 1) != 3
        || p.r(0x20242da, 2) == 0
        || p.r(0x20242da, 2) != p.r(0x20242dc, 2)
        || p.r(0x20242d4, 4) != 0
    {
        return Err("expected healthy solo runner at the Route 25 west entrance".into());
    }
    new_file("000001.start", b"231")?;
    let res = (|| -> Result<()> {
        let (_, path) = include_str!("../../../../routes/blind/ship.inputs")
            .split_once("n e v51,4 ")
            .ok_or("missing Bill checkpoint")?;
        p.walk("v51,4")?;
        p.fixed(path)?;
        p.fixed(include_str!("../../../../routes/blind/erika.inputs"))?;
        p.late_game()
    })();
    write_extension(p, &source, &prior, res)
}
