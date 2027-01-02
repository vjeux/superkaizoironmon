//! Pure strategy. This module receives a player view and fixed Gen III
//! mechanics. It has no link to a game instance, world, game file or seed.
pub mod crossing;
pub(crate) mod insurance;
pub mod race;
pub mod setup;
pub mod tree;
use crate::{
    rom::{Chart, Move, Species},
    scout::Actor,
};
#[derive(Clone)]
pub struct View {
    pub mine: Actor,
    pub hp: u32,
    pub moves: [Move; 4],
    pub pp: [u32; 4],
    pub foe: Species,
    pub level: u32,
    pub pixels: u32,
    pub lab: bool,
    pub disabled: usize,
    pub last_forbidden: usize,
    pub long_window: bool,
}
// Four possible slots; store only effects that change the decision. A fixed
// ASCII key compares exact public move names, not a lossy string hash.
#[derive(Clone, Copy, Default, PartialEq, Eq, Debug)]
pub struct Name([u8; 13]);
impl Name {
    pub fn from_display(s: &str) -> Option<Self> {
        if s.len() > 13 || s.is_empty() || s.as_bytes().contains(&0) {
            return None;
        }
        let mut key = Self::default();
        key.0[..s.len()].copy_from_slice(s.as_bytes());
        Some(key)
    }
}
#[derive(Clone, Copy, Default)]
pub struct Notes {
    pub previous: Option<(u16, u8, u8, u8, u16)>,
    ineffective: u8,
    damage: [u8; 4],
    // Only a clean hit committed while already poisoned or paralyzed may
    // serve as a boosted Facade anchor. A later ailment isn't evidence.
    pending_facade: bool,
    boosted_facade: Option<u8>,
    pub incoming: u32,
    pub immunity: u8,
    pub reported_miss: bool,
    pub used_pp: u32,
    pub no_progress: [u8; 18],
    pub transformed_type: Option<u8>,
    counter: bool,
    mirror: bool,
    explosive: bool,
    pub destiny: bool,
    pub enemy_def: [i8; 2],
    pub critical: bool,
    pub saw_our_attack: bool,
    // A net bar change can combine our attack with another event. Keep
    // the last uncontaminated hit instead of learning the combined delta.
    bar_changed_elsewhere: bool,
    pub last_foe_action: bool,
    pub poison: bool,
    pub choice_band: Option<Name>,
    pub sealed: [Name; 4],
    blocked: bool,
}
pub(crate) fn legal(m: &Move, ab: u8, lab: bool) -> bool {
    legal_for(m, ab, lab, 0)
}
// Zero means the active runner's identity has not been verified. Keep the
// separate 400–410 exception closed: a possible future evolution is not a
// commitment that the runner will actually evolve.
pub(crate) fn power_exception(ab: u8, bst: u16) -> bool {
    matches!(ab, 37 | 74) && (1..=399).contains(&bst)
}
pub(crate) fn legal_for(m: &Move, ab: u8, lab: bool, bst: u16) -> bool {
    m.id != 0
        && !matches!(
            m.id,
            15 | 19
                | 57
                | 70
                | 127
                | 148
                | 249
                | 291
                | 120
                | 153
                | 165
                | 102
                | 144
                | 118
                | 214
                | 274
                | 271
                | 119
                | 166
                | 235
                | 156
                | 105
                | 135
                | 208
                | 215
                | 234
                | 236
                | 273
                | 220
                | 147
                | 73
        )
        && (lab || power_exception(ab, bst) || !(matches!(ab, 37 | 74) && m.kind <= 8))
}
pub fn has_offense(v: &View) -> bool {
    v.moves.iter().any(|m| {
        legal(m, v.mine.ability, false)
            && offensive(m)
            && (matches!(m.id, 49 | 82 | 69 | 101)
                || power(m, v.mine.stats[0], v.mine.stats[0], false) >= 55
                    && accuracy(m, v.mine.ability) >= 75)
    })
}
#[test]
fn conversion_two_replaces_the_last_revealed_type() {
    let mut n = Notes::default();
    n.record("FOE SPINDA USED CONVERSION 2!");
    n.record("BUT IT FAILED!");
    assert_eq!(n.transformed_type, None);
    n.record("FOE SPINDA TRANSFORMED INTO THE POISON TYPE!");
    assert_eq!(n.transformed_type, Some(3));
    n.previous = Some((1, 8, 1, 32, 18));
    n.no_progress[2] = 2;
    n.record("FOE SPINDA TRANSFORMED INTO THE ROCK TYPE! ");
    assert_eq!(n.transformed_type, Some(5));
    assert!(n.previous.is_none());
    assert_eq!(n.no_progress[2], 0);
    n.record("TRAINER SENT OUT SPINDA!");
    assert_eq!(n.transformed_type, None);
}
#[test]
fn learn_from_clean_hits_not_berry_or_residual_turns() {
    let mut v = View {
        mine: Actor {
            stats: [34, 12, 21, 24, 34, 12],
            level: 9,
            types: [0; 2],
            ability: 53,
        },
        hp: 28,
        moves: Default::default(),
        pp: [15; 4],
        foe: Species {
            id: 95,
            ..Default::default()
        },
        level: 9,
        pixels: 48,
        lab: false,
        disabled: 0,
        last_forbidden: 0,
        long_window: false,
    };
    v.moves[2] = Move {
        id: 185,
        kind: 17,
        power: 60,
        ..Default::default()
    };
    let mut n = Notes::default();
    let mut hit = |n: &mut Notes, pixels: u32, extra: &str| {
        n.remember(&v, 2);
        n.record("EXPLOUD USED FAINT ATTACK!");
        n.record("FOE ONIX USED MUD SHOT!");
        n.record(extra);
        v.pixels = pixels;
        v.pp[2] -= 1;
        n.observe(&v);
    };
    hit(&mut n, 29, "FOE ONIX'S ATTACK MISSED!");
    assert_eq!(n.damage[2], 19);
    hit(&mut n, 24, "FOE ONIX'S ORAN BERRY RESTORED HEALTH!");
    assert_eq!(n.damage[2], 19);
    hit(&mut n, 24, "FOE ONIX REGAINED HEALTH!");
    assert_eq!(n.no_progress[17], 0);
    hit(&mut n, 4, "FOE ONIX IS HURT BY POISON!");
    assert_eq!(n.damage[2], 19);
    hit(&mut n, 1, "EXPLOUD'S ORAN BERRY RESTORED HEALTH!");
    assert_eq!(n.damage[2], 3);
    n.record("TRAINER SENT OUT DRATINI!");
    assert_eq!(n.damage, [0; 4]);
}
/// Gen III EFFECT_RECHARGE, including Frenzy Plant. The extra turn is
/// incurred on a connecting hit, not on a miss or immunity.
pub(crate) const fn recharges(id: usize) -> bool {
    matches!(id, 63 | 307 | 308 | 338)
}
#[test]
fn all_four_recharge_attacks() {
    assert_eq!(
        (1..=354).filter(|&n| recharges(n)).collect::<Vec<_>>(),
        [63, 307, 308, 338]
    );
}
fn offensive(m: &Move) -> bool {
    offensive_at(m, m.power)
}
fn offensive_at(m: &Move, power: u8) -> bool {
    // The controller never uses Stockpile. A 100-power label on Spit Up
    // gives neither coverage nor usable PP without a stockpiled charge.
    if m.id == 255 {
        return false;
    }
    m.usable_at(power)
        || matches!(
            m.id,
            216 | 218
                | 49
                | 69
                | 82
                | 101
                | 315
                | 354
                | 338
                | 307
                | 308
                | 63
                | 91
                | 76
                | 340
                | 252
                | 175
                | 179
        )
}
fn power(m: &Move, hp: u32, max: u32, lab: bool) -> u8 {
    match m.id {
        216 => {
            if lab {
                28
            } else {
                56
            }
        }
        218 => {
            if lab {
                74
            } else {
                28
            }
        }
        284 | 323 => (150 * hp / max.max(1)).clamp(1, 150) as u8,
        24 | 41 | 155 | 3 | 4 | 31 | 42 | 131 | 140 | 154 | 198 | 292 | 331 | 333 | 350 => {
            m.power.saturating_mul(2)
        }
        67 => 50,
        175 | 179 => match hp * 48 / max.max(1) {
            0..=1 => 200,
            2..=4 => 150,
            5..=9 => 100,
            10..=16 => 80,
            17..=32 => 40,
            _ => 20,
        },
        _ => m.power,
    }
}
pub(crate) fn accuracy(m: &Move, ab: u8) -> u32 {
    let h = if m.accuracy == 0 {
        100
    } else {
        m.accuracy as u32
    };
    match ab {
        14 => (h * 13 / 10).min(100),
        55 if m.kind <= 8 && m.accuracy != 0 => h * 4 / 5,
        _ => h,
    }
}
/// Coverage over all ordinary public type matchups, excluding knowledge of
/// this game's encounters. Penalize losing the only reliable or high-PP hit.
pub(crate) fn loadout(moves: [&Move; 4], me: Actor, chart: &Chart) -> u64 {
    let mut total = 0;
    let mut budget = 0;
    for ty in (0..18).filter(|&t| t != 9) {
        let mut top = 0;
        let mut second = 0;
        for m in moves {
            if !legal(m, me.ability, false) || !offensive(m) {
                continue;
            }
            let off = me.stats[if m.kind <= 8 { 1 } else { 4 }];
            let p = match m.id {
                49 | 82 | 69 | 101 => 60,
                284 | 323 => 114,
                216 => 78,
                218 => 22,
                id if recharges(id) || matches!(id, 91 | 340 | 76) => 66,
                315 | 354 => 94,
                _ => power(m, 100, 100, false) as u32,
            };
            let stab = if me.types.contains(&m.kind) { 3 } else { 2 };
            let eff = chart[m.kind as usize][ty] as u64;
            let acc = u64::from(accuracy(m, me.ability));
            let v = u64::from(off) * u64::from(p) * stab * eff * acc * acc / 10000;
            if v > top {
                second = top;
                top = v
            } else if v > second {
                second = v
            }
            if ty == 0 {
                budget += m.pp.min(20) as u64;
            }
        }
        total += top + second / 4;
    }
    total * (35 + budget.min(40)) / 60
}
pub(crate) fn checkpoint_strength(me: Actor, moves: &[Move; 4], chart: &Chart) -> u64 {
    loadout(moves.each_ref(), me, chart) / 10000
        * u64::from(me.stats[3])
        * u64::from(me.stats[2].min(me.stats[5]))
}
/// Early fixed damage does not depend on either attack stat. Keep the
/// crossing-v1 input features stable; change only the learning decision. The
/// replacement is ranked by the coverage left in the other three slots.
pub(crate) fn fixed_lesson(me: Actor, set: &[Move; 4], new: &Move, chart: &Chart) -> Option<usize> {
    if me.level > 12 || !legal(new, me.ability, false) || !offensive(new) {
        return learn(me, set, new, chart);
    }
    let rage = |m: &Move| m.id == 82;
    if !set.iter().any(rage) && !rage(new) {
        return learn(me, set, new, chart);
    }
    let score = |moves: [&Move; 4]| {
        let has = moves.iter().any(|m| rage(m));
        let blank = Move::default();
        let rest = moves.map(|m| if rage(m) { &blank } else { m });
        (has, loadout(rest, me, chart))
    };
    let mut best = score(set.each_ref());
    let mut choice = None;
    for i in 0..4 {
        if matches!(set[i].id, 15 | 19 | 57 | 70 | 127 | 148 | 249 | 291) {
            continue;
        }
        let mut next = set.each_ref();
        next[i] = new;
        let value = score(next);
        if value > best {
            choice = Some(i);
            best = value;
        }
    }
    choice
}
#[test]
fn never_trade_spark_to_keep_an_unusable_spit_up() {
    let me = Actor {
        stats: [110, 72, 70, 44, 72, 74],
        level: 33,
        types: [5, 2],
        ability: 1,
    };
    let mut chart = [[10; 18]; 18];
    chart[13][11] = 20;
    chart[12][4] = 20;
    chart[12][5] = 20;
    let mv = |id, kind, power, accuracy, pp| Move {
        id,
        kind,
        power,
        accuracy,
        pp,
        ..Default::default()
    };
    let set = [
        mv(255, 0, 100, 100, 10),
        mv(172, 10, 60, 100, 25),
        mv(177, 2, 100, 95, 5),
        mv(209, 13, 65, 100, 20),
    ];
    let plant = mv(338, 12, 150, 90, 5);
    assert_eq!(fixed_lesson(me, &set, &plant, &chart), Some(0));
    assert!(!offensive(&set[0]));
    assert_eq!(fixed_lesson(me, &set, &set[0], &chart), None);
    assert_eq!(
        loadout(set.each_ref(), me, &chart),
        loadout([&Move::default(), &set[1], &set[2], &set[3]], me, &chart)
    );
}
#[test]
fn early_dragon_rage_uses_no_spa_multiplier() {
    let chart = [[10; 18]; 18];
    let mut me = Actor {
        stats: [42, 35, 23, 10, 9, 21],
        level: 9,
        types: [6, 8],
        ability: 56,
    };
    let mv = |id, kind, power, accuracy, pp| Move {
        id,
        kind,
        power,
        accuracy,
        pp,
        ..Default::default()
    };
    let rage = mv(82, 16, 1, 100, 10);
    let mut set = [
        mv(231, 8, 100, 75, 15),
        mv(47, 0, 0, 55, 15),
        mv(350, 5, 25, 80, 10),
        mv(337, 16, 80, 100, 15),
    ];
    let slot = fixed_lesson(me, &set, &rage, &chart).unwrap();
    assert_ne!(slot, 0);
    set[slot] = rage.clone();
    assert_ne!(
        fixed_lesson(me, &set, &mv(89, 4, 100, 100, 10), &chart),
        Some(slot)
    );
    me.level = 20;
    assert_eq!(
        fixed_lesson(me, &set, &rage, &chart),
        learn(me, &set, &rage, &chart)
    );
}
pub fn learn(me: Actor, set: &[Move; 4], new: &Move, chart: &Chart) -> Option<usize> {
    if !legal(new, me.ability, false) || !offensive(new) {
        return None;
    }
    let before = loadout(set.each_ref(), me, chart);
    let mut best = before;
    let mut result = None;
    for i in 0..4 {
        let mut next = set.each_ref();
        next[i] = new;
        let x = loadout(next, me, chart);
        if x > best {
            best = x;
            result = Some(i)
        }
    }
    result
}
fn damage(m: &Move, power: u8, me: Actor, foe: Actor, chart: &Chart) -> u32 {
    let base = me.hit_at(m, power, &foe, chart);
    if base == 0 {
        return 0;
    }
    match m.id {
        49 => 20,
        82 => 40,
        69 | 101 => me.level,
        _ => base,
    }
}
/// A hypothesis about the opponent, never the actual stat spread. The same
/// fixed grid is used for all attempts. Only species, level and visible health
/// constrain it; a hit observed on the HP bar updates our next estimate.
fn scenarios(v: &View) -> impl Iterator<Item = Actor> + '_ {
    scenarios_for(v, v.foe.base)
}
fn scenarios_for(v: &View, base: [u8; 6]) -> impl Iterator<Item = Actor> + '_ {
    // Fixed quadrature points are unrelated to the cartridge RNG. Bake the
    // six weights and their normalizer at compile time. Stream one foe at a
    // time including hypothetical attacks for racing versus healing.
    const GRID: [[u32; 7]; 48] = {
        let mut grid = [[0; 7]; 48];
        let mut k = 0;
        while k < 48 {
            let mut x = (k as u32 + 1) * 317;
            let mut i = 0;
            while i < 6 {
                x = x.wrapping_mul(1664525).wrapping_add(1013904223);
                grid[k][i] = (x >> 16) + 1;
                grid[k][6] += grid[k][i];
                i += 1;
            }
            k += 1;
        }
        grid
    };
    let bst = base.iter().map(|&x| u32::from(x)).sum::<u32>();
    GRID.iter().map(move |w| {
        let mut stats = [0; 6];
        for i in 0..6 {
            let b = 10 + u32::from(i == 0) * 10 + (bst - 70) * w[i] / w[6];
            stats[i] = (b * 2 + 12) * v.level / 100 + if i == 0 { v.level + 10 } else { 5 };
        }
        Actor {
            stats,
            types: v.foe.types,
            level: v.level,
            ability: 0,
        }
    })
}
/// Tempo is a prior, not a peek. Only ordinary equal-priority attacks are
/// compared. Ties and moves that can delay the first hit are shown separately.
pub(crate) fn tempo(v: &View) -> (usize, usize) {
    let mut before = 0;
    let mut equal = 0;
    for e in scenarios(v) {
        before += usize::from(v.mine.stats[3] > e.stats[3]);
        equal += usize::from(v.mine.stats[3] == e.stats[3]);
    }
    (before, equal)
}
/// The held-item text contains USED, but does not announce another move.
/// Keep it in the journal without supplying a spurious turn to the model.
pub(crate) fn berry_hustle(line: &str) -> bool {
    line.trim_end().ends_with(" USED LANSAT BERRY TO HUSTLE!")
}

impl Notes {
    /// Use lines from completed actions. A named immunity is much stronger
    /// evidence than a miss. Remember effects across attacks, not switches.
    pub fn record(&mut self, line: &str) {
        if berry_hustle(line) {
            return;
        }
        if line.contains(" SENT OUT ") || line.ends_with(" FAINTED! ") {
            *self = Self::default();
            return;
        }
        if let Some((_, x)) = line.split_once("EFFECT ALLOWS ONLY ")
            && let Some((name, _)) = x.split_once(" TO BE USED")
        {
            self.choice_band = Name::from_display(name);
            self.blocked |= self.choice_band.is_none();
        }
        if let Some((_, x)) = line.split_once("CAN'T USE THE SEALED ") {
            let Some(key) = Name::from_display(x.trim().trim_end_matches('!')) else {
                self.blocked = true;
                return;
            };
            if !self.sealed.contains(&key) {
                if let Some(slot) = self.sealed.iter_mut().find(|s| **s == Name::default()) {
                    *slot = key
                } else {
                    self.blocked = true
                }
            }
        }
        let foe = line.starts_with("FOE ");
        if let Some((_, name)) = line.split_once(" USED ") {
            self.last_foe_action = foe;
            if foe {
                let name = name.trim_end_matches('!');
                self.destiny = name == "DESTINY BOND";
                self.counter |= name == "COUNTER";
                self.mirror |= name == "MIRROR COAT";
                self.explosive |= matches!(name, "EXPLOSION" | "SELFDESTRUCT");
            } else {
                self.saw_our_attack = true
            }
        }
        if !self.last_foe_action
            && (line.contains("ATTACK MISSED")
                || line.contains("BUT IT FAILED")
                || line.contains("FAILED TO SPIT UP"))
        {
            // A failed prerequisite is not evidence of type immunity.
            self.reported_miss = true
        }
        if !self.last_foe_action && line.contains("CRITICAL HIT") {
            self.critical = true
        }
        if !foe {
            return;
        }
        for (name, ab) in [
            ("LEVITATE", 26),
            ("WATER ABSORB", 11),
            ("VOLT ABSORB", 10),
            ("FLASH FIRE", 18),
            ("SOUNDPROOF", 43),
            ("WONDER GUARD", 25),
            ("ROUGH SKIN", 24),
            ("LIQUID OOZE", 64),
        ] {
            if line.contains(name) {
                self.immunity = ab;
                break;
            }
        }
        if [
            "PROTECTED ITSELF",
            "SUBSTITUTE",
            "RESTORED HEALTH",
            "REGAINED HEALTH",
            "ABSORBED NUTRIENTS",
            "IS HURT BY",
            "IS BUFFETED",
            "HURT ITSELF",
            "HIT WITH RECOIL",
            "WAS HURT BY",
            "SAPPED BY LEECH SEED",
        ]
        .iter()
        .any(|msg| line.contains(msg))
        {
            self.bar_changed_elsewhere = true;
        }
        if line.contains(" IS POISONED")
            || line.contains("WAS POISONED")
            || line.contains("BADLY POISONED")
        {
            self.poison = true
        }
        if line.contains("COLOR CHANGE MADE IT THE ") || line.contains(" TRANSFORMED INTO THE ") {
            let types = [
                "NORMAL", "FIGHTING", "FLYING", "POISON", "GROUND", "ROCK", "BUG", "GHOST",
                "STEEL", "???", "FIRE", "WATER", "GRASS", "ELECTRIC", "PSYCHIC", "ICE", "DRAGON",
                "DARK",
            ];
            self.transformed_type = types
                .iter()
                .position(|t| line.trim_end().ends_with(&format!("THE {t} TYPE!")))
                .map(|i| i as u8);
            self.enemy_changed();
            self.ineffective = 0;
            self.no_progress = [0; 18];
        }
        for (i, stat) in ["DEFENSE", "SP. DEF"].iter().enumerate() {
            if line.contains(stat) {
                let amount = if line.contains("SHARPLY") || line.contains("HARSHLY") {
                    2
                } else {
                    1
                };
                if line.contains("ROSE") {
                    self.enemy_def[i] = (self.enemy_def[i] + amount).min(6);
                    self.damage = [0; 4]
                }
                if line.contains("FELL") {
                    self.enemy_def[i] = (self.enemy_def[i] - amount).max(-6);
                    self.damage = [0; 4]
                }
            }
        }
    }
    pub fn race(
        &mut self,
        v: &View,
        chart: &Chart,
        heal: u32,
        prices: race::Prices,
    ) -> Option<race::Act> {
        self.observe(v);
        let action = race::plan(v, self, chart, heal, prices)
            .or_else(|| self.baseline(v, chart).map(race::Act::Attack))?;
        match action {
            race::Act::Attack(pick) => self.remember(v, pick),
            race::Act::Heal => self.previous = None,
        }
        Some(action)
    }
    pub fn decide(&mut self, v: &View, chart: &Chart) -> Option<usize> {
        self.observe(v);
        self.baseline(v, chart)
    }
    pub(crate) fn after_transform(&mut self) {
        // Keep our own restrictions and the opponent's persistent status;
        // discard only estimates tied to the old defenses and moveset.
        self.enemy_changed();
        self.ineffective = 0;
        self.no_progress = [0; 18];
        self.enemy_def = [0; 2];
        self.incoming = 0;
        self.immunity = 0;
        self.transformed_type = None;
        self.counter = false;
        self.mirror = false;
        self.explosive = false;
        self.destiny = false;
    }
    pub(crate) fn enemy_changed(&mut self) {
        self.boosted_facade = None;
        self.pending_facade = false;
        self.damage = [0; 4];
        self.previous = None;
    }
    pub(crate) fn observe(&mut self, v: &View) {
        if let Some((species, level, slot, bar, hp)) = self.previous {
            let slot = slot as usize;
            if (species as usize, level as u32) == (v.foe.id, v.level) {
                self.incoming = self.incoming.max(u32::from(hp).saturating_sub(v.hp));
                let loss = bar.saturating_sub(v.pixels as u8);
                let kind = v.moves[slot].kind as usize;
                if self.saw_our_attack
                    && self.used_pp > v.pp[slot]
                    && !self.reported_miss
                    && !self.bar_changed_elsewhere
                {
                    if loss > 0 {
                        if v.moves[slot].id == 263 {
                            self.boosted_facade =
                                (self.pending_facade && !self.critical).then_some(slot as u8);
                        }
                        self.damage[slot] = if self.critical {
                            loss.div_ceil(2)
                        } else {
                            loss
                        };
                        self.no_progress[kind] = 0;
                    } else if v.pixels == u32::from(bar)
                        && v.moves[slot].power > 0
                        && !matches!(v.moves[slot].id, 138 | 173 | 255 | 264)
                    {
                        self.no_progress[kind] = self.no_progress[kind].saturating_add(1);
                        self.ineffective |= 1 << slot;
                    }
                }
            } else {
                *self = Self::default();
            }
        }
        self.critical = false;
        self.bar_changed_elsewhere = false;
        self.reported_miss = false;
        self.saw_our_attack = false;
    }
    fn baseline(&mut self, v: &View, chart: &Chart) -> Option<usize> {
        if self.blocked {
            return None;
        }
        let moves = &v.moves;
        let powers = moves
            .each_ref()
            .map(|m| power(m, v.hp, v.mine.stats[0], v.lab));
        let hits = moves
            .each_ref()
            .map(|m| i64::from(accuracy(m, v.mine.ability)));
        let mut scores = [0i64; 4];
        let allowed = |m: &Move| {
            let key = Name::from_display(&m.name);
            !key.is_some_and(|k| self.sealed.contains(&k))
                && (self.choice_band.is_none() || self.choice_band == key)
        };
        let mut available = [false; 4];
        let mut fallback = None;
        for (i, m) in moves.iter().enumerate() {
            if !allowed(m)
                || v.pp[i] == 0
                || m.id == v.disabled
                || m.id == v.last_forbidden
                || !legal(m, v.mine.ability, v.lab)
            {
                continue;
            }
            if matches!(
                m.id,
                1 | 10
                    | 33
                    | 45
                    | 43
                    | 39
                    | 86
                    | 95
                    | 108
                    | 109
                    | 142
                    | 28
                    | 77
                    | 78
                    | 79
                    | 92
                    | 261
                    | 97
                    | 96
                    | 14
                    | 74
                    | 106
                    | 150
                    | 116
                    | 100
                    | 113
                    | 115
                    | 227
                    | 269
                    | 207
                    | 52
                    | 103
                    | 104
                    | 81
                    | 260
                    | 270
                    | 48
                    | 50
                    | 110
                    | 112
            ) && v.lab
            {
                fallback = Some(i)
            }
            if !offensive_at(m, powers[i]) || m.id == 252 && self.previous.is_some() {
                continue;
            }
            available[i] = true;
        }
        let risk = if self.incoming >= v.hp {
            4
        } else if v.hp * 3 < v.mine.stats[0] {
            2
        } else {
            1
        };
        for mut e in scenarios(v) {
            e.ability = self.immunity;
            if let Some(t) = self.transformed_type {
                e.types = [t, t]
            }
            for (j, &stage) in self.enemy_def.iter().enumerate() {
                let stat = if j == 0 { 2 } else { 5 };
                let factor = stage.unsigned_abs() as u32;
                e.stats[stat] = if stage >= 0 {
                    e.stats[stat] * (2 + factor) / 2
                } else {
                    e.stats[stat] * 2 / (2 + factor)
                }
            }
            let max = e.stats[0];
            let hp = (max * v.pixels).div_ceil(48).max(1);
            let d: [u32; 4] = std::array::from_fn(|i| {
                if !available[i] {
                    0
                } else if self.damage[i] != 0 && !matches!(moves[i].id, 284 | 323) {
                    (max * u32::from(self.damage[i]) / 48).max(1)
                } else {
                    damage(&moves[i], powers[i], v.mine, e, chart)
                }
            });
            for (i, m) in moves.iter().enumerate() {
                if !available[i] {
                    continue;
                }
                let faster = m.priority > 0 || m.priority == 0 && v.mine.stats[3] > e.stats[3];
                let hit = hits[i];
                let ko = d[i] >= hp;
                let left = hp.saturating_sub(d[i]).max(1);
                let next = if ko {
                    0
                } else {
                    (0..4)
                        .filter(|&j| available[j] && (i != j || v.pp[i] > 1))
                        .map(|j| {
                            let future = if matches!(m.id, 315 | 354) && moves[j].kind > 8 {
                                d[j] / 2
                            } else {
                                d[j]
                            };
                            hits[j] * (future.min(left) * 100 / left) as i64
                        })
                        .max()
                        .unwrap_or(0)
                };
                let pct = (100 * d[i].min(hp) / hp) as i64;
                let mut utility = hit * (pct * 4 + if ko { 330 * risk } else { 0 })
                    + if ko { 0 } else { next * hit / 100 };
                if faster && ko {
                    utility += hit * 145 * risk
                }
                if m.id == 252 && d[i] > 0 {
                    utility += 13000
                }
                if matches!(m.id, 71 | 72 | 141 | 202) && v.hp < v.mine.stats[0] {
                    utility += 7000
                }
                if d[i] == 0 {
                    utility -= 100000
                }
                if recharges(m.id) || matches!(m.id, 76 | 91 | 340) {
                    utility -= 12000
                }
                if matches!(m.id, 36 | 38 | 66 | 344) {
                    utility -= 7000
                }
                if matches!(m.id, 315 | 354 | 276) && !v.lab {
                    utility -= 12500
                }
                if self.ineffective & (1 << i) != 0 {
                    utility -= 15000
                }
                if self.no_progress[m.kind as usize] >= 2 {
                    utility -= 95000
                }
                if self.destiny && faster && ko {
                    utility -= 300000
                }
                if self.poison && d[i] < hp && v.hp * 2 < v.mine.stats[0] {
                    utility += if matches!(m.id, 71 | 72 | 141 | 202) {
                        12000
                    } else {
                        0
                    }
                }
                if (self.counter && m.kind <= 8 || self.mirror && m.kind > 8) && !ko {
                    utility -= 20000
                }
                if self.explosive && ko && faster {
                    utility += 35000
                }
                if self.immunity == 24 && m.contact {
                    utility -= 14000
                }
                if v.long_window && v.pp[i] <= 3 {
                    utility -= 4500
                }
                if !m.contact {
                    utility += 950
                }
                scores[i] += utility + v.pp[i].min(18) as i64 * 120;
            }
        }
        let pick = (0..4)
            .filter(|&i| available[i])
            .max_by_key(|&i| (scores[i], std::cmp::Reverse(i)))
            .or(fallback)
            .or_else(|| {
                // Don't abandon the lab just because our damage model has no
                // line. Try a usable attack (including charge/lock moves), or
                // a non-healing status option to get through Disable/Torment.
                (0..4)
                    .filter(|&i| {
                        let m = &moves[i];
                        v.lab
                            && v.pp[i] > 0
                            && legal(m, v.mine.ability, true)
                            && allowed(m)
                            && !matches!(m.id, 256 | 275 | 287 | 289 | 303 | 312 | 138)
                            && m.id != v.disabled
                            && m.id != v.last_forbidden
                    })
                    .max_by_key(|&i| (powers[i], hits[i], v.pp[i]))
            })?;
        self.remember(v, pick);
        Some(pick)
    }
    pub(crate) fn remember(&mut self, v: &View, pick: usize) {
        self.remember_status(v, pick, false);
    }
    pub(crate) fn remember_status(&mut self, v: &View, pick: usize, ailment: bool) {
        self.pending_facade = ailment && v.moves[pick].id == 263;
        self.used_pp = v.pp[pick];
        self.previous = Some((
            v.foe.id as u16,
            v.level as u8,
            pick as u8,
            v.pixels as u8,
            v.hp as u16,
        ));
    }
}
