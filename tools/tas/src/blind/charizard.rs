//! #424916. Alakazam used Bind in Mt Moon and the next Run was refused.
//! No restore, no scouting and no replacement of an earlier decision. Both
//! previously verified replays and the handoff state must still match.
use super::*;
const CHECKS: &str = "4fe2b350a88f43df2e7c863a949003e2879ac0c060a63b1d48f933b7a294d2f2";
const END: &str = "d4d233642c17824a5df1dc741ca7caa565bb0ebc2b0f57fea05259a3b89cf80f";
const STOP: &str = "frames=178679 wins=18 status=v5,6: confirmed wild escape lock: review remaining legal resources";
const BIND: &str = "CHARIZARD WAS SQUEEZED BY WILD ALAKAZAM'S BIND!";
pub(crate) fn resume(clean: &str) -> Result<()> {
    let old = "../coached424916";
    let cart = fs::read(clean)?;
    let source = fs::read_to_string(format!("{old}/000001.route"))?;
    let prior = fs::read_to_string(format!("{old}/results.tsv"))?;
    let log = fs::read_to_string(format!("{old}/decisions.txt"))?;
    if !crate::coach::active()
        || digest(&cart) != STOCK
        || std::env::var_os("SKIM_RUN").is_some()
        || digest(source.as_bytes())
            != "f1a8ff402d8a8d0404560cdb009f4d6e1e29ed2956092ac3e4cb590d11f1ad4e"
        || digest(prior.as_bytes())
            != "ed5f183a12bb785a7f891d7bd3074c5b78295c646701ff2dba631b438ec46d8e"
        || digest(&fs::read(format!("{old}/000001.log"))?)
            != "9e153f4b52be471a76b8e8c638bf0d01935e5eab4eaa5d0d47698e25fc9adf5b"
        || digest(&fs::read("draws.tsv")?)
            != "1b282ea20e9842ea8f4a4648ab931d1440e46bc0bf902958269a3563c50de1f0"
        || fs::read("draws.tsv")? != fs::read(format!("{old}/draws.tsv"))?
        || fs::read(format!("{old}/000001.start"))? != b"321"
        || fs::read_to_string(format!("{old}/000001.result"))? != STOP
        || !log.contains("Checkpoint: CHARIZARD L7 SHIELD DUST ")
        || !log.contains("commit\t3\tkeep\t")
        || !log.contains("Checkpoint: paid 1200 for six")
        || log.contains("\tball\t")
        || log.contains("\tcatch\t")
        || !log.contains("commit\t85\tmove2\t")
        || !log.contains(&format!(
            "{BIND}\nCAN'T ESCAPE!\nCheckpoint: trapped after rejected Run."
        ))
        || !log.ends_with(&format!("ended: {STOP}\n"))
    {
        return Err("not the preserved Mt Moon bind".into());
    }
    for dir in [old, "replay-proof"] {
        for name in ["reference.check", "native.check"] {
            if digest(&fs::read(format!("{dir}/{name}"))?) != CHECKS {
                return Err("prior replay check mismatch".into());
            }
        }
    }
    let (mut c, h) = start("./core.so", "adapter/game.gba")?;
    if h != "SKIM1 f8a3b2909b8a08251c4b79a8c0f0be9582f41af953233d8a7baf826e111509c5 a6166491282a490e4a1544544616675208d493ceace4d7cc5fb987203d2280b4"
    {
        return Err("wrong Mt Moon replay".into());
    }
    c.forward_only();
    let inputs = crate::tape::expand(&source)?;
    let committed = fs::read(format!("{old}/committed.keys"))?;
    if inputs.len() != 178679
        || committed.len() != 176209 * 2
        || !inputs
            .iter()
            .flat_map(|k| k.to_le_bytes())
            .take(committed.len())
            .eq(committed)
    {
        return Err("changed earlier choices".into());
    }
    let mut text = crate::dialogue::Dialogue::default();
    let mut seen = false;
    let mut denied = false;
    for (i, &key) in inputs.iter().enumerate() {
        c.frame(key);
        if (i + 1) % 128 == 0 {
            crate::speed::mirror::send(&inputs[..=i]);
        }
        if i >= 176208 {
            if c.read(0x20242da, 2)? == 0 {
                return Err("previous faint".into());
            }
            if let Some(line) = text.line(&c)? {
                seen |= line.contains(BIND);
                denied |= seen && line.contains("CAN'T ESCAPE!");
            }
        }
    }
    if !denied || c.fingerprint() != END {
        return Err("missing Bind, refusal or exact endpoint".into());
    }
    let mut p = Play {
        c,
        inputs,
        cart,
        straight: Some(Policy {
            blind: Some(Blind {
                wins: 18,
                pewter_wins: 2,
                route3_wins: 8,
                runners: vec![6],
                route_balls: true,
                bought_balls: 6,
                resume_trapped: true,
                ..Default::default()
            }),
            ..Default::default()
        }),
    };
    if p.map() != 1001
        || p.cb() != 0x8011115
        || p.control() != 0x802e44d
        || p.r(0x2022b4c, 4) & 8 != 0
        || p.r(0x2024029, 1) != 1
        || p.r(p.sb() + 0xfe4, 1) != 1
        || p.r(MY, 2) != 6
        || p.r(MY + 40, 2) == 0
        || p.r(MY + 42, 1) != 27
        || Rom::open(&p.cart)?.species(p.r(MY + 88, 2) as usize)?.name != "ALAKAZAM"
        || p.r(MY + 130, 1) > 31
        || p.ball_types() != [7, 4, 3]
    {
        return Err("wrong trap or no legal ball".into());
    }
    new_file("000001.start", b"321")?;
    let res = (|| -> Result<()> {
        let (_, path) = include_str!("../../../../routes/blind/ship.inputs")
            .split_once("v19,5\n")
            .ok_or("missing Mt Moon route")?;
        p.settle(false)?;
        if p.blind_mut().rescue_throws == 0 {
            return Err("emergency throw not committed".into());
        }
        p.fixed(path)?;
        p.fixed(include_str!("../../../../routes/blind/erika.inputs"))?;
        p.late_game()
    })();
    write_extension(p, &source, &prior, res)
}
