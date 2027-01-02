//! One world, one live emulator, one irreversible action per decision. The
//! field/battle driver stops on a blocking local socket: wall time costs no
//! emulated frames. This interface accepts no key masks, delays or ROM queries.
use crate::{
    Result, blind,
    play::Play,
    player,
    rom::{Move, Rom},
};
use std::{
    cell::RefCell,
    fmt::Write as _,
    fs::{self, File},
    io::{Read, Write},
    net::Shutdown,
    os::unix::net::{UnixListener, UnixStream},
    path::Path,
};
mod engine;
const MON: u32 = 0x2023be4;
struct Seat {
    engine: bool,
    intel: engine::Intel,
    planned: Option<engine::Plan>,
    socket: UnixListener,
    waiting: Option<UnixStream>,
    number: usize,
    log: File,
    masks: File,
    saved: usize,
    events: String,
    pending: Option<usize>,
    previous_turn: Option<(usize, u32, u32, u32)>,
    offer: Option<(usize, Option<usize>)>,
}
thread_local! {static SEAT:RefCell<Option<Seat>>=const{RefCell::new(None)};}
fn automatic() -> bool {
    SEAT.with_borrow(|x| x.as_ref().is_some_and(|s| s.engine))
}
fn propose(action: &str, goal: &str) {
    SEAT.with_borrow_mut(|s| {
        let s = s.as_mut().unwrap();
        if s.engine {
            s.planned = Some(engine::Plan::simple(action, goal))
        }
    })
}
pub(crate) fn evaluate_forest(seek: bool) {
    SEAT.with_borrow_mut(|s| {
        if let Some(s) = s {
            s.intel.seek = seek;
        }
    });
}
pub fn active() -> bool {
    SEAT.with_borrow(Option::is_some)
}
pub(crate) fn safari_choice(
    p: &Play,
    view: &str,
    choices: &[String],
    suggestion: &str,
    why: &str,
) -> Result<String> {
    if !choices.iter().any(|x| x == suggestion) {
        return Err("invalid Safari policy proposal".into());
    }
    if !active() {
        return Ok(suggestion.to_owned());
    }
    propose(suggestion, why);
    ask(p, view, choices)
}
fn validate_queued_slot(pending: &mut Option<usize>, text: &str) {
    // Fight can resolve immediately with Struggle even if the policy had
    // nominated a slot. That nomination does not belong to a later menu.
    if text.contains(" WOULD LIKE TO BATTLE!")
        || (!text.starts_with("FOE ")
            && !text.starts_with("WILD ")
            && (text.ends_with(" HAS NO MOVES LEFT!")
                || text.ends_with(" USED STRUGGLE!")
                || text.ends_with("'S ENCORE ENDED!")))
    {
        *pending = None;
    }
}
#[test]
fn a_forced_struggle_cannot_queue_hail_against_the_next_trainer() {
    let mut slot = Some(0);
    for line in [
        "FOE FLYGON USED STRUGGLE!",
        "FOE FLYGON HAS NO MOVES LEFT!",
        "WHAT WILL METANG DO",
        "METANG FELL FOR THE TAUNT!",
    ] {
        validate_queued_slot(&mut slot, line);
        assert_eq!(slot, Some(0));
    }
    for end in [
        "TYPHLOSION'S ENCORE ENDED!",
        "METANG HAS NO MOVES LEFT!",
        "METANG USED STRUGGLE!",
        "LADY WEBSTER WOULD LIKE TO BATTLE!",
    ] {
        slot = Some(0);
        validate_queued_slot(&mut slot, end);
        assert_eq!(slot, None);
    }
}
pub fn battle_event(text: &str, hp: u32) {
    SEAT.with_borrow_mut(|seat| {
        if let Some(s) = seat {
            // Observe every displayed line, even across a level-up or lesson
            // prompt that consumes the previous turn's event buffer.
            s.intel.perish.observe(text.trim());
            if s.pending.is_some() {
                validate_queued_slot(&mut s.pending, text);
            }
        }
    });
    if !text.starts_with("FOE ")
        && (text.contains("IS HURT BY POISON")
            || text.contains("IS HURT BY ITS BURN")
            || text.contains("IS BUFFETED BY")
            || text.contains(" TOOK THE DOOM DESIRE ATTACK!")
            || text.contains(" TOOK THE FUTURE SIGHT ATTACK!")
            || text.contains("HURT ITSELF"))
    {
        SEAT.with_borrow_mut(|s| {
            if let Some(s) = s {
                s.intel.observed.residual(hp);
            }
        });
    }
    if let Some((actor, _)) = text.split_once(" USED ") {
        SEAT.with_borrow_mut(|s| {
            if let Some(s) = s {
                s.intel.observed.move_start(actor.starts_with("FOE "), hp);
            }
        });
    }
    event(text)
}
pub fn event(text: &str) {
    SEAT.with_borrow_mut(|x| {
        if let Some(s) = x {
            let t = text.trim();
            if !t.is_empty() {
                s.events.push_str(t);
                s.events.push('\n');
            }
        }
    })
}
fn parse<'a>(msg: &'a str, n: usize, actions: &[String]) -> Option<(&'a str, &'a str)> {
    let mut fields = msg.split('\t');
    let id = fields.next()?.parse::<usize>().ok()?;
    let action = fields.next()?;
    let objective = fields.next()?;
    (id == n
        && fields.next().is_none()
        && !objective.trim().is_empty()
        && objective.len() <= 320
        && !objective.chars().any(char::is_control)
        && actions.iter().any(|x| x == action))
    .then_some((action, objective))
}
impl Seat {
    fn answer(&mut self, msg: &str) {
        if let Some(mut stream) = self.waiting.take() {
            let _ = stream.write_all(msg.as_bytes());
        }
    }
    fn decide(&mut self, keys: &[u16], view: &str, actions: &[String]) -> Result<String> {
        if actions.is_empty() {
            return Err(format!("no permitted actions: {view}").into());
        }
        self.number += 1;
        let n = self.number;
        for k in &keys[self.saved..] {
            self.masks.write_all(&k.to_le_bytes())?;
        }
        self.saved = keys.len();
        self.masks.sync_data()?;
        let prompt = format!(
            "#{n} frame {}\n{}{view}\nlegal: {}\n",
            keys.len(),
            std::mem::take(&mut self.events),
            actions.join(" ")
        );
        self.log.write_all(prompt.as_bytes())?;
        self.log.sync_data()?;
        if self.engine
            && let Some(plan) = self.planned.take()
        {
            let msg = format!("{n}\t{}\t{}", plan.action, plan.goal);
            let (act, goal) =
                parse(&msg, n, actions).ok_or("engine proposed an unavailable action")?;
            if !plan.analysis.is_empty() {
                writeln!(self.log, "{}", plan.analysis)?;
            }
            let alt = plan
                .alternative
                .or_else(|| actions.iter().find(|x| x.as_str() != act).cloned())
                .unwrap_or_else(|| "forced".into());
            writeln!(self.log, "Alternative: {alt}\ncommit\t{n}\t{act}\t{goal}")?;
            self.log.sync_data()?;
            return Ok(act.to_owned());
        }
        if self.engine {
            if let Ok(path) = std::env::var("SKIM_PROMPT_ALERT")
                && let Ok(mut s) = UnixStream::connect(path)
            {
                let _ = writeln!(
                    s,
                    "pending decision {n}: {}",
                    std::env::current_dir()?.display()
                );
            }
            eprintln!("manual intervention needed: {prompt}");
        }
        self.answer(&prompt);
        loop {
            let (mut stream, _) = self.socket.accept()?;
            let mut msg = String::new();
            stream.set_read_timeout(Some(std::time::Duration::from_secs(20)))?;
            if (&mut stream).take(1024).read_to_string(&mut msg).is_err() {
                continue;
            }
            if msg == "show" {
                let _ = stream.write_all(prompt.as_bytes());
                continue;
            }
            let Some((action, objective)) = parse(&msg, n, actions).filter(|_| msg.len() < 1024)
            else {
                let _ = stream.write_all(b"rejected; no frame advanced\n");
                continue;
            };
            writeln!(self.log, "commit\t{n}\t{action}\t{objective}")?;
            self.log.sync_data()?;
            self.waiting = Some(stream);
            return Ok(action.to_owned());
        }
    }
}
pub fn client(dir: &str, fields: &[&str]) -> Result<()> {
    let msg = match fields {
        [] => "show".to_owned(),
        [_, _, _] => fields.join("\t"),
        _ => return Err("turn DIR [NUMBER ACTION OBJECTIVE]".into()),
    };
    let path = Path::new(dir);
    if path.join("000001.result").exists() {
        println!("ended: {}", fs::read_to_string(path.join("000001.result"))?);
        return Ok(());
    }
    let mut s = UnixStream::connect(path.join("turn.sock"))?;
    s.write_all(msg.as_bytes())?;
    s.shutdown(Shutdown::Write)?;
    let mut out = String::new();
    s.read_to_string(&mut out)?;
    if out.is_empty() {
        return Err("check journal; no reply".into());
    }
    print!("{out}");
    Ok(())
}
pub fn serve(clean: &str, game: &str, order: &str, out: &str) -> Result<()> {
    let extending = matches!(
        order,
        "trap45"
            | "torment84548"
            | "restock100286"
            | "celadon141709"
            | "power161241"
            | "route3254897"
            | "moon424916"
            | "moon453671"
            | "moon471607"
            | "block120"
            | "pickup151"
            | "thief192"
            | "vortex258"
            | "helper34786"
            | "road57093"
    );
    let mut seat = Seat {
        engine: extending || std::env::var_os("SKIM_REVIEW_ENGINE").is_some_and(|s| s == "1"),
        intel: engine::Intel::default(),
        planned: None,
        socket: UnixListener::bind("turn.sock")?,
        waiting: None,
        number: 0,
        log: File::create_new("decisions.txt")?,
        masks: File::create_new("committed.keys")?,
        saved: 0,
        events: String::new(),
        pending: None,
        previous_turn: None,
        offer: None,
    };
    if extending {
        if game != "adapter/game.gba" || out != "000001" {
            return Err("only the pinned field interruption can be extended".into());
        }
        let (prior, log_sha, keys_sha, count, explanation) = if order == "moon471607" {
            (
                "../coached471607",
                "2757430dbcee15c8f4c4cac2f0475b9f91cbe8e2c2ec1b3a9ccfeec381766045",
                "f487363fe4859e8010952d4035d20a9add4de9e0a2de872ff38f0242caa55bc1",
                95,
                "Checkpoint: preserve all 179882 inputs. The replay displayed successful Clamp on Sableye, then a denied Run. No earlier catches. Emergency ball for the sole field partner only.\n",
            )
        } else if order == "moon453671" {
            (
                "../coached453671",
                "e331a64371908bc3978123737c274fa2f0b064cf00a5563872665d18e919c6e3",
                "34923ea1707255ce2ff0570de60d78faa035768216fe6efe51ba5d0df024788a",
                93,
                "Checkpoint: preserve all 209198 inputs, one ball already spent on the Forest pivot. Wild Sandslash used Mean Look and the next Run was refused in Mt Moon B1F. Emergency ball only for the sole uninspected field partner.\n",
            )
        } else if order == "moon424916" {
            (
                "../coached424916",
                "8e95f4abab0c23a5644197aa4e43aa3f69a2c0946698524e4198e1f5c4868dc8",
                "08579cf296e070887b7ee5227c6e1474dbd3fa9bc4d29a3bec99ffebb014e3de",
                85,
                "Checkpoint: continued the unchanged 178679-frame prefix. Alakazam's Bind and the following refused Run permit an emergency ball on Mt Moon 1F. No earlier catches, sole field partner only.\n",
            )
        } else if order == "route3254897" {
            (
                "../coached254897",
                "6d10fe1692a748e9c0b66de776016bd88975fc304d5cade7925536d979216a74",
                "f42476d5701eec615c85ec1d9d20c3446651cfaafbbc48a493cd9338fd54ed07",
                80,
                "Checkpoint: preserved all 149451 frames and seven Route 3 victories. Continue toward the wandering trainer's visible position, not a fixed spawn tile.\n",
            )
        } else if order == "power161241" {
            (
                "../coached161241",
                "464434ea5063bfc5fa9e6b88f29d53bbd4c694ab3554778611db718b37116657",
                "796d5b0db2af7704de655375f755557f80393683702a719a0c28ea65793f8f75",
                344,
                "Checkpoint: kept all 65952 frames. The active Goldeen has 320 BST. Bonemerang, Lick and DoubleSlap are legal under the unconditional exception; Taunt was refused. Bulbasaur made a Substitute.\n",
            )
        } else if order == "celadon141709" {
            (
                "../coached141709",
                "1fa1117112645bcc1940eeb47a455900a09d41f2128b58c131ebfbb787b21b02",
                "368d2b134647ff7f68913a8b779247d309901c8b3c1173dac09b432b1f16c324",
                288,
                "Checkpoint: preserved 449480 frames. All seven Celadon trainers were beaten; approach the leader instead of the displaced trainer's old square.\n",
            )
        } else if order == "restock100286" {
            (
                "../coached100286",
                "98ebe63413c8c338d07d84c3d677e98f9b46a34e8c04a4b624697d01376517b0",
                "9de522a6dffd7aa7b2eaaf0b82d112c2ec416decff25f8808f90222bcdbeee78",
                193,
                "Checkpoint: preserved all 320055 frames, including two throws for Umbreon and nine failed throws on Route 6. Run, walk to Vermilion for more balls, and return for a field partner only.\n",
            )
        } else if order == "torment84548" {
            (
                "../coached84548",
                "0739e8ecafe53e4ba010be3dff1e4ef0dc23a07dc8fcb0af7b6647dc2920356d",
                "f41f46673a7eeadab598daf292dcc981cdb6c843c0ff03a8dcfa4b94b84e5399",
                184,
                "Checkpoint: preserved 268775 input masks. Stomp was disabled and Octazooka cannot repeat under Torment. Seadra is the leader's sixth send-out.\n",
            )
        } else if order == "road57093" {
            (
                "../coached57093",
                "6d6aaab8606a719d9158dab072ea6a1ce2b5e41c352e1d085ce3c226aca3747a",
                "da40bade23df5433c480abdabb4b12ab65ee4bb8ad28da4c3888fccaab5172fb",
                149,
                "Checkpoint: unchanged 234788 frames through Route 25 recovery. The extra trainer victory counts; resume toward Bill from the actual west entrance.\n",
            )
        } else if order == "helper34786" {
            (
                "../coached34786",
                "3c28aa595a8fc72d418a248b305d93bb9ce23c17224c9a48fd301336f8297ba2",
                "01e26924b522513cfb9596fcdf2f3ec36fd580813bb0c8706736740d797787df",
                169,
                "Checkpoint: original 299082 frames and five unsuccessful throws kept. Six more balls purchased in Viridian; only an uninspected field partner may be caught here.\n",
            )
        } else if order == "vortex258" {
            (
                "../coached258-stop",
                "e8d46845777200ed7604eaabb18fd1dcdb70c3428fdc45fcf46dddf5d77a7839",
                "ec9858f191e614ae2020cc3b11a90216ec38c6b946536d07a0b6f290ea705f63",
                4,
                "Checkpoint: resumed the exact 38606-frame Forest bind. No prior Forest capture, no helper; rescue only, never a runner.\n",
            )
        } else if order == "thief192" {
            (
                "../coached192-stop",
                "30f78047822979b528fdcdb580687bc58c35ab40f5d71031b1eb07f38d3925d7",
                "74b17dbf334d399672f4358ba71842b68f85ab642a2284dcd5b964147b32b7bd",
                30,
                "Checkpoint: unchanged 60475-frame input; the announced Mental Herb was stolen from a trainer and is consumable.\n",
            )
        } else if order == "pickup151" {
            (
                "../coached151-stop",
                "2c990fe6805af9c97c31a67fad313bc5d887d9262c4decbc0c5c350fe5091cfd",
                "d63b0a414accfec4418cf5d9b53b3769f445c8dae8cfc1f3a29a04be2947053d",
                23,
                "Checkpoint: resumed the unchanged 56489-frame prefix on the very first trainer prompt after the pivot. Pickup allowed without using any acquired item.\n",
            )
        } else if order == "trap45" {
            (
                "../coached45-stop",
                "88972fec797f9bbda3b596eaad39a506cf6be1665b0651ac8463ffde1c9becd4",
                "14a191bbf58091225b2eda7f03040b957e76a6eab659dc88d9590e4fde27a5b8",
                5,
                "Checkpoint: resumed immutable 31356-frame prefix still bound on Route 1. No wild attacks.\n",
            )
        } else {
            (
                "../coached120-ball",
                "a2b5962cd759b7ab01fbbec1eaaa0df8b8cb9f167397f5ab832876f6723d909a",
                "4fca80880949da28501b88f1c5f1efe465ed0d74f33cae01a1359c047b42a96c",
                419,
                "Checkpoint: resumed immutable 58354-frame prefix with Block active and all five balls spent. No wild attacks.\n",
            )
        };
        let pre = fs::read_to_string(format!("{prior}/decisions.txt"))?;
        let keys = fs::read(format!("{prior}/committed.keys"))?;
        if crate::digest(pre.as_bytes()) != log_sha || crate::digest(&keys) != keys_sha {
            return Err("unrecognized paused journal".into());
        }
        let (body, _) = pre.rsplit_once("ended: ").ok_or("missing interruption")?;
        seat.log.write_all(body.as_bytes())?;
        seat.log.sync_all()?;
        seat.number = count;
        seat.saved = keys.len() / 2;
        seat.masks.write_all(&keys)?;
        seat.masks.sync_all()?;
        seat.events = explanation.into();
    }
    let mirror = if matches!(
        order,
        "helper34786"
            | "road57093"
            | "torment84548"
            | "restock100286"
            | "celadon141709"
            | "power161241"
            | "route3254897"
            | "moon424916"
            | "moon453671"
            | "moon471607"
    ) {
        let stock = "../core.so";
        if crate::digest(&fs::read(stock)?)
            != "8603e0c957d126e710aa43618e8f79dc678b1e4145a2c20efdf36ec63918dc95"
        {
            return Err("wrong stock replay core".into());
        }
        Some(stock.to_string())
    } else if !extending && seat.engine {
        std::env::var("SKIM_MIRROR_STOCK").ok()
    } else {
        None
    };
    if let Some(ref stock) = mirror {
        crate::speed::mirror::start(stock, "./core.so", game, &format!("{out}.route"))?;
    }
    SEAT.set(Some(seat));
    let result = if matches!(order, "moon424916" | "moon453671" | "moon471607") {
        blind::charizard::resume(clean, order)
    } else if order == "route3254897" {
        blind::lapras::resume(clean)
    } else if order == "power161241" {
        SEAT.with_borrow_mut(|s| s.as_mut().unwrap().intel.carry_goldeen());
        blind::goldeen::resume(clean)
    } else if order == "celadon141709" {
        blind::porygon::resume(clean)
    } else if order == "restock100286" {
        blind::umbreon::resume(clean)
    } else if order == "torment84548" {
        SEAT.with_borrow_mut(|s| s.as_mut().unwrap().intel.carry_hypno());
        blind::hypno::resume(clean)
    } else if order == "road57093" {
        blind::altaria::resume(clean)
    } else if order == "helper34786" {
        blind::resume_34786(clean)
    } else if order == "vortex258" {
        blind::resume_258(clean)
    } else if order == "thief192" {
        blind::resume_192(clean)
    } else if order == "pickup151" {
        blind::resume_151(clean)
    } else if order == "block120" {
        blind::resume_120(clean)
    } else if order == "trap45" {
        blind::resume_45(clean)
    } else {
        blind::run(clean, game, order, out)
    };
    let mut s = SEAT.take().unwrap();
    let end =
        fs::read_to_string(format!("{out}.result")).unwrap_or_else(|_| "controller error".into());
    let msg = format!("{}ended: {end}\n", s.events);
    s.answer(&msg);
    s.log.write_all(msg.as_bytes())?;
    s.log.sync_all()?;
    fs::remove_file("turn.sock")?;
    if mirror.is_some() {
        crate::speed::mirror::finish()?;
    }
    result
}
/// The preceding immutable commitment came just after a new send-out.
/// Set up its public pre-action evidence only; no second evaluation or new
/// decision. The replayed last-turn messages are processed once by Intel.
pub(crate) fn carry_thief_prompt(v: &player::View) -> Result<()> {
    SEAT.with_borrow_mut(|s| {
        let seat = s.as_mut().ok_or("missing interrupted seat")?;
        if seat.number != 30 || seat.saved != 60112 {
            return Err("not the Thief commitment".into());
        }
        seat.previous_turn = Some((v.foe.id, v.level, v.hp, v.pixels));
        seat.intel.carry_thief();
        Ok(())
    })
}
/// Keep the pinned original messages in the journal, not an extra copy
/// that would count an attack twice. Hand the messages only to the planner.
pub(crate) fn seal_thief_history() -> Result<()> {
    SEAT.with_borrow_mut(|s| {
        let seat = s.as_mut().ok_or("missing interrupted seat")?;
        if seat.number != 30
            || !seat.events.contains("FOE CHARIZARD USED THUNDER!")
            || !seat.events.contains("SABLEYE USED THIEF!")
            || !seat
                .events
                .contains("SABLEYE STOLE FOE CHARIZARD'S MENTAL HERB!")
        {
            return Err("missing on-screen trainer theft evidence".into());
        }
        let (_, suffix) = seat
            .events
            .split_once('\n')
            .ok_or("missing original observations")?;
        seat.intel.interrupted = Some(suffix.into());
        seat.events.truncate(seat.events.find('\n').unwrap() + 1);
        Ok(())
    })
}
fn ask(p: &Play, view: &str, actions: &[String]) -> Result<String> {
    SEAT.with_borrow_mut(|s| {
        s.as_mut()
            .ok_or("no active seat")?
            .decide(&p.inputs, view, actions)
    })
}
fn options(a: &[&str]) -> Vec<String> {
    a.iter().map(|x| x.to_string()).collect()
}
fn capture_menu(
    remaining: usize,
    hp: u32,
    max: u32,
    medicine: &[(usize, u32, u32)],
    blocked: bool,
) -> (String, Vec<String>) {
    let mut prompt = format!(
        "wild capture: {remaining} throws in budget, HP {hp}/{max}; a failed throw gives the opponent a turn."
    );
    let mut choices = options(&["ball"]);
    if blocked {
        prompt.push_str(" Block confirmed: RUN unavailable.");
    } else {
        choices.push("flee".into());
    }
    for &(slot, id, amount) in medicine {
        write!(prompt, "\nitem{slot}: id={id} heal={amount}").unwrap();
        choices.push(format!("item{slot}"));
    }
    (prompt, choices)
}
#[test]
fn miltank_can_heal_without_attacking() {
    let (prompt, choices) = capture_menu(2, 8, 31, &[(1, 13, 20)], false);
    let (trapped, legal) = capture_menu(2, 8, 31, &[(1, 13, 20)], true);
    assert!(trapped.contains("RUN unavailable"));
    assert_eq!(legal, ["ball", "item1"]);
    assert!(parse("17\tflee\tleave", 17, &legal).is_none());
    assert_eq!(capture_menu(1, 8, 31, &[], true).1, ["ball"]);
    assert!(prompt.contains("8/31"));
    assert!(prompt.contains("heal=20"));
    assert_eq!(choices, ["ball", "flee", "item1"]);
    assert!(parse("17\titem1\trecover", 17, &choices).is_some());
    assert!(parse("17\tmove1\tattack", 17, &choices).is_none());
    assert_eq!(capture_menu(2, 31, 31, &[], false).1, ["ball", "flee"]);
}
#[test]
fn low_bst_power_is_not_a_lab_or_healing_exception() {
    let physical = Move {
        id: 155,
        kind: 4,
        power: 50,
        accuracy: 90,
        pp: 10,
        ..Default::default()
    };
    let special = Move {
        id: 55,
        kind: 11,
        power: 40,
        ..Default::default()
    };
    for ab in [37, 74] {
        let allowed = |m: &Move, bst| enabled_for(m, ab, false, 6002, [11, 11], bst);
        for bst in [320, 385, 399] {
            assert!(allowed(&physical, bst));
            for id in [15, 105, 120, 147, 153, 156, 215, 220, 294] {
                assert!(!allowed(
                    &Move {
                        id,
                        kind: 0,
                        ..Default::default()
                    },
                    bst
                ));
            }
        }
        // Unknown and conditional-evolution bands remain excluded. Evolving
        // out of the unconditional band revokes the exception immediately.
        for bst in [0, 400, 405, 410, 411, 450, 530] {
            assert!(!allowed(&physical, bst));
            assert!(allowed(&special, bst));
        }
        assert!(enabled_for(&physical, ab, true, 4003, [11, 11], 530));
    }
}
#[test]
fn slowking_menu_has_setup_only_where_permitted() {
    let m = Move {
        id: 294,
        kind: 6,
        ..Move::default()
    };
    assert!(enabled(&m, 56, false, 1000, [11, 14]));
    assert!(!enabled(&m, 56, false, 6002, [11, 14]));
    assert!(!enabled(&m, 56, false, 1079, [11, 14]));
    assert!(!enabled(
        &Move {
            id: 105,
            ..Move::default()
        },
        56,
        false,
        1000,
        [11, 14]
    ));
}
/// Select Fight, not a move slot. On a trainer command menu without
/// medicine, exhausting *all* PP forces the game to supply Struggle.
/// An otherwise forbidden or disabled move is not zero PP. Don't guess
/// whether an item lock exists or allow physical attacks under Power.
// Use only a rendered Choice Band rejection from this battle. Other
// challenge exclusions and a bare prediction of a band cannot force Fight.
fn exhausted_band(notes: &player::Notes, moves: &[Move; 4], pp: [u32; 4]) -> Option<usize> {
    let name = notes.choice_band?;
    let mut matching = moves
        .iter()
        .enumerate()
        .filter(|(_, m)| m.id != 0 && player::Name::from_display(&m.name) == Some(name));
    let (i, _) = matching.next()?;
    (matching.next().is_none() && pp[i] == 0 && pp.iter().any(|&n| n > 0)).then_some(i + 1)
}
#[test]
fn ice_beam_lock_needs_an_actual_rejection_and_zero_pp() {
    let mut notes = player::Notes::default();
    let mut moves = ["ICE BEAM", "WISH", "DOUBLE TEAM", "FACADE"].map(|name| Move {
        name: name.to_owned(),
        id: 1,
        ..Default::default()
    });
    let spent = [0, 10, 15, 20];
    assert_eq!(exhausted_band(&notes, &moves, spent), None);
    notes.record("CHOICE BAND'S EFFECT ALLOWS ONLY ICE BEAM TO BE USED!");
    assert_eq!(exhausted_band(&notes, &moves, [1, 10, 15, 20]), None);
    assert_eq!(exhausted_band(&notes, &moves, spent), Some(1));
    moves[3].name = "ICE BEAM".into();
    assert_eq!(exhausted_band(&notes, &moves, spent), None);
    moves[3].name = "FACADE".into();
    moves[0].name = "ICE PUNCH".into();
    assert_eq!(exhausted_band(&notes, &moves, spent), None);
}
fn temporary_lock(pp: [u32; 4], ids: [usize; 4], disabled: usize, torment: usize) -> bool {
    // Positive PP alone does not imply a move can currently be selected.
    // Only allow specific restrictions enforced by the game; never treat
    // a move excluded by challenge rules or strategy as a forced Struggle.
    pp.iter().any(|&x| x != 0)
        && pp
            .iter()
            .zip(ids)
            .all(|(&x, id)| x == 0 || (id != 0 && (id == disabled || id == torment)))
}
#[test]
fn disabled_and_tormented_are_not_policy_bans() {
    let ids = [190, 82, 276, 23];
    assert!(temporary_lock([6, 0, 0, 14], ids, 23, 190));
    assert!(!temporary_lock([6, 0, 0, 14], ids, 0, 190));
    assert!(!temporary_lock([6, 0, 0, 14], ids, 23, 0));
    assert!(!temporary_lock([6, 1, 0, 14], ids, 23, 190));
    assert!(!temporary_lock([0; 4], ids, 23, 190));
}
fn forced_fight(bag: bool, empty_menu: bool, pp: [u32; 4], ability: u8, lab: bool) -> bool {
    bag && empty_menu && pp == [0; 4] && (lab || !matches!(ability, 37 | 74))
}
#[test]
fn fight_only_if_all_pp_gone_and_no_other_option() {
    let no_pp = [0; 4];
    assert!(forced_fight(true, true, no_pp, 50, false));
    assert!(forced_fight(true, true, no_pp, 37, true));
    assert!(!forced_fight(false, true, no_pp, 50, false));
    assert!(!forced_fight(true, false, no_pp, 50, false));
    assert!(!forced_fight(true, true, [0, 0, 1, 0], 50, false));
    for ab in [37, 74] {
        assert!(!forced_fight(true, true, no_pp, ab, false));
    }
}
fn priority_hit(m: &Move) -> bool {
    m.priority > 0 && m.power > 0
}
#[test]
fn magic_coat_cannot_finish_a_faster_opponent() {
    let mut m = Move {
        id: 277,
        priority: 4,
        ..Default::default()
    };
    assert!(!priority_hit(&m));
    m.id = 98;
    m.priority = 1;
    m.power = 40;
    assert!(priority_hit(&m));
}
/// A rejected move costs no PP. Do not repeat a blocked singleton until
/// the input guard expires. Observe our own refusal at this picker only.
fn sealed_at_picker(events: &str, own_move: &str) -> bool {
    let suffix = format!(" CAN'T USE THE SEALED {own_move}!");
    events
        .lines()
        .rev()
        .take_while(|line| !line.contains(" SENT OUT ") && !line.contains(" USED "))
        .any(|line| !line.starts_with("FOE ") && line.ends_with(&suffix))
}
#[test]
fn only_our_current_imprison_refusal_blocks_the_picker() {
    let refusal = "VENUSAUR CAN'T USE THE SEALED METAL CLAW!";
    assert!(sealed_at_picker(
        &format!("{refusal}\nBATON PASS\nMUD SPORT\nTYPESTEEL\n"),
        "METAL CLAW"
    ));
    assert!(!sealed_at_picker(refusal, "CLAW"));
    for line in [
        format!("FOE {refusal}"),
        format!("{refusal}\nTRAINER SENT OUT SWELLOW!"),
        format!("{refusal}\nVENUSAUR USED MUD SPORT!"),
    ] {
        assert!(!sealed_at_picker(&line, "METAL CLAW"));
    }
}
/// Do not save a Potion on the assumption that Memento buys another turn.
/// In game 199374, staying alive let Tauros use Spore, enabling Snore.
/// Only count slots actually on offer (e.g. Snore is absent while awake).
fn can_save_potion(actions: &[String], moves: &[Move; 4]) -> bool {
    actions
        .iter()
        .filter_map(|a| a.strip_prefix("move"))
        .filter_map(|i| i.parse::<usize>().ok()?.checked_sub(1))
        .any(|i| {
            moves
                .get(i)
                .is_some_and(|m| !matches!(m.id, 0 | 120 | 153 | 262))
        })
}
#[test]
fn memento_is_not_a_reason_to_save_the_last_potion() {
    let moves = [177, 173, 23, 262].map(|id| Move {
        id,
        ..Default::default()
    });
    assert!(!can_save_potion(&options(&["move4", "item1"]), &moves));
    assert!(!can_save_potion(&options(&["item1"]), &moves));
    assert!(can_save_potion(
        &options(&["move2", "move4", "item1"]),
        &moves
    ));
    assert!(can_save_potion(&options(&["move3", "item1"]), &moves));
    // Synthetic menu matching the public Steelix decision. Potion is the
    // sole modeled action. No future Spore or random outcome is supplied.
    let v = player::View {
        mine: crate::scout::Actor {
            stats: [50, 20, 37, 26, 23, 36],
            types: [8, 4],
            ability: 58,
            level: 13,
        },
        hp: 32,
        moves,
        pp: [0, 15, 0, 10],
        foe: crate::rom::Species {
            id: 128,
            base: [75, 100, 95, 110, 40, 70],
            types: [0, 0],
            ..Default::default()
        },
        level: 11,
        pixels: 6,
        lab: false,
        disabled: 0,
        last_forbidden: 0,
        long_window: false,
    };
    let menu = options(&["move4", "item1"]);
    let plan = |meds: &[(usize, u32, u32)]| {
        engine::Intel::default().plan(
            &v,
            &mut player::Notes::default(),
            &[[10; 18]; 18],
            &menu,
            meds,
            0,
        )
    };
    assert!(plan(&[]).is_none());
    assert_eq!(plan(&[(1, 13, 20)]).unwrap().action, "item1");
}
// Spit Up is not an attack option without Stockpile. However, spending
// its PP changes the last selected move under Torment. If Memento is the
// only other command, paying that turn can restore a usable attack. Check
// this again at the actual picker; do not carry permission across a switch.
fn torment_bridge(v: &player::View, map: u32, bst: u16) -> Option<usize> {
    if v.lab || map != 1000 || matches!(v.last_forbidden, 0 | 255 | 262) || v.disabled != 0 {
        return None;
    }
    let mut slot = None;
    let mut attack = false;
    let mut memento = false;
    for (i, m) in v.moves.iter().enumerate() {
        if v.pp[i] == 0 || m.id == 0 {
            continue;
        }
        match m.id {
            255 if player::legal_for(m, v.mine.ability, false, bst) => slot = Some(i),
            262 => memento = true,
            id if id == v.last_forbidden
                && m.power > 0
                && enabled_for(m, v.mine.ability, false, map, v.mine.types, bst) =>
            {
                attack = true
            }
            _ => return None,
        }
    }
    slot.filter(|_| attack && memento)
}
#[test]
fn use_pp_to_reopen_a_tormented_attack_but_never_price_spit_up_as_damage() {
    let mut v = player::View {
        mine: crate::scout::Actor {
            level: 8,
            stats: [32, 10, 18, 28, 24, 12],
            ability: 27,
            types: [14, 14],
        },
        hp: 32,
        lab: false,
        long_window: false,
        disabled: 0,
        last_forbidden: 2,
        foe: crate::rom::Species {
            types: [3, 3],
            ..Default::default()
        },
        level: 9,
        pixels: 48,
        moves: [(262, 0, 17), (255, 100, 0), (223, 100, 1), (2, 50, 1)].map(|(id, power, kind)| {
            Move {
                id,
                power,
                kind,
                ..Default::default()
            }
        }),
        pp: [10, 10, 0, 24],
    };
    let option = |v: &player::View| torment_bridge(v, 1000, 470);
    assert_eq!(option(&v), Some(1));
    assert!(!enabled_for(
        &v.moves[1],
        27,
        false,
        1000,
        v.mine.types,
        470
    ));
    assert_eq!(torment_bridge(&v, 6002, 470), None);
    v.mine.ability = 74;
    assert_eq!(option(&v), None);
    v.mine.ability = 27;
    v.disabled = 255;
    assert_eq!(option(&v), None);
    v.disabled = 0;
    v.pp[2] = 1;
    assert_eq!(option(&v), None);
    v.pp[2] = 0;
    v.pp[1] = 0;
    assert_eq!(option(&v), None);
    v.pp[1] = 10;
    v.last_forbidden = 255;
    assert_eq!(option(&v), None);
    v.last_forbidden = 0;
    assert_eq!(option(&v), None);
}
fn describe(m: &Move) -> String {
    format!(
        "{} power={} acc={} type={} prio={}{}",
        m.name,
        m.power,
        m.accuracy,
        m.kind,
        m.priority,
        if m.contact { " contact" } else { "" }
    )
}
#[cfg(test)]
fn enabled(m: &Move, ability: u8, lab: bool, map: u32, types: [u8; 2]) -> bool {
    enabled_for(m, ability, lab, map, types, 0)
}
fn enabled_for(m: &Move, ability: u8, lab: bool, map: u32, types: [u8; 2], bst: u16) -> bool {
    if player::setup::Stages::default().apply(m.id).is_some() {
        return player::legal_for(m, ability, lab, bst)
            && player::setup::Stages::permits(m.id, lab, map, types);
    }
    // Additional conservative exclusions: healing, forced self-KO, indirect
    // calls and permanent setup. Choosing a move never relaxes the rules.
    player::legal_for(m, ability, lab, bst)
        && !matches!(m.id, 255 | 256 | 275 | 287 | 289 | 303 | 312)
        && (lab
            || m.power > 0
            || matches!(
                m.id,
                18 | 28
                    | 39
                    | 43
                    | 45
                    | 46
                    | 47
                    | 48
                    | 50
                    | 77
                    | 78
                    | 79
                    | 81
                    | 86
                    | 92
                    | 95
                    | 103
                    | 108
                    | 109
                    | 113
                    | 115
                    | 137
                    | 139
                    | 142
                    | 148
                    | 169
                    | 178
                    | 180
                    | 182
                    | 184
                    | 186
                    | 193
                    | 197
                    | 201
                    | 204
                    | 207
                    | 212
                    | 213
                    | 217
                    | 219
                    | 227
                    | 230
                    | 240
                    | 241
                    | 244
                    | 259
                    | 260
                    | 261
                    | 262
                    | 269
                    | 281
                    | 282
                    | 297
                    | 298
                    | 313
                    | 316
                    | 319
                    | 320
                    | 321
                    | 335
            ))
}
impl Play {
    fn coach_turn(&mut self, bag: bool) -> Result<String> {
        let (v, chart) = self.visible()?;
        let current = self.r(MON, 2) as usize;
        let state = self.blind_mut();
        if state.final_runner.is_none() && !state.runners.contains(&current) {
            state.runners.push(current);
        }
        if !v.lab && v.mine.ability == 53 {
            state.inspect_pickup = true;
        }
        if v.lab && matches!(v.mine.ability, 4 | 53 | 75) {
            self.blind_mut().must_pivot = true;
        }
        let r = Rom::open(&self.cart)?;
        let species = r.species(self.r(MON, 2) as usize)?;
        let ability = r.ability(v.mine.ability)?;
        let mut info = format!(
            "battle {} wins={} map={} | {} L{} HP {}/{} {} effective [hp,atk,def,spe,spa,spd]={:?} status={:02x}\nvs {} L{} bar {}/48 public types={:?} BST={}\n",
            if v.lab { "lab" } else { "trainer" },
            self.straight.as_ref().unwrap().blind.as_ref().unwrap().wins,
            self.map(),
            species.name,
            v.mine.level,
            v.hp,
            v.mine.stats[0],
            ability,
            v.mine.stats,
            self.r(MON + 76, 4) & 255,
            v.foe.name,
            v.level,
            v.pixels,
            self.straight
                .as_ref()
                .unwrap()
                .blind
                .as_ref()
                .unwrap()
                .notes
                .transformed_type
                .map_or(v.foe.types, |t| [t, t]),
            v.foe.base.iter().map(|&x| x as u32).sum::<u32>()
        );
        let runner_bst = species.base.iter().map(|&n| u16::from(n)).sum();
        if !v.lab && player::power_exception(v.mine.ability, runner_bst) {
            writeln!(
                info,
                "Exposure: own public base stat total {runner_bst} is at most 399. The physical restriction on {ability} does not apply at this stage."
            )?;
        }
        let prior = SEAT.with_borrow_mut(|s| {
            let seat = s.as_mut().unwrap();
            let changed = seat.events.contains(" SENT OUT ");
            let old = seat
                .previous_turn
                .replace((v.foe.id, v.level, v.hp, v.pixels));
            old.filter(|(species, l, _, _)| !changed && *species == v.foe.id && *l == v.level)
        });
        if let Some((_, _, old, bar)) = prior {
            let hit = old.saturating_sub(v.hp);
            writeln!(
                info,
                "Exposure: since previous prompt HP {old} -> {}, opposing bar {bar} -> {}. {}",
                v.hp,
                v.pixels,
                if hit >= v.hp {
                    "A repeat net loss would be lethal; check immediate finish, disruption, or medicine."
                } else {
                    "Net changes include healing/status."
                }
            )?;
        }
        let (faster, tied) = player::tempo(&v);
        writeln!(
            info,
            "Tempo prior (equal priority, 48 hypothetical spreads): faster={faster} tied={tied} slower={}. Not observed enemy speed.",
            48 - faster - tied
        )?;
        let status = self.r(MON + 76, 4);
        let asleep = status & 7 != 0;
        let mut actions = vec![];
        let mut priority = false;
        // Lab only, at the command menu. If Fight opens the move picker,
        // do not force a slot; re-evaluate the actual menu from scratch.
        let band = if bag && v.lab && self.map() == 4003 {
            self.straight
                .as_ref()
                .and_then(|p| p.blind.as_ref())
                .and_then(|s| exhausted_band(&s.notes, &v.moves, v.pp))
        } else {
            None
        };
        if let Some(slot) = band {
            writeln!(
                info,
                "Exposure: Choice Band announced only slot {slot}; PP 0."
            )?;
        }
        let bridge = torment_bridge(&v, self.map(), runner_bst);
        for (i, m) in v.moves.iter().enumerate() {
            if m.id == 0 {
                continue;
            }
            let ok = band.is_none()
                && v.pp[i] > 0
                && (m.id != 173 || asleep)
                && m.id != v.disabled
                && m.id != v.last_forbidden
                && (bridge == Some(i)
                    || enabled_for(
                        m,
                        v.mine.ability,
                        v.lab,
                        self.map(),
                        v.mine.types,
                        runner_bst,
                    ));
            writeln!(
                info,
                "{}: {} PP {} {} ability-adjusted acc={}{}",
                i + 1,
                describe(m),
                v.pp[i],
                if m.id == 237 {
                    "unknown type and power"
                } else if m.power == 0 {
                    "status"
                } else if m.kind <= 8 {
                    "physical"
                } else {
                    "special"
                },
                player::accuracy(m, v.mine.ability),
                if ok {
                    ""
                } else if v.pp[i] > 0 && band.is_some() {
                    " Choice-Band unavailable"
                } else if v.pp[i] > 0 && m.id == v.disabled {
                    " Disable unavailable"
                } else if v.pp[i] > 0 && m.id == v.last_forbidden {
                    " Torment unavailable"
                } else {
                    " unavailable"
                }
            )?;
            if ok {
                priority |= priority_hit(m);
                if player::recharges(m.id) {
                    writeln!(
                        info,
                        "Exposure: a hit with {} costs the next turn even after a KO if the trainer has another opponent.",
                        m.name
                    )?;
                }
                if matches!(m.id, 13 | 76 | 91 | 130 | 143 | 340) {
                    writeln!(
                        info,
                        "Exposure: {} requires a charging turn under ordinary conditions.",
                        m.name
                    )?;
                }
                actions.push(format!("move{}", i + 1))
            }
        }
        if faster + tied < 24 {
            writeln!(
                info,
                "Exposure: {}",
                if priority {
                    "check whether priority can prevent a lethal reply."
                } else {
                    "no positive-priority attack offered; account for a hit before acting."
                }
            )?;
        }
        if bag {
            for (j, id, value) in self.medicine_actions() {
                writeln!(info, "item{j}: bag id={id} heal={value}")?;
                actions.push(format!("item{j}"));
            }
        }
        // A Taunt rejection at the move picker cannot consume PP or
        // advance the turn. Preserve that exact endpoint instead of
        // offering another copy of the already refused status selection.
        if !bag
            && actions.len() == 1
            && let Some(action) = actions[0].strip_prefix("move")
        {
            let i = action.parse::<usize>()? - 1;
            let m = &v.moves[i];
            if SEAT.with_borrow(|seat| sealed_at_picker(&seat.as_ref().unwrap().events, &m.name)) {
                return Err("sole offered move rejected by Imprison at confirmation".into());
            }
            if m.power == 0
                && SEAT.with_borrow(|seat| {
                    seat.as_ref().unwrap().events.lines().any(|l| {
                        !l.starts_with("FOE ")
                            && l.ends_with(&format!(" CAN'T USE {} AFTER THE TAUNT!", m.name))
                    })
                })
            {
                return Err("sole offered status move rejected by Taunt at confirmation".into());
            }
        }
        let locked = temporary_lock(
            v.pp,
            v.moves.each_ref().map(|m| m.id),
            v.disabled,
            v.last_forbidden,
        );
        if forced_fight(
            bag,
            actions.is_empty(),
            if locked || band.is_some() {
                [0; 4]
            } else {
                v.pp
            },
            v.mine.ability,
            v.lab,
        ) {
            actions.push("fight".into());
            let (label, reason) = if band.is_some() {
                (
                    "band-spent",
                    "Only the announced Choice Band move was usable, and it is out of PP. Select Fight, not a move slot.",
                )
            } else if locked {
                (
                    "temporary-lock",
                    "All moves with PP are disabled or blocked by Torment. Choose Fight for automatic Struggle without selecting a move slot.",
                )
            } else {
                (
                    "forced-fight",
                    "No move PP or medicine left. Choose Fight for automatic Struggle; never select a forbidden slot.",
                )
            };
            writeln!(info, "Exposure: {reason} Struggle can cause recoil.")?;
            if automatic() {
                SEAT.with_borrow_mut(|s| {
                    let s = s.as_mut().unwrap();
                    let mut plan = engine::Plan::simple("fight", reason);
                    plan.analysis = format!("Tree: fallback={label}");
                    s.planned = Some(plan);
                });
            }
            return ask(self, info.trim_end(), &actions);
        }
        if automatic() {
            let mut meds = if bag { self.medicine_actions() } else { vec![] };
            let status = self.r(MON + 76, 4) & 255;
            // Only reserve the small Potion on the tested early blocks.
            // Never withhold it against observed lethal pressure or status.
            let reserve = matches!(self.map(), 1000 | 3041)
                && self.r(self.sb() + 0xfe4, 1) == 0
                && v.hp * 4 > v.mine.stats[0]
                && status == 0;
            let stages = player::setup::Stages(std::array::from_fn(|i| {
                self.r(MON + 25 + i as u32, 1).min(12) as i8 - 6
            }));
            let aim = self.r(MON + 30, 1).min(12) as i8 - 6;
            let map = self.map();
            let own = self.actor(0);
            let state = self.straight.as_mut().unwrap().blind.as_mut().unwrap();
            let wins = state.wins;
            let pewter_wins = state.pewter_wins;
            let fighting_leader = matches!(
                (
                    map,
                    state.pewter_wins,
                    state.cerulean_wins,
                    state.vermilion_wins
                ),
                (6002, 1, _, _) | (7005, _, 2, _) | (9006, _, _, 3)
            ) || (map == 10016 && state.celadon_wins == 7);
            // The two level-32 trainers along this fixed leg each send
            // three. Never query the actual trainer ID or hidden party.
            let tunnel_trio = state.tunnel_west && map == 1082 && v.level == 32;
            let notes = &mut state.notes;
            SEAT.with_borrow_mut(|s| {
                let s = s.as_mut().unwrap();
                s.intel.update(&s.events, &v, &r, notes);
                if s.intel.track_transform(&s.events,&v,own,stages,notes) {info.push_str("Exposure: successful Transform. Override the species speed prior with our copied stats; our empty slots can still be used against us. HP and level do not copy.\n");}
                if s.intel.stages.0[0]!=stages.0[0] || s.intel.stages.0[3]!=stages.0[3]{notes.enemy_changed();}
                s.intel.stages=stages;s.intel.aim=aim;
                s.intel.setup_allowed=(v.lab&&map==4003)||map==1000;
                s.intel.use_smart=engine::smart_segment(v.lab,map,wins);
                s.intel.runner_bst=runner_bst;
                s.intel.pp_reserve=engine::hideout_segment(v.lab,map);
                if s.intel.pp_reserve {info.push_str("Exposure: price scarce coverage through the Rocket Hideout without a Center break.\n");}
                s.intel.gym_tail=engine::pewter_tail(map,pewter_wins,s.intel.sent,&meds);
                if s.intel.gym_tail>0 {info.push_str(&format!("Exposure: Pewter continuation with {} foes after this one. Price the remaining Potion against HP carried forward.\n",s.intel.gym_tail));}
                let count:u8=if map==1000{match wins{1|3=>2,2|4=>3,_=>1}}else{1};
                s.intel.reserves=count.saturating_sub(s.intel.sent.max(1));
                // The only trainer on the first Tower visit is the five-slot
                // rival. Seeing fewer than five send-outs proves at least one
                // remains, even if an earlier switch inflated the count. Do
                // not infer an identity, or inspect any opposing party data.
                let tower_clock=s.intel.perish.tower_reserve(map,state.celadon_wins,s.intel.sent);
                s.intel.post_ko_residual=(fighting_leader && (1..6).contains(&s.intel.sent)) || (map==1000 && s.intel.sent>0 && s.intel.reserves>0) || (tunnel_trio && (1..3).contains(&s.intel.sent)) || tower_clock;
                if let Some(n)=s.intel.perish.remaining() {
                    info.push_str(&format!("Exposure: our displayed Perish count is {n}. Finish before the countdown expires. Another send-out expected after KO: {}.\n",s.intel.post_ko_residual));
                }
                if let Some(hit)=s.intel.delayed.pending {
                    let name=if hit.id==353 {"Doom Desire"} else {"Future Sight"};
                    info.push_str(&format!("Exposure: announced {name} due in {} turn(s), even if its user has fainted. Damage is estimated from the original matchup.\n",hit.turns));
                }
                let [left, _]=s.intel.storm_ticks();
                if left>0 {
                    let cost=(v.mine.stats[0]/16).max(1);
                    info.push_str(&format!("Exposure: observed weather damage, estimate {cost} HP per turn, up to {left} more ticks. Another send-out expected after KO: {}.\n",s.intel.post_ko_residual));
                }
                if s.intel.post_ko_residual && status&0x98!=0 {info.push_str("Exposure: expect another foe before the fight ends; allow for burn or poison after the KO.\n");}
                if s.intel.setup_allowed{info.push_str(&format!("Exposure: own stages {:?} accuracy {aim}, estimated remaining after this foe {}.\n",stages.0,s.intel.reserves));}
                if reserve && can_save_potion(&actions,&v.moves) && notes.incoming*6<v.hp*5 && meds.len()==1 && meds[0].1==13{
                    meds.clear();info.push_str("Exposure: conserve the only Potion above quarter HP without observed lethal pressure.\n");
                }
                s.planned = s.intel.plan(&v, notes, &chart, &actions, &meds, status);
                if let Some(i)=bridge && s.planned.is_none() && s.intel.rejected.is_empty() && notes.choice_band.is_none() && actions.contains(&format!("move{}",i+1)) {
                    let mut plan=engine::Plan::simple(&format!("move{}",i+1),"Spit Up has no stockpiled damage. Spend one PP to change the last move under Torment instead of fainting to Memento. Recheck the next menu.");
                    plan.analysis="Tree: fallback=legal-pp".into();
                    notes.previous=None;
                    s.planned=Some(plan);
                }
                if s.planned.is_none() && s.intel.rejected.len()<=3 {
                    // Use the historical selector when search is out of
                    // modeled actions, never outside the actual legal list.
                    let mut masked=v.clone();
                    for (i,m) in v.moves.iter().enumerate(){
                        if !actions.contains(&format!("move{}",i+1)) || (m.power==0 && s.intel.rejected.iter().any(|l|l.contains("TAUNT"))) || matches!(m.id,120|153|255|262) {masked.pp[i]=0;}
                    }
                    let mut copy=*notes;
                    copy.previous=None;
                    let pick=copy.decide(&masked,&chart).or_else(||{
                        (0..4).filter(|&i|masked.pp[i]>0 && notes.choice_band.is_none_or(|key|player::Name::from_display(&v.moves[i].name)==Some(key))).max_by_key(|&i|match v.moves[i].id {
                            281 if !s.events.contains("DROWSY")=>6,
                            207|260|48|109=>5,
                            138|12|32|90|329=>0,
                            _=>1,
                        })
                    });
                    if let Some(i)=pick {
                        let mut plan=engine::Plan::simple(&format!("move{}",i+1),"Use a legal fallback from the original attack selector or remaining PP when the tree cannot model a turn.");
                        plan.analysis="Tree: fallback=legal-pp".into();
                        notes.remember(&v,i);
                        s.planned=Some(plan);
                    }
                }
            });
        }
        ask(self, info.trim_end(), &actions)
    }
    pub(crate) fn coach_capture(&mut self, remaining: usize, hit: u32) -> Result<String> {
        let hp = self.r(MON + 40, 2);
        let max = self.r(MON + 44, 2);
        let meds = self.medicine_actions();
        let blocked = self.blind_mut().permanent_block;
        let (mut prompt, choices) = capture_menu(remaining, hp, max, &meds, blocked);
        if hit > 0 {
            for &(slot, _, heal) in &meds {
                if heal > 0 {
                    write!(
                        prompt,
                        "\nExposure: item{slot}: {}",
                        crate::what_if::explain(hp, max, heal, hit)
                    )?
                }
            }
            if hit >= hp {
                prompt.push_str("\nExposure: another hit of that size is lethal. Reconsider the catch before spending a ball.");
            }
        }
        if automatic() {
            if let Some(&(j, _, _)) = meds
                .iter()
                .filter(|x| hit >= hp && hp.saturating_add(x.2).min(max) > hit)
                .min_by_key(|x| x.2)
            {
                propose(
                    &format!("item{j}"),
                    "Survive another observed hit before risking a throw.",
                );
            } else if !blocked && hit >= hp && remaining > 1 {
                propose(
                    "flee",
                    "Break off a catch when another observed hit would knock out the lead.",
                )
            } else {
                propose(
                    "ball",
                    "Spend one reserved capture attempt without attacking the wild target.",
                )
            }
        }
        ask(self, &prompt, &choices)
    }
    pub(crate) fn coach_wild(&mut self, dialogue: &mut crate::dialogue::Dialogue) -> Result<bool> {
        // No attack is ever offered. If escape is the only outcome we can
        // choose, do it; otherwise let the player conserve or use a heal.
        let medicine = self.medicine_actions();
        if medicine.is_empty() {
            return Ok(false);
        }
        let r = Rom::open(&self.cart)?;
        let foe = r.species(self.r(MON + 88, 2) as usize)?;
        let mut info = format!(
            "wild {} L{}: flee or spend medicine; HP {}/{} status={:02x}",
            foe.name,
            self.r(MON + 130, 1),
            self.r(MON + 40, 2),
            self.r(MON + 44, 2),
            self.r(MON + 76, 4) & 255
        );
        let mut possible = options(&["flee"]);
        for (j, id, h) in medicine {
            write!(info, "\nitem{j}: id={id} heal={h}")?;
            possible.push(format!("item{j}"))
        }
        if automatic() {
            let hp = self.r(MON + 40, 2);
            let max = self.r(MON + 44, 2);
            if let Some((slot, _, _)) = self
                .medicine_actions()
                .into_iter()
                .filter(|x| x.2 == 0 || hp * 3 < max && x.2 > 0)
                .min_by_key(|x| x.2)
            {
                propose(
                    &format!("item{slot}"),
                    "Treat urgent damage or status in battle before attempting another escape.",
                )
            } else {
                propose(
                    "flee",
                    "Avoid exposure and preserve medicine on a wild encounter.",
                )
            }
        }
        let action = ask(self, &info, &possible)?;
        if let Some(j) = action.strip_prefix("item") {
            self.spend_medicine(j.parse()?, dialogue, false)
        } else {
            Ok(false)
        }
    }
    pub(crate) fn coach_action(
        &mut self,
        dialogue: &mut crate::dialogue::Dialogue,
    ) -> Result<bool> {
        if SEAT.with_borrow(|s| s.as_ref().unwrap().pending.is_some()) {
            return Ok(false);
        }
        let a = self.coach_turn(true)?;
        if let Some(j) = a.strip_prefix("item") {
            return self.spend_medicine(j.parse()?, dialogue, true);
        }
        if a == "fight" {
            // No pending slot: a successful forced Fight cannot open the
            // move picker. If it does, coach_turn(false) rechecks legality.
            return Ok(false);
        }
        let i = a[4..].parse::<usize>()? - 1;
        SEAT.with_borrow_mut(|s| s.as_mut().unwrap().pending = Some(i));
        Ok(false)
    }
    pub(crate) fn coach_move(&mut self) -> Result<()> {
        let i = match SEAT.with_borrow_mut(|s| s.as_mut().unwrap().pending.take()) {
            Some(i) => i,
            None => self.coach_turn(false)?[4..].parse::<usize>()? - 1,
        };
        let (v, _) = self.visible()?;
        let m = &v.moves[i];
        // Recompute at the actual picker from this lead and the immutable
        // public reference. A permit must not carry through evolution.
        let species = Rom::open(&self.cart)?.species(self.r(MON, 2) as usize)?;
        let bst = species.base.iter().map(|&n| u16::from(n)).sum();
        if v.pp[i] == 0
            || (!enabled_for(m, v.mine.ability, v.lab, self.map(), v.mine.types, bst)
                && torment_bridge(&v, self.map(), bst) != Some(i))
        {
            return Err("move unavailable at confirmation".into());
        }
        println!("decision\t{}\t{}\t{}", self.inputs.len(), i + 1, m.name);
        self.cursor(0x2023ffc, i as u32)?;
        self.tap(256);
        Ok(())
    }
    pub(crate) fn coach_learn(&self, set: &[Move; 4], new: &Move) -> Result<Option<usize>> {
        if let Some((id, answer)) = SEAT.with_borrow(|s| s.as_ref().unwrap().offer)
            && id == new.id
        {
            return Ok(answer);
        }
        let mut prompt = format!("level-up: {}", describe(new));
        let mut choices = options(&["decline"]);
        for (i, m) in set.iter().enumerate() {
            write!(prompt, "\n{}: {}", i + 1, describe(m))?;
            if !matches!(m.id, 15 | 19 | 57 | 70 | 127 | 148 | 249 | 291) {
                choices.push(format!("replace{}", i + 1))
            }
        }
        if automatic() {
            let r = Rom::open(&self.cart)?;
            let proposed = player::fixed_lesson(self.actor(0), set, new, &r.chart)
                .map_or("decline".to_owned(), |j| format!("replace{}", j + 1));
            if choices.contains(&proposed) {
                propose(
                    &proposed,
                    "Compare coverage, offensive stats, accuracy and PP across public types before committing a move slot.",
                );
            }
        }
        let action = ask(self, &prompt, &choices)?;
        let answer = action
            .strip_prefix("replace")
            .map(str::parse::<usize>)
            .transpose()?
            .map(|i| i - 1);
        SEAT.with_borrow_mut(|s| s.as_mut().unwrap().offer = Some((new.id, answer)));
        Ok(answer)
    }
    pub(crate) fn field_choice(&self, goal: &str, choices: &[&str]) -> Result<String> {
        let info = format!(
            "{} | map {} level {} HP {}/{} status {:02x} bag {:?}",
            goal,
            self.map(),
            self.r(0x20242d8, 1),
            self.r(0x20242da, 2),
            self.r(0x20242dc, 2),
            self.r(0x20242d4, 4) & 255,
            self.bag_contents()
        );
        if automatic() {
            let hp = self.r(0x20242da, 2);
            let max = self.r(0x20242dc, 2);
            let status = self.r(0x20242d4, 4) & 255;
            if choices.contains(&"catch") {
                let r = Rom::open(&self.cart)?;
                let species = r.species(self.r(MON + 88, 2) as usize)?;
                let level = self.r(MON + 130, 1);
                let bst = species.base.iter().map(|&x| u32::from(x)).sum::<u32>();
                let seen = SEAT.with_borrow_mut(|s| {
                    let s = s.as_mut().unwrap();
                    s.intel.scouts += 1;
                    s.intel.scouts
                });
                let accept = level >= 8 && bst >= 470
                    || !choices.contains(&"keep")
                        && (level >= 6 && bst >= 515 || seen >= 6 && bst >= 430);
                propose(
                    if accept { "catch" } else { "pass" },
                    &format!(
                        "Forest candidate: level {level}, public BST {bst}, encounter {seen}. Compare potential to capture exposure without seeing stats."
                    ),
                );
            } else {
                SEAT.with_borrow_mut(|s| {
                    let s = s.as_mut().unwrap();
                    s.planned = s.intel.field(choices, hp, max, status);
                });
            }
        }
        ask(self, &info, &options(choices))
    }
}
pub fn clear_offer() {
    SEAT.with_borrow_mut(|s| {
        if let Some(s) = s {
            s.offer = None
        }
    })
}
#[test]
fn commands_are_single_use_and_semantic() {
    let a = options(&["move1", "move3"]);
    assert!(parse("1\tmove1\tfinish", 1, &a).is_some());
    for bad in [
        "2\tmove1\tstale",
        "1\tmove2\tempty",
        "1\twait:5\tdelay",
        "1\tmove1\t",
        "1\tmove1\tbad\nline",
        "1\tmove1\tbad\tmove3",
    ] {
        assert!(parse(bad, 1, &a).is_none())
    }
}
