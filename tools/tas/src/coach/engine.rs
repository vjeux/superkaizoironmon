//! Fast review seat. The planner has no core, file, timing or randomizer handle.
use crate::{
    player::{
        self, Notes, View,
        tree::{self, Context},
    },
    rom::Rom,
};
#[derive(Default)]
pub(super) struct Intel {
    pub scouts: usize,
    pub seek: bool,
    pub risk: bool,
    pub pp_low: bool,
    asleep: bool,
    reflect: bool,
    roots: bool,
    evasion: i8,
    speed_stage: i8,
    recharge: bool,
    paralyzed: bool,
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
impl Intel {
    pub fn update(&mut self, lines: &str, v: &View, r: &Rom, notes: &mut Notes) {
        let mut first = None;
        let mut our = None;
        let mut their = None;
        let mut foe = false;
        let mut crit = false;
        if self.last_speed != v.mine.stats[3] {
            self.tempo = None;
            self.last_speed = v.mine.stats[3]
        }
        self.recharge = false;
        let mut recharging_move = false;
        let mut foe_missed = false;
        for l in lines.lines() {
            if l.contains(" WOULD LIKE TO BATTLE!") {
                self.reflect = false;
                self.turns = 0;
            }
            if l.contains(" SENT OUT ") {
                self.evasion = 0;
                self.speed_stage = 0;
                recharging_move = false;
                self.asleep = false;
                self.roots = false;
                self.paralyzed = false;
                self.tempo = None;
                self.turns = 0;
                self.rejected.clear();
                our = None;
                their = None;
                first = None;
                crit = false;
            }
            if l.contains("WOULDN'T OBEY")
                || l.contains("CAN'T USE")
                || l.contains("TAUNT PREVENTS")
                || l.contains("EFFECT ALLOWS ONLY")
            {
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
                if l.contains("IS PARALYZED") || l.contains("WAS PARALYZED") {
                    self.paralyzed = true;
                    self.tempo = None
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
            if let Some((who, name)) = l.split_once(" USED ") {
                foe = who.starts_with("FOE ");
                let name = name.trim_end_matches('!');
                let prio = (1..=354)
                    .filter_map(|i| r.attack(i).ok())
                    .find(|m| m.name == name)
                    .map(|m| m.priority);
                if foe {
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
        self.recharge = recharging_move
            && notes.previous.is_some_and(|prev| u32::from(prev.4) > v.hp)
            && !lines.contains("MUST RECHARGE")
            && !foe_missed
            && !lines.contains("DUG A HOLE");
        let before = notes.incoming;
        notes.observe(v);
        if crit {
            notes.incoming = before.max(notes.incoming.div_ceil(2))
        }
        if v.lab {
            self.seek = (!player::has_offense(v)
                || v.mine.stats[0] < 19
                || v.mine.stats[1].max(v.mine.stats[4]) < 10)
                && v.mine.stats[3] >= 10;
            self.risk = v.mine.stats[3] <= 10 || v.mine.stats[2].min(v.mine.stats[5]) < 10;
        }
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
        if med.is_some() {
            mask |= 16;
        }
        if self.rejected.len() > 2 {
            return None;
        }
        let ctx = Context {
            mask,
            heal: med.map_or(0, |x| x.2),
            seen_faster: self.tempo,
            asleep: self.asleep,
            foe_paralyzed: self.paralyzed,
            recharge: self.recharge,
            evasion: self.evasion,
            speed_stage: self.speed_stage,
            roots: self.roots,
            reflect: self.reflect,
            poisoned: status & 0x88 != 0,
            burn: status & 16 != 0,
            paralyzed: status & 64 != 0,
            first_turn: self.turns == 0,
        };
        let result = tree::search(v, notes, chart, ctx, if v.lab { 6144 } else { 12288 })?;
        let action = |i: usize| {
            if i < 4 {
                format!("move{}", i + 1)
            } else {
                format!("item{}", med.unwrap().0)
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
                "Tree: nodes={} transitions={} next-order-hint={:?} asleep={} reflect={} heal={:?} {}",
                result.nodes,
                result.transitions,
                self.tempo,
                self.asleep,
                self.reflect,
                med.map(|m| m.0),
                result.report
            ),
        };
        self.turns += 1;
        if result.first < 4 {
            notes.remember(v, result.first)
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
                "Limited offense or bulk and enough speed to scout: seek a better runner before Forest.",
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
            ["rival", "skip"] if !self.risk && hp == max && status == 0 && !self.pp_low => (
                "rival",
                "Take the extra experience before a locked gym when healthy and stocked.",
            ),
            ["rival", "skip"] => ("skip", "Avoid a risky optional rival before Pewter."),
            _ => return None,
        };
        Some(Plan::simple(action, goal))
    }
}
