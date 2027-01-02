//! Sealed Mt Moon interruptions. No restore, no scouting and no
//! replacement of a previous decision. The two originals and two new
//! passive replays must agree before we can append any controller input.
use super::*;

struct Hold {
    old: &'static str,
    order: &'static str,
    frames: usize,
    committed: usize,
    text_start: usize,
    stop: &'static str,
    effect: &'static str,
    map: u32,
    lead: usize,
    opponent: &'static str,
    balls: &'static [u32],
    after: &'static str,
    checks: &'static str,
    end: &'static str,
    game: &'static str,
    tape: &'static str,
    results: &'static str,
    transcript: &'static str,
    deal: &'static str,
}
const FIRST: Hold = Hold {
    old: "../coached424916",
    order: "321",
    frames: 178679,
    committed: 176209,
    text_start: 176208,
    stop: "frames=178679 wins=18 status=v5,6: confirmed wild escape lock: review remaining legal resources",
    effect: "CHARIZARD WAS SQUEEZED BY WILD ALAKAZAM'S BIND!",
    map: 1001,
    lead: 6,
    opponent: "ALAKAZAM",
    balls: &[7, 4, 3],
    after: "v19,5\n",
    checks: "4fe2b350a88f43df2e7c863a949003e2879ac0c060a63b1d48f933b7a294d2f2",
    end: "d4d233642c17824a5df1dc741ca7caa565bb0ebc2b0f57fea05259a3b89cf80f",
    game: "f8a3b2909b8a08251c4b79a8c0f0be9582f41af953233d8a7baf826e111509c5",
    tape: "f1a8ff402d8a8d0404560cdb009f4d6e1e29ed2956092ac3e4cb590d11f1ad4e",
    results: "ed5f183a12bb785a7f891d7bd3074c5b78295c646701ff2dba631b438ec46d8e",
    transcript: "9e153f4b52be471a76b8e8c638bf0d01935e5eab4eaa5d0d47698e25fc9adf5b",
    deal: "1b282ea20e9842ea8f4a4648ab931d1440e46bc0bf902958269a3563c50de1f0",
};
const BASEMENT: Hold = Hold {
    old: "../coached453671",
    order: "123",
    frames: 209198,
    committed: 209183,
    text_start: 208967,
    stop: "frames=209198 wins=18 status=v22,18: confirmed wild escape lock: review remaining legal resources",
    effect: "FERALIGATR CAN'T ESCAPE NOW!",
    map: 1002,
    lead: 160,
    opponent: "SANDSLASH",
    balls: &[4, 12],
    after: "v5,6 ",
    checks: "c3b6152c0fa2078280ff1d6d25b5f32985ac0fe868d3ea854950679f5a1fc2d8",
    end: "bacd7eddac99fb65ed215945e7558eb6846e390cf14af364165984868cc26a89",
    game: "36936f2e6e0ed591d672a5d038d7bcb468bc1199710defb35e037f709acb07bd",
    tape: "de04cc6b4169218f7855d63ee1ec8ef4d4ac4657b4d84d29b956ba008f3537e4",
    results: "cec16714b318a305f3ab80a3545fdd8b89129b89fc30c8f7f942278601fec075",
    transcript: "9e64519a8623744c4b93ee5b7e432fb5ea39fe5c4fc6533257444140f9121721",
    deal: "dc8d8db68d250b20c3a990a81c9a7cee6c1b4eb6d369835409f6b05318c23763",
};
const CLAMP: Hold = Hold {
    old: "../coached471607",
    order: "132",
    frames: 179882,
    committed: 168358,
    text_start: 172416,
    stop: "frames=179882 wins=17 status=v5,6: field timeout, callback 8011115",
    effect: "WILD SALAMENCE CLAMPED SABLEYE!",
    map: 1001,
    lead: 0,
    opponent: "SALAMENCE",
    balls: &[4],
    after: "v19,5\n",
    checks: "2e2528e04fb8efff55234bcaffeb72e7483aeb962b677df0571fef3a67de9c7e",
    end: "81bffa2f0eb3f912c20827a86314ad09015ecb70b51d644efcf50dee1a0ad7de",
    game: "67cf27e2e8538ae7bff9c65ab946e97e7f758e035fa8ecffd9bc6b168caa9ae3",
    tape: "9ba2e55454b432b60df0b775dc53e7c1acae080b309bd797af27219cf122cd5e",
    results: "b4a0d1b7ac6e9ce7e398cfedcccbc2d4437f6a4b31cd6120bf25276e277a0dd7",
    transcript: "43c09f8a91c39ac90f14434c7fbbb55d45dc5d02d494e8ebd80c4e7daa1f6375",
    deal: "4fdd49866f236061719889f46b613aef687383bd27737d89a7d3305c7809543f",
};
fn history(log: &str, pivot: bool) -> bool {
    let used = |token: &str| {
        log.lines()
            .filter(|l| l.starts_with("commit\t") && l.split('\t').nth(2) == Some(token))
            .count()
    };
    if used("ball") != usize::from(pivot)
        || used("catch") != usize::from(pivot)
        || !log.contains("Checkpoint: paid 1200 for six")
    {
        return false;
    }
    if pivot {
        log.contains("Checkpoint: JOLTEON L7 DAMP ")
            && log.contains("Forest: FERALIGATR L9; commit on capture")
            && log.contains("commit\t14\tcatch\t")
            && log.contains("commit\t15\tball\t")
            && log.contains("WILD SANDSLASH USED MEAN LOOK!\nFERALIGATR CAN'T ESCAPE NOW!")
            && log.contains("commit\t93\tflee\t")
    } else {
        log.contains("Checkpoint: CHARIZARD L7 SHIELD DUST ")
            && log.contains("commit\t3\tkeep\t")
            && log.contains("commit\t85\tmove2\t")
            && log.contains(&format!(
                "{}\nCAN'T ESCAPE!\nCheckpoint: trapped after rejected Run.",
                FIRST.effect
            ))
    }
}
#[test]
fn a_forest_catch_does_not_disappear_at_the_next_trap() {
    let p = "Checkpoint: paid 1200 for six\nCheckpoint: JOLTEON L7 DAMP notes\nForest: FERALIGATR L9; commit on capture\ncommit\t14\tcatch\tgo\ncommit\t15\tball\tgo\nWILD SANDSLASH USED MEAN LOOK!\nFERALIGATR CAN'T ESCAPE NOW!\ncommit\t93\tflee\tgo\n";
    assert!(history(p, true));
    assert!(!history(p, false));
    assert!(!history(&format!("{p}commit\t31\tball\tgo\n"), true));
    assert!(!history(&p.replace("MEAN LOOK", "SAND ATTACK"), true));
    assert!(!history(&p.replace("\tball\t", "\tflee\t"), true));
}
pub(crate) fn resume(clean: &str, order: &str) -> Result<()> {
    let spec = match order {
        "moon424916" => &FIRST,
        "moon453671" => &BASEMENT,
        "moon471607" => &CLAMP,
        _ => return Err("unrecognized Moon hold".into()),
    };
    let pivot = spec.lead == 160;
    let clamp = order == "moon471607";
    let old = spec.old;
    let cart = fs::read(clean)?;
    let source = fs::read_to_string(format!("{old}/000001.route"))?;
    let prior = fs::read_to_string(format!("{old}/results.tsv"))?;
    let log = fs::read_to_string(format!("{old}/decisions.txt"))?;
    if !crate::coach::active()
        || digest(&cart) != STOCK
        || std::env::var_os("SKIM_RUN").is_some()
        || digest(source.as_bytes()) != spec.tape
        || digest(prior.as_bytes()) != spec.results
        || digest(&fs::read(format!("{old}/000001.log"))?) != spec.transcript
        || digest(&fs::read("draws.tsv")?) != spec.deal
        || fs::read("draws.tsv")? != fs::read(format!("{old}/draws.tsv"))?
        || fs::read(format!("{old}/000001.start"))? != spec.order.as_bytes()
        || fs::read_to_string(format!("{old}/000001.result"))? != spec.stop
        || if clamp {
            !log.contains("Checkpoint: SABLEYE L8 THICK FAT ")
                || !log.contains("Checkpoint: paid 1200 for six")
                || !log.contains("commit\t3\tkeep\t")
                || !log.contains("commit\t95\tmove2\t")
                || log.contains("\tball\t")
                || log.contains("\tcatch\t")
                || !log.contains("WILD SALAMENCE USED CLAMP!\nCAN'T ESCAPE!\nCAN'T ESCAPE!")
        } else {
            !history(&log, pivot)
        }
        || !log.ends_with(&format!("ended: {}\n", spec.stop))
    {
        return Err("not the preserved Mt Moon trap".into());
    }
    for dir in [old, "replay-proof"] {
        for name in ["reference.check", "native.check"] {
            if digest(&fs::read(format!("{dir}/{name}"))?) != spec.checks {
                return Err("prior replay check mismatch".into());
            }
        }
    }
    let (mut c, h) = start("./core.so", "adapter/game.gba")?;
    if h != format!(
        "SKIM1 {} a6166491282a490e4a1544544616675208d493ceace4d7cc5fb987203d2280b4",
        spec.game
    ) {
        return Err("wrong Mt Moon replay".into());
    }
    c.forward_only();
    let inputs = crate::tape::expand(&source)?;
    let committed = fs::read(format!("{old}/committed.keys"))?;
    if inputs.len() != spec.frames
        || committed.len() != spec.committed * 2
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
        if i >= spec.text_start {
            if c.read(0x20242da, 2)? == 0 {
                return Err("previous faint".into());
            }
            if let Some(line) = text.line(&c)? {
                seen |= line.contains(spec.effect);
                denied |= seen && line.contains("CAN'T ESCAPE!");
            }
        }
    }
    if !denied || c.fingerprint() != spec.end {
        return Err("missing trap, refusal or exact endpoint".into());
    }
    let spent = u32::from(pivot);
    // For the held Clamp run, resolve the visible runner through the clean
    // species table instead of assuming a National Dex number is the game ID.
    let lead = if clamp {
        let id = c.read(MY, 2)? as usize;
        if Rom::open(&cart)?.species(id)?.name != "SABLEYE" {
            return Err("wrong runner at Clamp interruption".into());
        }
        id
    } else {
        spec.lead
    };
    let mut p = Play {
        c,
        inputs,
        cart,
        straight: Some(Policy {
            blind: Some(Blind {
                wins: if clamp { 17 } else { 18 },
                pewter_wins: 2,
                route3_wins: 8,
                runners: if pivot { vec![135, 160] } else { vec![lead] },
                pivoted: pivot,
                rescue_throws: spent,
                route_balls: true,
                bought_balls: 6,
                resume_trapped: true,
                ..Default::default()
            }),
            ..Default::default()
        }),
    };
    if p.map() != spec.map
        || p.cb() != 0x8011115
        // The old field timeout can stop mid-refusal. settle() will still
        // require the actual action menu before calling trap_ball().
        || (!clamp && p.control() != 0x802e44d)
        || p.r(0x2022b4c, 4) & 8 != 0
        || p.r(0x2024029, 1) != 1
        || p.r(p.sb() + 0xfe4, 1) != 1
        || p.r(MY, 2) as usize != lead
        || p.r(MY + 40, 2) == 0
        || (clamp && (p.r(MY+40,2)!=76 || p.r(MY+44,2)!=86 || p.r(MY+42,1)!=26))
        || (!clamp && p.r(MY + 42, 1) != 27)
        || Rom::open(&p.cart)?.species(p.r(MY + 88, 2) as usize)?.name != spec.opponent
        || p.r(MY + 130, 1) > p.r(MY+42,1)+4
        || p.ball_types() != spec.balls
        || (pivot && (p.r(MY + 130, 1) != 11 || p.r(MY + 40, 2) != 90))
    {
        return Err("wrong trap or no legal ball".into());
    }
    new_file("000001.start", spec.order.as_bytes())?;
    let res = (|| -> Result<()> {
        let (_, path) = include_str!("../../../../routes/blind/ship.inputs")
            .split_once(spec.after)
            .ok_or("missing Mt Moon route")?;
        p.settle(false)?;
        if p.blind_mut().rescue_throws <= spent {
            return Err("emergency throw not committed".into());
        }
        p.fixed(path)?;
        p.fixed(include_str!("../../../../routes/blind/erika.inputs"))?;
        p.late_game()
    })();
    write_extension(p, &source, &prior, res)
}
