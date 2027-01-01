//! #254897: preserve the entire Route 3 interruption, including the failed
//! turn. The original wave banked the tape and all checks before worker
//! loss. A separate passive replay must reproduce *both* full check logs.
use super::*;
const CHECKS: &str = "21a147654e71dfdb644dd48930bb147cd8f057c514ffd8cbdb72ba82e2a5ba98";
const END: &str = "3f7c3658b0dcbf1dea29c7ffe39c37c1451bc5e407624cdcc9de14d0db10c0e1";
pub(crate) fn resume(clean: &str) -> Result<()> {
    let old = "../coached254897";
    let cart = fs::read(clean)?;
    let source = fs::read_to_string(format!("{old}/000001.route"))?;
    let prior = fs::read_to_string(format!("{old}/results.tsv"))?;
    let log = fs::read_to_string(format!("{old}/decisions.txt"))?;
    if !crate::coach::active()
        || digest(&cart) != STOCK
        || std::env::var_os("SKIM_RUN").is_some()
        || digest(source.as_bytes())
            != "8d3e059a7fc86c582454055f452f085a89c8b93b6efcedf369e4ac0190ee12b8"
        || digest(prior.as_bytes())
            != "baf25f05f0c6902328553bda1e0aa666eb83cf327d825a61e1a92c0d1f7c1747"
        || digest(&fs::read(format!("{old}/000001.log"))?)
            != "e594e875de31a439c1b26a90d2ed2af635eae7419424b2453977b70333b9eba5"
        || digest(&fs::read("draws.tsv")?)
            != "a053c7a3153d99b362293610a1b07376d3877313f710434fa41a0da5a8e4d983"
        || fs::read("draws.tsv")? != fs::read(format!("{old}/draws.tsv"))?
        || fs::read(format!("{old}/000001.start"))? != b"231"
        || fs::read_to_string(format!("{old}/000001.result"))?
            != "frames=149451 wins=16 status=t40,11: failed to face target"
        || !log.contains("Checkpoint: LAPRAS L7 STATIC ")
        || !log.contains("commit\t3\tkeep\t")
        || !log.contains("Checkpoint: paid 1200 for six")
        || log.contains("\tball\t")
        || !log.contains("commit\t80\tpress\t")
    {
        return Err("not the Lapras hold".into());
    }
    let (_, road) = log
        .split_once("battle trainer wins=9 map=3021 ")
        .ok_or("missing Route 3 arrival")?;
    if road.lines().filter(|s| *s == "Trainer defeated.").count() != 7
        || !(10..=15).all(|i| road.contains(&format!("battle trainer wins={i} map=3021 ")))
    {
        return Err("missing Route 3 victories".into());
    }
    for dir in [old, "replay-proof"] {
        for name in ["reference.check", "native.check"] {
            if digest(&fs::read(format!("{dir}/{name}"))?) != CHECKS {
                return Err("reconstructed replay diverged".into());
            }
        }
    }
    let (mut c, h) = start("./core.so", "adapter/game.gba")?;
    if h != "SKIM1 9332d3609bfe42d296b4ee0c86d7b5e32d5363d2ea03397da48140df0c59f786 a6166491282a490e4a1544544616675208d493ceace4d7cc5fb987203d2280b4"
    {
        return Err("wrong Route 3 replay".into());
    }
    c.forward_only();
    let inputs = crate::tape::expand(&source)?;
    let committed = fs::read(format!("{old}/committed.keys"))?;
    if inputs.len() != 149451
        || committed.len() != 149029 * 2
        || !inputs
            .iter()
            .flat_map(|k| k.to_le_bytes())
            .take(committed.len())
            .eq(committed)
    {
        return Err("changed Lapras commitments".into());
    }
    for (i, &key) in inputs.iter().enumerate() {
        c.frame(key);
        if (i + 1) % 128 == 0 {
            crate::speed::mirror::send(&inputs[..=i]);
        }
        if i >= 149028 && c.read(0x20242da, 2)? == 0 {
            return Err("previous faint".into());
        }
    }
    if c.fingerprint() != END {
        return Err("wrong Route 3 endpoint".into());
    }
    let mut p = Play {
        c,
        inputs,
        cart,
        straight: Some(Policy {
            blind: Some(Blind {
                wins: 16,
                route3_wins: 7,
                pewter_wins: 2,
                runners: vec![131],
                route_balls: true,
                bought_balls: 6,
                ..Default::default()
            }),
            ..Default::default()
        }),
    };
    p.expect_party(1)?;
    let (x, y) = p.pos();
    if p.map() != 3021
        || (x - 40).abs() + (y - 11).abs() > 1
        || p.r(p.sb() + 0xfe4, 1) != 1
        || p.r(0x20242d8, 1) != 26
        || p.r(0x20242da, 2) != 56
        || p.r(0x20242dc, 2) != 60
    {
        return Err("wrong visible Route 3 state".into());
    }
    new_file("000001.start", b"231")?;
    let res = (|| -> Result<()> {
        let (_, path) = include_str!("../../../../routes/blind/ship.inputs")
            .split_once("t40,11 done ")
            .ok_or("missing Route 3 target")?;
        p.fixed("t40,11 done")?;
        if p.blind_mut().route3_wins != 8 {
            return Err("unconfirmed eighth Route 3 victory".into());
        }
        p.fixed(path)?;
        p.fixed(include_str!("../../../../routes/blind/erika.inputs"))?;
        p.late_game()
    })();
    write_extension(p, &source, &prior, res)
}
