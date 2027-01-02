//! Fast review seat. The planner has no core, file, timing or randomizer handle.
use crate::{
    player::{
        Notes, View,
        tree::{self, Context},
    },
    rom::Rom,
};
#[derive(Default)]
pub(super) struct Reply {
    start: Option<u32>,
    end: Option<u32>,
}
impl Reply {
    pub fn announced(&mut self, text: &str, hp: u32) {
        if let Some((actor, _)) = text.split_once(" USED ")
            && !crate::player::berry_hustle(text)
        {
            self.move_start(actor.starts_with("FOE "), hp);
        }
    }
    fn move_start(&mut self, foe: bool, hp: u32) {
        if foe {
            self.start = Some(hp);
            self.end = None
        } else if self.start.is_some() {
            self.end = Some(hp);
        }
    }
    pub fn residual(&mut self, hp: u32) {
        if self.start.is_some() {
            self.end.get_or_insert(hp);
        }
    }
    fn loss(&mut self, hp: u32) -> Option<u32> {
        let last = std::mem::take(self);
        last.start.map(|n| n.saturating_sub(last.end.unwrap_or(hp)))
    }
}
fn recharge_due(announced: bool, direct: Option<u32>, missed: bool, lines: &str) -> bool {
    announced
        && direct.is_some_and(|n| n > 0)
        && !missed
        && !lines.contains("MUST RECHARGE")
        && !lines.contains("DUG A HOLE")
        && !lines.contains(" SENT OUT ")
}
#[test]
fn beam_after_potion_uses_post_heal_window() {
    let mut reply = Reply::default();
    let beam = "FOE CHARMELEON USED HYPER BEAM!\nA CRITICAL HIT!";
    reply.move_start(true, 34);
    let hit = reply.loss(3);
    assert_eq!(hit, Some(31));
    assert!(recharge_due(true, hit, false, beam));
    assert!(!recharge_due(
        true,
        reply.loss(3),
        false,
        "FOE CHARMELEON MUST RECHARGE!"
    ));
    // A heal can hide an entire hit in the net HP delta: 14 -> 34 -> 24.
    reply.move_start(true, 34);
    assert!(recharge_due(true, reply.loss(24), false, beam));
    reply.move_start(true, 34);
    reply.residual(34);
    assert!(!recharge_due(true, reply.loss(30), false, beam));
    assert!(!recharge_due(true, Some(10), true, beam));
    assert!(!recharge_due(
        true,
        Some(10),
        false,
        "TRAINER SENT OUT SEADRA!"
    ));
    assert!(!recharge_due(false, Some(10), false, "FOE USED BITE!"));
}
#[test]
fn recoil_is_not_part_of_the_enemy_hit() {
    let mut h = Reply::default();
    h.move_start(true, 20);
    h.move_start(false, 12);
    assert_eq!(h.loss(10), Some(8));
    assert_eq!(h.loss(9), None);
    h.move_start(true, 22);
    h.residual(8);
    assert_eq!(h.loss(6), Some(14));
    h.move_start(false, 20);
    h.move_start(true, 18);
    assert_eq!(h.loss(10), Some(8));
}
mod storm;
mod transform;
#[derive(Default)]
pub(super) struct Intel {
    replica: transform::Trace,
    storm: storm::Storm,
    pub delayed: tree::Clock,
    pub perish: tree::Countdown,
    pub observed: Reply,
    pub interrupted: Option<String>,
    // Built from the hash-checked stock reference and already displayed moves.
    public_moves: Vec<crate::rom::Move>,
    tells: Tells,
    pub use_smart: bool,
    pub post_ko_residual: bool,
    pub gym_tail: u8,
    pub pp_reserve: bool,
    pub runner_bst: u16,
    pub stages: crate::player::setup::Stages,
    pub aim: i8,
    pub setup_allowed: bool,
    pub reserves: u8,
    pub sent: u8,
    weather: Option<u8>,
    last_loss: Option<u32>,
    strongest_physical: Option<bool>,
    ohko_risk: bool,
    pub scouts: usize,
    pub seek: bool,
    pub pp_low: bool,
    asleep: bool,
    reflect: bool,
    roots: bool,
    evasion: i8,
    speed_stage: i8,
    foe_aim: i8,
    psywave: bool,
    recharge: bool,
    solar_release: bool,
    paralyzed: bool,
    frozen: bool,
    confused: bool,
    own_confused: bool,
    tempo: Option<bool>,
    turns: u32,
    last_speed: u32,
    pub rejected: Vec<String>,
}
pub(super) struct Plan {
    pub action: String,
    pub goal: String,
    pub alternative: Option<String>,
    pub analysis: String,
}
impl Plan {
    pub fn simple(action: &str, goal: &str) -> Self {
        Self {
            action: action.into(),
            goal: goal.into(),
            analysis: String::new(),
            alternative: None,
        }
    }
}
fn update_stage(stage: i8, l: &str) -> i8 {
    let n = if l.contains("SHARPLY") || l.contains("HARSHLY") {
        2
    } else {
        1
    };
    (stage
        + if l.contains("ROSE") {
            n
        } else if l.contains("FELL") {
            -n
        } else {
            0
        })
    .clamp(-6, 6)
}
#[test]
fn lansat_does_not_erase_the_water_spout_window() {
    let mut reply = Reply::default();
    let berry = "FOE MEWTWO USED LANSAT BERRY TO HUSTLE!";
    reply.announced("BLAZIKEN USED CROSS CHOP!", 18);
    reply.announced("FOE MEWTWO USED WATER SPOUT!", 18);
    reply.announced(berry, 8);
    assert_eq!(reply.loss(8), Some(10));
    reply.announced(berry, 8);
    assert_eq!(reply.loss(8), None);
    let mut notes = Notes::default();
    notes.record("FOE MEWTWO USED DESTINY BOND!");
    notes.record(berry);
    assert!(notes.destiny);
    notes.record("FOE MEWTWO USED BONEMERANG!");
    assert!(!notes.destiny);
    assert!(charged_solar(&format!(
        "FOE MEWTWO TOOK IN SUNLIGHT!\n{berry}"
    )));
}
fn charged_solar(lines: &str) -> bool {
    for l in lines
        .lines()
        .rev()
        .filter(|l| !crate::player::berry_hustle(l))
    {
        if l.contains(" SENT OUT ") {
            break;
        }
        if l.starts_with("FOE ") {
            if l.contains(" USED ") {
                return false;
            }
            if l.contains("TOOK IN SUNLIGHT") {
                return true;
            }
        }
    }
    false
}
#[test]
fn sunlight_is_not_a_free_turn() {
    let charge = "FOE VILEPLUME TOOK IN SUNLIGHT!\nWALREIN USED DRAGON RAGE!";
    assert!(charged_solar(charge));
    assert!(!charged_solar(&format!(
        "{charge}\nFOE VILEPLUME USED SOLARBEAM!"
    )));
    assert!(!charged_solar(&format!("{charge}\nLEADER SENT OUT GLOOM!")));
    assert!(!charged_solar("WALREIN TOOK IN SUNLIGHT!"));
}
fn own_rejection(l: &str) -> bool {
    !l.starts_with("FOE ")
        && (l.contains("WOULDN'T OBEY")
            || l.contains("CAN'T USE")
            || l.contains("TAUNT PREVENTS")
            || l.contains("EFFECT ALLOWS ONLY"))
}
#[test]
fn taunting_a_foe_does_not_reject_our_status_moves() {
    assert!(!own_rejection(
        "FOE WEEDLE CAN'T USE DEFENSE CURL AFTER THE TAUNT!"
    ));
    assert!(own_rejection(
        "SHUCKLE CAN'T USE ODOR SLEUTH AFTER THE TAUNT!"
    ));
    assert!(own_rejection(
        "CHOICE BAND'S EFFECT ALLOWS ONLY CONFUSE RAY TO BE USED!"
    ));
}
fn read_weather(l: &str) -> Option<u8> {
    if l.contains("SUNLIGHT GOT BRIGHT")
        || l.contains("SUNLIGHT IS STRONG")
        || l.contains("DROUGHT INTENSIFIED")
    {
        Some(70)
    } else if l.contains("DRIZZLE MADE IT RAIN")
        || l.contains("RAIN CONTINUES TO FALL")
        || l.contains("IT STARTED TO RAIN")
    {
        Some(2)
    } else if l.contains("RAIN STOPPED")
        || l.contains("SUNLIGHT FADED")
        || l.contains("SANDSTORM BREWED")
        || l.contains("SAND STREAM WHIPPED UP A SANDSTORM")
        || l.contains("STARTED TO HAIL")
    {
        Some(0)
    } else {
        None
    }
}
#[test]
fn sunlight_overrides_drizzle_until_fading() {
    let mut w = None;
    for l in [
        "POLITOED'S DRIZZLE MADE IT RAIN!",
        "FOE BLAZIKEN USED SUNNY DAY!",
        "THE SUNLIGHT GOT BRIGHT!",
        "POLITOED USED BUBBLEBEAM!",
    ] {
        w = read_weather(l).or(w)
    }
    assert_eq!(w, Some(70));
    assert_eq!(read_weather("THE SUNLIGHT FADED."), Some(0));
}
#[test]
fn detour_only_after_recovery() {
    let mut intel = Intel {
        pp_low: true,
        ..Default::default()
    };
    let opts = ["rival", "skip"];
    assert_eq!(intel.field(&opts, 52, 52, 0).unwrap().action, "rival");
    assert_eq!(intel.field(&opts, 52, 52, 8).unwrap().action, "skip");
    assert_eq!(intel.field(&opts, 28, 52, 0).unwrap().action, "skip");
}
/// The two fixed Pewter teams are separated by a trainer change but no
/// Center. The optional earlier rival cannot be used as a team counter.
pub(super) fn pewter_tail(map: u32, defeated: u8, sent: u8, meds: &[(usize, u32, u32)]) -> u8 {
    if map != 6002 || !matches!(meds, [(_, 13, 20)]) {
        return 0;
    }
    match (defeated, sent) {
        (0, 1..=2) => 8 - sent,
        (1, 1..=6) => 6 - sent,
        _ => 0,
    }
}
#[test]
fn pewter_value_only_for_the_tested_window() {
    let small = [(7, 13, 20)];
    for (won, sent, expected) in [
        (0, 0, 0),
        (0, 1, 7),
        (0, 2, 6),
        (0, 3, 0),
        (1, 1, 5),
        (1, 4, 2),
        (1, 5, 1),
        (1, 6, 0),
        (2, 1, 0),
    ] {
        assert_eq!(pewter_tail(6002, won, sent, &small), expected);
    }
    assert_eq!(pewter_tail(1000, 0, 1, &small), 0);
    assert_eq!(pewter_tail(6002, 1, 4, &[]), 0);
    assert_eq!(pewter_tail(6002, 1, 4, &[(2, 44, 20)]), 0);
    assert_eq!(pewter_tail(6002, 1, 4, &[(2, 22, 50)]), 0);
    assert_eq!(pewter_tail(6002, 1, 4, &[(2, 13, 20), (3, 18, 0)]), 0);
}
// Price scarce attacks only in the evaluated stretch: Game Corner poster
// guard and Rocket Hideout floors. The public map, not the opposing roster,
// selects the policy; the elevator isn't a battle map.
pub(super) fn hideout_segment(lab: bool, map: u32) -> bool {
    !lab && matches!(map, 10014 | 1042..=1045)
}
#[test]
fn hideout_does_not_change_earlier_gyms_or_other_caves() {
    for map in [10014, 1042, 1043, 1044, 1045] {
        assert!(hideout_segment(false, map));
        assert!(!hideout_segment(true, map));
    }
    for map in [1000, 10016, 1041, 1046, 1081, 1082, 9006, 1092, 3006] {
        assert!(!hideout_segment(false, map));
    }
}
pub(super) fn smart_segment(lab: bool, map: u32, wins: usize) -> bool {
    !lab && map == 1000 && matches!(wins, 1 | 2)
}
#[derive(Default)]
struct Tells {
    seen: [usize; 4],
    last: Option<(usize, u32)>,
    // A stronger regular attack must not erase the threat of a faster finisher.
    priority: Option<(usize, u32)>,
}
impl Tells {
    fn record(&mut self, id: usize) {
        if (1..=354).contains(&id)
            && !self.seen.contains(&id)
            && let Some(x) = self.seen.iter_mut().find(|x| **x == 0)
        {
            *x = id;
        }
    }
    fn loss(&mut self, announced: Option<usize>, loss: u32) {
        if let Some(id) = announced
            && self.seen.contains(&id)
            && loss > 0
        {
            self.last = Some((id, loss));
            // Gen III Quick Attack, Mach Punch and ExtremeSpeed. Fake Out
            // cannot repeat and is deliberately excluded.
            if matches!(id, 98 | 183 | 245) {
                self.priority = Some((id, loss));
            }
        }
    }
}
#[test]
fn normal_hit_does_not_erase_mach_punch() {
    let mut tells = Tells::default();
    tells.loss(Some(183), 10);
    assert_eq!(tells.priority, None);
    for (id, d) in [(183, 9), (183, 10), (69, 30), (69, 30)] {
        tells.record(id);
        tells.loss(Some(id), d);
    }
    assert_eq!(tells.last, Some((69, 30)));
    assert_eq!(tells.priority, Some((183, 10)));
    let mut fresh = Tells::default();
    fresh.record(252);
    fresh.loss(Some(252), 12);
    assert!(fresh.priority.is_none());
}
#[test]
fn only_first_two_forest_trainers_and_displayed_moves() {
    assert!(smart_segment(false, 1000, 1));
    assert!(smart_segment(false, 1000, 2));
    assert!(!smart_segment(false, 1000, 3));
    assert!(!smart_segment(true, 4003, 0));
    assert!(!smart_segment(false, 6002, 2));
    let mut tells = Tells::default();
    tells.loss(Some(87), 10);
    assert_eq!(tells.last, None);
    for id in [0, 87, 87, 66, 355] {
        tells.record(id)
    }
    tells.loss(Some(87), 10);
    tells.loss(None, 20);
    assert_eq!(tells.last, Some((87, 10)));
    assert_eq!(tells.seen, [87, 66, 0, 0]);
}
impl Intel {
    pub(super) fn storm_ticks(&self) -> [u8; 2] {
        self.storm.ticks()
    }
    pub(super) fn carry_goldeen(&mut self) {
        // The fixed journal shows 12 turns (including the Potion), not 320.
        // Mimic was replaced by Taunt. The last Mud Shot took five HP.
        self.sent = 1;
        self.turns = 12;
        self.last_speed = 4;
        self.tempo = Some(false);
        self.stages = crate::player::setup::Stages([0, 0, -6, 0, 0]);
        for id in [341, 186, 269, 164] {
            self.tells.record(id);
        }
        self.tells.last = Some((341, 5));
        self.strongest_physical = Some(true);
    }
    pub(super) fn carry_hypno(&mut self) {
        // All six send-outs and both moves were in the fixed journal.
        self.sent = 6;
        self.turns = 5;
        self.last_speed = 23;
        self.stages = crate::player::setup::Stages([-1, -1, 0, 0, 0]);
        self.tells.record(192); // Zap Cannon
        self.tells.record(50); // Disable
    }
    pub(super) fn carry_thief(&mut self) {
        self.sent = 2;
        self.turns = 1;
        self.last_speed = 19;
        self.stages = crate::player::setup::Stages([-2, -2, 0, 0, 0]);
    }
    pub(super) fn track_transform(
        &mut self,
        lines: &str,
        v: &View,
        own: crate::scout::Actor,
        stages: crate::player::setup::Stages,
        notes: &mut Notes,
    ) -> bool {
        if self.replica.observe(lines, v, own, stages) {
            self.tempo = None;
            self.speed_stage = 0;
            self.foe_aim = 0;
            self.evasion = 0;
            self.tells = Tells::default();
            self.strongest_physical = None;
            self.ohko_risk = false;
            self.psywave = false;
            notes.after_transform();
        }
        self.replica.form().is_some()
    }
    pub fn update(&mut self, lines: &str, v: &View, r: &Rom, notes: &mut Notes) {
        let pending = self.interrupted.take();
        let lines = pending.as_deref().unwrap_or(lines);
        self.delayed.advance(lines, v);
        if self.public_moves.is_empty() {
            self.public_moves = (1..=354)
                .map(|i| r.attack(i))
                .collect::<crate::Result<Vec<_>>>()
                .expect("checked stock move catalog");
        }
        let mut announced_id = None;
        let mut first = None;
        let mut our = None;
        let mut their = None;
        let mut foe = false;
        let mut crit = false;
        let mut physical = None;
        if self.last_speed != v.mine.stats[3] {
            self.tempo = None;
            self.last_speed = v.mine.stats[3]
        }
        self.recharge = false;
        self.solar_release = charged_solar(lines);
        let mut recharging_move = false;
        let mut foe_missed = false;
        for l in lines
            .lines()
            .filter(|line| !crate::player::berry_hustle(line))
        {
            self.storm.observe(l);
            if let Some(w) = read_weather(l) {
                if self.weather != Some(w) {
                    notes.enemy_changed();
                    notes.incoming = 0;
                }
                self.weather = Some(w);
            }
            if !l.starts_with("FOE ") {
                if l.contains(" WOULD LIKE TO BATTLE!")
                    || l.contains("SNAPPED OUT")
                    || l.contains("CURED ITS CONFUSION")
                {
                    self.own_confused = false;
                }
                if l.contains(" IS CONFUSED")
                    || l.contains(" BECAME CONFUSED")
                    || l.contains(" WAS CONFUSED")
                {
                    self.own_confused = true;
                }
            }
            if l.contains(" WOULD LIKE TO BATTLE!") {
                self.sent = 0;
                self.weather = None;
                self.reflect = false;
                self.turns = 0;
            }
            if l.contains(" SENT OUT ") {
                self.tells = Tells::default();
                announced_id = None;
                self.sent = self.sent.saturating_add(1);
                self.evasion = 0;
                self.foe_aim = 0;
                self.psywave = false;
                self.strongest_physical = None;
                self.ohko_risk = false;
                physical = None;
                self.speed_stage = 0;
                recharging_move = false;
                self.asleep = false;
                self.roots = false;
                self.paralyzed = false;
                self.frozen = false;
                self.confused = false;
                self.tempo = None;
                self.turns = 0;
                self.rejected.clear();
                our = None;
                their = None;
                first = None;
                crit = false;
            }
            if !l.starts_with("FOE ") && l.contains(" USED ") {
                self.rejected.clear();
            }
            if own_rejection(l) {
                self.rejected.push(l.into());
            }
            if l.starts_with("FOE ") {
                if l.contains("PLANTED ITS ROOTS")
                    || l.contains("ABSORBED NUTRIENTS WITH ITS ROOTS")
                {
                    self.roots = true;
                }
                if l.contains("FELL ASLEEP") || l.contains("FAST ASLEEP") {
                    self.asleep = true
                }
                if l.contains("WOKE UP") || l.contains(" USED ") && !l.contains("SLEEP TALK") {
                    self.asleep = false
                }
                if l.contains(" IS CONFUSED")
                    || l.contains(" BECAME CONFUSED")
                    || l.contains(" WAS CONFUSED")
                {
                    self.confused = true;
                }
                if l.contains("SNAPPED OUT") || l.contains("CURED ITS CONFUSION") {
                    self.confused = false;
                }
                if l.contains("FROZEN SOLID") || l.contains("WAS FROZEN") {
                    self.frozen = true;
                }
                if l.contains("THAWED") || l.contains(" USED ") {
                    self.frozen = false;
                }
                if l.contains("IS PARALYZED") || l.contains("WAS PARALYZED") {
                    self.paralyzed = true;
                    self.tempo = None
                }
                if l.contains("ACCURACY") {
                    self.foe_aim = update_stage(self.foe_aim, l);
                }
                if l.contains("EVASIVENESS") {
                    self.evasion = update_stage(self.evasion, l);
                }
                if l.contains("SPEED ROSE") || l.contains("SPEED FELL") {
                    self.speed_stage = update_stage(self.speed_stage, l);
                    self.tempo = None;
                    first = None;
                }
            }
            if l.contains("FOE'S REFLECT RAISED") {
                self.reflect = true;
                notes.enemy_changed()
            }
            if l.contains("FOE'S REFLECT WORE OFF") {
                self.reflect = false;
                notes.enemy_changed()
            }
            if l.starts_with("FOE ") && l.contains("TOOK IN SUNLIGHT") {
                their = Some(0);
                first.get_or_insert(false);
                self.tells.record(76);
            }
            if let Some((who, name)) = l.split_once(" USED ") {
                foe = who.starts_with("FOE ");
                let name = name.trim_end_matches('!');
                let announced = self.public_moves.iter().find(|m| m.name == name);
                let prio = announced.map(|m| m.priority);
                if foe {
                    announced_id = announced.map(|m| m.id);
                    if let Some(id) = announced_id {
                        self.tells.record(id);
                    }
                    self.ohko_risk |= announced.as_ref().is_some_and(|m| {
                        matches!(m.id, 12 | 32 | 90 | 329)
                            && v.mine.ability != 5
                            && v.level >= v.mine.level
                            && !(m.id == 90 && v.mine.ability == 26)
                            && v.mine
                                .types
                                .iter()
                                .all(|&x| r.chart[m.kind as usize][x as usize] > 0)
                    });
                    physical = announced
                        .filter(|m| m.power > 0 && !matches!(m.id, 237 | 311))
                        .map(|m| m.kind <= 8);
                    self.psywave = name == "PSYWAVE";
                    recharging_move = matches!(
                        name,
                        "FRENZY PLANT" | "BLAST BURN" | "HYDRO CANNON" | "HYPER BEAM"
                    );
                    their = prio
                } else {
                    our = prio
                }
                first.get_or_insert(!foe);
            }
            if foe && l.contains("ATTACK MISSED") {
                foe_missed = true;
            }
            if foe && l.contains("CRITICAL HIT") {
                crit = true
            }
        }
        if our.is_some()
            && our == their
            && !lines.contains("SPEED ")
            && !lines.contains("PARALYZ")
            && !lines.contains("DUG A HOLE")
        {
            self.tempo = first;
        }
        let before = notes.incoming;
        notes.observe(v);
        self.last_loss = self
            .observed
            .loss(v.hp)
            .filter(|_| !lines.contains(" SENT OUT "));
        // Potion use deliberately clears notes.previous: there is no attack
        // whose bar change we should learn. It does NOT erase an opponent's
        // hit after the heal. Use the reply window, not net turn HP.
        self.recharge = recharge_due(recharging_move, self.last_loss, foe_missed, lines);
        if let Some(loss) = self.last_loss {
            let estimated = if crit { loss.div_ceil(2) } else { loss };
            if estimated > 0 && estimated >= before {
                self.strongest_physical = physical;
            }
            if !foe_missed && physical.is_some() {
                self.tells.loss(announced_id, estimated);
            }
            notes.incoming = before.max(estimated);
        } else if crit {
            notes.incoming = before.max(notes.incoming.div_ceil(2))
        }
        // Forest decisions use the current Summary, not stale level-five
        // stats from before the lab reward and every subsequent move offer.
        self.pp_low = v
            .moves
            .iter()
            .zip(v.pp)
            .filter(|(m, _)| m.power >= 50)
            .map(|(_, pp)| pp)
            .sum::<u32>()
            <= 5;
    }
    pub fn plan(
        &mut self,
        v: &View,
        notes: &mut Notes,
        chart: &crate::rom::Chart,
        actions: &[String],
        meds: &[(usize, u32, u32)],
        status: u32,
    ) -> Option<Plan> {
        let mut mask = 0u8;
        for i in 0..4 {
            if actions.contains(&format!("move{}", i + 1)) {
                mask |= 1 << i
            }
        }
        let med = meds
            .iter()
            .filter(|x| x.2 > 0)
            .max_by_key(|x| (x.2.min(v.mine.stats[0] - v.hp), std::cmp::Reverse(x.2)));
        let cure = meds.iter().find(|x| x.2 == 0);
        if cure.is_some() {
            mask |= 32;
        }
        if med.is_some() {
            mask |= 16;
        }
        if self.rejected.len() > 2 {
            return None;
        }
        let copied = self.replica.attacks();
        let ctx = Context {
            #[cfg(test)]
            omit_crash: false,
            #[cfg(test)]
            test_bag_price: None,
            replica: self.replica.form(),
            last_physical: self.strongest_physical,
            priority_hit: self.tells.priority,
            pp_reserve: self.pp_reserve,
            runner_bst: self.runner_bst,
            share_hits: true,
            repeat_accuracy: self
                .tells
                .last
                .filter(|(_, loss)| *loss == notes.incoming)
                .and_then(|(id, _)| self.public_moves.get(id - 1))
                .map(|m| match (m.id, self.weather) {
                    (87, Some(2)) => 100,
                    (87, Some(70)) => 50,
                    _ => crate::player::accuracy(m, 0),
                }),
            weather: self.weather,
            mask,
            full_restore: status != 0 && med.is_some_and(|m| m.1 == 19),
            immobilized: status & 0x27 != 0,
            heal: med.map_or(0, |x| x.2),
            seen_faster: self.tempo,
            asleep: self.asleep,
            foe_paralyzed: self.paralyzed,
            foe_frozen: self.frozen,
            foe_confused: self.confused,
            own_confused: self.own_confused,
            smart: self.use_smart,
            recharge: self.recharge,
            solar_release: self.solar_release,
            stages: self.stages,
            reserves: self.reserves,
            forest_carry: false,
            forest_sets: false,
            gym_tail: self.gym_tail,
            post_ko_residual: self.post_ko_residual,
            storm_ticks: self.storm_ticks(),
            delayed: self.delayed.pending,
            perish: self.perish,
            repeat_id: self
                .tells
                .last
                .filter(|(_, loss)| *loss == notes.incoming)
                .map(|(id, _)| id),
            ohko_risk: self.ohko_risk,
            can_setup: self.setup_allowed,
            evasion: (self.evasion - self.aim).clamp(-6, 6),
            accuracy_drop: self.foe_aim.min(0).unsigned_abs(),
            psywave: self.psywave,
            speed_stage: self.speed_stage,
            roots: self.roots,
            reflect: self.reflect,
            poisoned: status & 0x88 != 0,
            burn: status & 16 != 0,
            paralyzed: status & 64 != 0,
            first_turn: self.turns == 0,
        };
        let result = if ctx.smart || copied.is_some() {
            let pool = tree::Pool {
                all: &self.public_moves,
                seen: copied.unwrap_or(self.tells.seen),
                last: self.tells.last,
            };
            tree::search_with(
                v,
                notes,
                chart,
                ctx,
                if v.lab { 6144 } else { 12288 },
                Some(pool),
            )?
        } else {
            tree::search(v, notes, chart, ctx, if v.lab { 6144 } else { 12288 })?
        };
        let predictor = if copied.is_some() {
            "observed-transform"
        } else if ctx.smart {
            "smart-partial"
        } else if ctx.priority_hit.is_some() {
            "pressure+seen-priority"
        } else {
            "pressure"
        };
        let action = |i: usize| {
            if i < 4 {
                format!("move{}", i + 1)
            } else {
                format!(
                    "item{}",
                    if i == 4 {
                        med.unwrap().0
                    } else {
                        cure.unwrap().0
                    }
                )
            }
        };
        let plan = Plan {
            action: action(result.first),
            alternative: result.second.map(action),
            goal: format!(
                "Maximize survival against 48 hypothetical spreads; {}.",
                if v.lab {
                    "finish the lab"
                } else if v.long_window {
                    "protect PP and medicine through the next forced fights"
                } else {
                    "carry health into the next foe"
                }
            ),
            analysis: format!(
                "Tree: nodes={} transitions={} predictor={predictor} reply-window-loss={:?} next-order-hint={:?} asleep={} reflect={} heal={:?} cure={:?} weather={:?} {}",
                result.nodes,
                result.transitions,
                self.last_loss,
                self.tempo,
                self.asleep,
                self.reflect,
                med.map(|m| m.0),
                cure.map(|m| m.0),
                self.weather,
                result.report
            ),
        };
        self.turns += 1;
        if result.first < 4 {
            notes.remember_status(v, result.first, ctx.poisoned || ctx.paralyzed)
        } else {
            notes.previous = None
        }
        Some(plan)
    }
    pub fn field(&mut self, opts: &[&str], hp: u32, max: u32, status: u32) -> Option<Plan> {
        let (action, goal) = match opts {
            ["scout"] => (
                "scout",
                "A restricted starter needs a legal replacement before another trainer.",
            ),
            ["center", "scout"] => (
                "center",
                "Recover before risking another catch; replacement still required.",
            ),
            ["keep", "scout"] if self.seek => (
                "scout",
                "The pre-encounter comparison favors scouting. Accept travel risk for a better chance through the first two trainers.",
            ),
            ["keep", "scout"] => (
                "keep",
                "Take the known runner into Forest rather than risk encounters and an unknown moveset.",
            ),
            ["press", "center"] if hp * 10 < max * 9 || status != 0 || self.pp_low => (
                "center",
                "Recover lost health, status or scarce PP before the next trainer while a Center is legal.",
            ),
            ["press", "center"] => (
                "press",
                "Preserve high health and avoid extra wild encounters on the return trip.",
            ),
            ["rival", "skip"] if hp == max && status == 0 => (
                "rival",
                "Take the two level-14 opponents for XP, then heal before the eight-foe Pewter commitment.",
            ),
            ["rival", "skip"] => ("skip", "Avoid a risky optional rival before Pewter."),
            _ => return None,
        };
        Some(Plan::simple(action, goal))
    }
}
