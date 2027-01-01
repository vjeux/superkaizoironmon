//! Only the exact #100286 Route 6 interruption. There was no successful
//! catch here; buy a new supply in town without undoing any failed throw.
use super::*;

pub(crate) fn resume(clean: &str) -> Result<()> {
    let old = "../coached100286";
    let cart = fs::read(clean)?;
    let source = fs::read_to_string(format!("{old}/000001.route"))?;
    let prior = fs::read_to_string(format!("{old}/results.tsv"))?;
    let checks = fs::read(format!("{old}/reference.check"))?;
    if !crate::coach::active()
        || digest(&cart) != STOCK
        || std::env::var_os("SKIM_RUN").is_some()
        || digest(source.as_bytes())
            != "3ca7165336f779a6353fcee82e87468fa1ea847b821902dec1fb50d6d9ea3916"
        || digest(prior.as_bytes())
            != "ee87fd775c1bed4dcff2ea8cd6850192a169ffac7664a222ef603fb0b3eb6fab"
        || digest(&checks) != "14b06a312435495d31f6ebc69ea5fa78746dc36958c1a2619ab075b1d8ce57d4"
        || fs::read(format!("{old}/native.check"))? != checks
        || digest(&fs::read(format!("{old}/000001.log"))?)
            != "de18cfbfa01be43c86483b143b29eae34d9d9ff3ab5959b4ff4af6583799969a"
        || digest(&fs::read("draws.tsv")?)
            != "a5b99dbc60be920df2a43c8b06d487537f3f70ef5042c5068f1caaa1028fa5d1"
        || fs::read(format!("{old}/000001.start"))? != b"213"
        || fs::read_to_string(format!("{old}/000001.result"))?
            != "frames=320055 wins=45 status=helper: field partner ball budget spent"
    {
        return Err("not the exhausted Route 6 budget".into());
    }
    let (mut c, h) = start("./core.so", "adapter/game.gba")?;
    if h != "SKIM1 abfb4647535754d3f4691c263bed013611e36151d6f2076f5852a30dc7598ee7 a6166491282a490e4a1544544616675208d493ceace4d7cc5fb987203d2280b4"
    {
        return Err("wrong Umbreon replay core or game".into());
    }
    c.forward_only();
    let inputs = crate::tape::expand(&source)?;
    let committed = fs::read(format!("{old}/committed.keys"))?;
    if inputs.len() != 320055
        || committed.len() != 319257 * 2
        || !inputs
            .iter()
            .flat_map(|k| k.to_le_bytes())
            .take(committed.len())
            .eq(committed)
    {
        return Err("changed Umbreon commitments".into());
    }
    for (i, &key) in inputs.iter().enumerate() {
        c.frame(key);
        if (i + 1) % 128 == 0 {
            crate::speed::mirror::send(&inputs[..=i]);
        }
        if i >= 313262 && c.read(0x20242da, 2)? == 0 {
            return Err("prior faint during capture".into());
        }
    }
    if c.fingerprint() != "3326f3b830d0636c14b32e58cd9db4d9aeb628291ebc2923a02e3fa0759698ce" {
        return Err("wrong interruption fingerprint".into());
    }
    let mut p = Play {
        c,
        inputs,
        cart,
        straight: Some(Policy {
            blind: Some(Blind {
                wins: 45,
                pewter_wins: 2,
                cerulean_wins: 3,
                runners: vec![37, 197],
                pivoted: true,
                route_balls: true,
                bought_balls: 6,
                rescue_throws: 2,
                ..Default::default()
            }),
            ..Default::default()
        }),
    };
    if p.map() != 3024
        || p.cb() != 0x8011115
        || p.control() != 0x802e44d
        || p.r(0x2022b4c, 4) & 8 != 0
        || p.r(0x2024029, 1) != 1
        || p.r(p.sb() + 0xfe4, 1) != 3
        || p.r(MY, 2) != 197
        || p.r(MY + 42, 1) != 39
        || p.r(MY + 40, 2) != 106
        || p.r(MY + 44, 2) != 109
        || Rom::open(&p.cart)?.species(p.r(MY + 88, 2) as usize)?.name != "SURSKIT"
    {
        return Err("not at the solo Umbreon command prompt".into());
    }
    new_file("000001.start", b"213")?;
    let res = (|| -> Result<()> {
        p.restock_helper(9)?;
        p.helper_remaining(9)?;
        let (_, path) = include_str!("../../../../routes/blind/erika.inputs")
            .split_once("g14,29 helper ")
            .ok_or("missing partner checkpoint")?;
        p.fixed(path)?;
        p.late_game()
    })();
    write_extension(p, &source, &prior, res)
}
