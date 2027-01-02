//! Player-information adapter. Only the emulator is handed a randomized ROM.
//! All map geometry and public species/move lookups use verified stock FireRed.
use crate::{
    Result, digest, new_file,
    play::Play,
    player::{self, Notes, View},
    rom::{Move, Rom},
    start,
    straight::Policy,
};
pub(crate) mod altaria;
pub(crate) mod charizard;
pub(crate) mod goldeen;
pub(crate) mod hypno;
pub(crate) mod lapras;
pub(crate) mod porygon;
pub(crate) mod umbreon;
use std::fs;
/// Deny by default. Map/game UI synchronization is separate from strategy.
/// The only reads allowed from any opponent battler are species and level.
pub(crate) fn permitted(a: u32, n: usize, sb: u32) -> bool {
    if !(1..=4).contains(&n) {
        return false;
    }
    let end = a.saturating_add(n as u32 - 1);
    if matches!(
        (a, n),
        (0x2039994, 1)
            | (0x2039996, 2)
            | (0x2023c3c, 2)
            | (0x2023c66, 1)
            | (0x20370f4, 1)
            // sMenu: visible cursor and last row, not party data.
            | (0x203ade6 | 0x203ade8,1)
            | (0x2023c12, 2)
    ) {
        return true;
    }
    if (0x202552c..0x20255ac).contains(&sb) && a >= sb {
        // The three pocket lists a player can open directly. Only IDs; no
        // quantities, encryption key, unopened cases or partner structures.
        if n == 2 && (0x310..0x464).contains(&(a - sb)) && (a - sb - 0x310).is_multiple_of(4) {
            return true;
        }
        match (a - sb, n) {
            (0 | 2 | 0x1004, 2) | (4 | 5 | 0xfe4 | 0xee0 | 0xf2c, 1) => return true,
            _ => (),
        }
    }
    if matches!(
        (a, n),
        (
            0x203ad02
                | 0x203ad04
                | 0x203ad0a
                | 0x203ad06
                | 0x203ad0c
                | 0x203ad30
                | 0x203b114
                | 0x203b116,
            2
        ) | (0x203b0a9, 1)
    ) {
        return true;
    }
    if a >= MY && end < MY + 88 {
        return matches!((a-MY,n),(0|2|4|6|8|10|12|14|16|18|40|44,2)|(25..=34|36..=39|42,1)|(76|80,4));
    }
    if (0x2031dfc..0x2036dfc).contains(&a) && end < 0x2036dfc && n == 2 {
        return true;
    }
    if (0x2036e38..0x2037078).contains(&a) {
        return matches!(((a - 0x2036e38) % 36, n), (0 | 24, 1) | (16 | 18, 2));
    }
    if (0x3005090..0x3005310).contains(&a) {
        return matches!(((a - 0x3005090) % 40, n), (0, 4) | (4, 1));
    }
    matches!(
        (a, n),
        (
            0x3005008
                | 0x30030f4
                | 0x3004fe0
                | 0x3005040
                | 0x3005044
                | 0x2036dfc
                | 0x2022b4c
                | 0x2023d74
                | 0x20242d4,
            4
        ) | (
            0x3000f9c
                | 0x2037abf
                | 0x2037078
                | 0x203707b
                | 0x2024029
                | 0x2023bc8
                | 0x2023bcc
                | 0x2023ff8
                | 0x2023ffc
                | 0x2023e8a
                | 0x203b16d
                | 0x20242d8,
            1
        ) | (
            0x2023bce | 0x20242da | 0x20242dc | 0x2024022 | 0x2023e10 | 0x2023d98,
            2
        )
    )
}
#[test]
fn denies_hidden_state() {
    let saved = 0x2025530;
    for a in [
        0x3005000,
        0x2023dc6,
        0x2023c64,
        0x2023c68,
        0x2023c5c,
        0x2023c48,
        0x2023c3e,
        0x202402c,
        0x2024284,
        0x2023ff4,
        0x2023fe8,
        0x20386ae,
        saved + 0x1000,
        saved + 0x1002,
    ] {
        for n in [1, 2, 4] {
            assert!(!permitted(a, n, saved), "{a:x}");
        }
    }
    for i in 0..13 {
        let slot = saved + 0x430 + 4 * i;
        assert!(permitted(slot, 2, saved));
        assert!(!permitted(slot, 4, saved));
        assert!(!permitted(slot + 2, 2, saved));
    }
    assert!(!permitted(saved + 0x464, 2, saved));
    assert!(permitted(MY + 88, 2, saved));
    assert!(permitted(MY + 130, 1, saved));
    assert!(!permitted(MY + 88, 4, saved));
}
pub(crate) const STOCK: &str = "729041b940afe031302d630fdbe57c0c145f3f7b6d9b8eca5e98678d0ca4d059";
const MY: u32 = 0x2023be4;
const INTRO: &str = include_str!("../../../routes/blind/intro.inputs");
const ROAD: &str = include_str!("../../../routes/blind/brock.inputs");
#[derive(Default, Clone)]
pub struct Blind {
    pub notes: Notes,
    pub lab: bool,
    pub slot: Option<usize>,
    pub retired: bool,
    pub look_for_runner: bool,
    pub pivoted: bool,
    pub must_pivot: bool,
    pub pp_low: bool,
    pub wins: usize,
    pub pewter_wins: u8,
    pub route3_wins: u8,
    pub cerulean_wins: u8,
    pub vermilion_wins: u8,
    pub celadon_wins: u8,
    // Only true during the second basement walk toward the northwest ladder.
    pub tunnel_west: bool,
    pub runners: Vec<usize>,
    pub final_runner: Option<usize>,
    pub route_balls: bool,
    pub bought_balls: u32,
    pub(crate) tunnel_repels: u8,
    pub(crate) tunnel_walked: u16,
    pub rescue_throws: u32,
    pub early_friend: bool,
    pub permanent_block: bool,
    pub resume_trapped: bool,
    pub inspect_pickup: bool,
    // Post-lab Trainer Thief/Covet receipt. The item must match both the
    // announcement and our own held slot. Never works on a wild encounter.
    pub stolen: Option<u32>,
}
fn trainer_consumable(line: &str) -> Option<u32> {
    if line.starts_with("FOE ") || line.starts_with("WILD ") {
        return None;
    }
    let (_, rest) = line.split_once(" STOLE FOE ")?;
    let (_, name) = rest.rsplit_once("'S ")?;
    Some(match name.strip_suffix('!')? {
        "MENTAL HERB" => 185,
        "WHITE HERB" => 180,
        "BERRY JUICE" => 44,
        "CHERI BERRY" => 133,
        "CHESTO BERRY" => 134,
        "PECHA BERRY" => 135,
        "RAWST BERRY" => 136,
        "ASPEAR BERRY" => 137,
        "LEPPA BERRY" => 138,
        "ORAN BERRY" => 139,
        "PERSIM BERRY" => 140,
        "LUM BERRY" => 141,
        "SITRUS BERRY" => 142,
        "FIGY BERRY" => 143,
        "WIKI BERRY" => 144,
        "MAGO BERRY" => 145,
        "AGUAV BERRY" => 146,
        "IAPAPA BERRY" => 147,
        "LIECHI BERRY" => 168,
        "GANLON BERRY" => 169,
        "SALAC BERRY" => 170,
        "PETAYA BERRY" => 171,
        "APICOT BERRY" => 172,
        "LANSAT BERRY" => 173,
        "STARF BERRY" => 174,
        _ => return None,
    })
}
impl Blind {
    pub(crate) fn trainer_item(&mut self, line: &str, trainer: bool) {
        if trainer && !self.lab && line.contains(" STOLE FOE ") {
            self.stolen = trainer_consumable(line);
        }
    }
    fn permits_held(&self, id: u32) -> bool {
        id == 0 || self.stolen == Some(id)
    }
}
#[test]
fn announced_trainer_theft_only() {
    let mut b = Blind::default();
    const MSG: &str = "SABLEYE STOLE FOE CHARIZARD'S MENTAL HERB!";
    b.trainer_item(MSG, false);
    assert!(!b.permits_held(185));
    for line in [
        "FOE SABLEYE STOLE FOE CHARIZARD'S MENTAL HERB!",
        "SABLEYE STOLE WILD CHARIZARD'S MENTAL HERB!",
        "SABLEYE STOLE FOE CHARIZARD'S LEFTOVERS!",
        "SABLEYE PICKED UP A MENTAL HERB!",
    ] {
        b.trainer_item(line, true);
        assert_eq!(b.stolen, None);
    }
    b.trainer_item(MSG, true);
    assert!(b.permits_held(185));
    assert!(!b.permits_held(180));
    assert!(b.permits_held(0));
    b.trainer_item("SABLEYE STOLE FOE CHARIZARD'S SITRUS BERRY!", true);
    assert!(b.permits_held(142));
    assert!(!b.permits_held(185));
}
impl Play {
    pub(crate) fn is_blind(&self) -> bool {
        self.straight.as_ref().is_some_and(|p| p.blind.is_some())
    }
    pub(crate) fn blind_mut(&mut self) -> &mut Blind {
        self.straight.as_mut().unwrap().blind.as_mut().unwrap()
    }
    pub(crate) fn fixed(&mut self, path: &str) -> Result<()> {
        for line in path.lines() {
            for t in line.split('#').next().unwrap().split_whitespace() {
                if crate::coach::active() {
                    if self.map() == 10016 {
                        let wins = self.blind_mut().celadon_wins;
                        if (t == "t6,4" && wins != 7) || (t == "v6,18" && wins != 8) {
                            return Err(format!("Celadon trainer count {wins} before {t}").into());
                        }
                    }
                    if t == "retire" {
                        continue;
                    }
                    if t == "decide-pivot" {
                        if self.blind_mut().early_friend {
                            self.expect_party(2)?;
                            if self.blind_mut().must_pivot {
                                return Err("restricted starter after early helper".into());
                            }
                            crate::coach::event(
                                "Checkpoint: keep the legal runner; the Route 1 helper is not a candidate.",
                            );
                            continue;
                        }
                        let seek = self.forest_strength()?;
                        crate::coach::evaluate_forest(seek);
                        let required = self.blind_mut().must_pivot;
                        let goal = if required {
                            "Restricted ability: a new runner is required before the next trainer."
                        } else {
                            "First Forest trainer has two level 9 opponents. Keep starter or look for a replacement?"
                        };
                        if self.field_choice(goal, crate::early_pivot::choices(required, false))?
                            == "scout"
                        {
                            self.early_pivot()?;
                        }
                        if required && !self.blind_mut().pivoted {
                            return Err("restricted starter: replacement still required before entering a trainer battle".into());
                        }
                        if seek && !required && !self.blind_mut().pivoted && self.r(0x20242da,2)*10 < self.r(0x20242dc,2)*9 && self.field_choice("After optional scouting: heal the hurt starter before the first Forest trainer?", &["press","center"])?=="center" {
                            self.fixed("v29,62 v7,10 s v26,26 heal n v5,51 v7,1")?;
                        }
                        continue;
                    }
                    if matches!(t, "relieve" | "rest3") {
                        let back = match self.map() {
                            1000 => "v29,62 v7,10 s v26,26 heal n v5,51 v7,1",
                            3021 => "g0,12 w v17,25 heal g46,22 e",
                            3043 => "s v22,19 heal n",
                            3044 => "w s v22,19 heal n e",
                            _ => return Err("no legal recovery path here".into()),
                        };
                        if self.field_choice(
                            "Between trainers: free Center vs travel and wild encounter risk",
                            &["press", "center"],
                        )? == "center"
                        {
                            self.fixed(back)?;
                        }
                        continue;
                    }
                }
                if self.late_token(t)? {
                    continue;
                }
                if t == "teach-fly" {
                    self.teach_partner(2)?;
                    continue;
                }
                if let Some(id) = t.strip_prefix("key:") {
                    let id = id.parse::<u32>()?;
                    if !(0..30).any(|j| self.r(self.sb() + 0x3b8 + j * 4, 2) == id) {
                        return Err(format!("key item {id} not acquired").into());
                    }
                    continue;
                }
                if t == "teach-cut" {
                    self.teach_cut()?;
                    continue;
                }
                if t == "decide-pivot" {
                    if self.blind_mut().look_for_runner {
                        if self.blind_mut().pivoted {
                            return Err("only one Forest catch".into());
                        }
                        self.early_pivot()?;
                    }
                    continue;
                }
                if t == "retire" {
                    if self.blind_mut().retired {
                        return Err("retired after lab".into());
                    }
                    continue;
                }
                if t.starts_with([char::from(64), '?'])
                    || ["think", "var:", "flag:", "learn", "clip:", "hunt:", "tune:"]
                        .iter()
                        .any(|s| t.starts_with(s))
                {
                    return Err("private command in fixed route".into());
                }
                self.token(t).map_err(|e| format!("{t}: {e}"))?;
            }
        }
        Ok(())
    }
    fn starter_blind(&mut self, order: &str) -> Result<()> {
        for ball in order.bytes() {
            let x = 8 + u32::from(ball - b'1');
            self.walk(&format!("g{x},5"))?;
            self.walk(&format!("t{x},4"))?;
            self.frames(0, 65);
            // The name and sprite of this ball are now on screen. No other ball read.
            let id = self.r(self.sb() + 0x1004, 2) as usize;
            let mon = Rom::open(&self.cart)?.species(id)?;
            println!("preview\t{}\t{}\t{}", self.inputs.len(), x - 7, mon.name);
            if !mon.eligible() {
                self.mash(1, 150);
                continue;
            }
            self.mash(256, 105);
            self.mash(1, 600);
            if self.r(0x2024029, 1) != 1 {
                return Err("lab choice UI".into());
            }
            self.blind_mut().runners.push(id);
            self.walk("g6,7")?;
            self.frames(32, 22);
            self.battle(0)?;
            self.blind_mut().lab = false;
            return Ok(());
        }
        Err("all three starters banned".into())
    }
    fn my_set(&self, r: &Rom) -> Result<[Move; 4]> {
        let mut moves = std::array::from_fn(|_| Move::default());
        for (j, m) in moves.iter_mut().enumerate() {
            let id = self.r(MY + 12 + 2 * j as u32, 2);
            if id != 0 {
                *m = r.attack(id as usize)?
            }
        }
        Ok(moves)
    }
    /// The foe bar is 48 colored columns in the singles HUD. Never read the
    /// opponent's HP/max HP, even to round it for presentation.
    pub(crate) fn bar(&self) -> Result<u32> {
        self.c.hud()
    }
    pub(crate) fn visible(&self) -> Result<(View, crate::rom::Chart)> {
        let state = self
            .straight
            .as_ref()
            .and_then(|p| p.blind.as_ref())
            .ok_or("expected blind policy")?;
        let lab = state.lab;
        let r = Rom::open(&self.cart)?;
        let mine = self.observed(0);
        if !lab && !state.permits_held(self.r(MY + 46, 2)) {
            return Err("retired: held item after lab or catch".into());
        }
        if !lab
            && (matches!(mine.ability, 4 | 75) || (mine.ability == 53 && !crate::coach::active()))
        {
            return Err("restricted ability after lab".into());
        }
        let hp = self.r(MY + 40, 2);
        let moves = self.my_set(&r)?;
        let pp = std::array::from_fn(|i| self.r(MY + 36 + i as u32, 1));
        let pixels = self.bar()?;
        let foe = r.species(self.r(MY + 88, 2) as usize)?;
        let level = self.r(MY + 88 + 42, 1);
        let v = View {
            mine,
            hp,
            moves,
            pp,
            foe,
            level,
            pixels,
            lab,
            disabled: self.r(0x2023e10, 2) as usize,
            last_forbidden: if self.r(MY + 80, 4) & 0x80000000 != 0 {
                self.r(0x2023d98, 2) as usize
            } else {
                0
            },
            long_window: matches!(
                self.map(),
                1001..=1199
                    | 5001
                    | 6002
                    | 7005
                    | 9006
                    | 10014
                    | 10016
                    | 11003
                    | 12000
                    | 14002
                    | 14003
            ),
        };
        Ok((v, r.chart))
    }
    pub(crate) fn play_visible(&mut self) -> Result<()> {
        use player::race::{Act, DEPLOY};
        let (v, chart) = self.visible()?;
        let (lab, mine, hp, level, pixels, pp) = (v.lab, v.mine, v.hp, v.level, v.pixels, v.pp);
        let name = Rom::open(&self.cart)?.species(self.r(MY, 2) as usize)?.name;
        let notes = &mut self.blind_mut().notes;
        let pick = if lab || mine.level < 15 {
            notes.decide(&v, &chart)
        } else {
            match notes.race(&v, &chart, 0, DEPLOY) {
                Some(Act::Attack(i)) => Some(i),
                _ => None,
            }
        }
        .ok_or_else(|| {
            format!(
                "no permitted modeled move: {:?}",
                v.moves
                    .iter()
                    .zip(v.pp)
                    .map(|(m, n)| (&m.name, n))
                    .collect::<Vec<_>>()
            )
        })?;
        let m = &v.moves[pick];
        println!(
            "choice\t{}\t{} L{} {}/{} vs {} L{level} bar={pixels}/48 {} pp={}",
            self.inputs.len(),
            name,
            mine.level,
            hp,
            mine.stats[0],
            v.foe.name,
            m.name,
            pp[pick]
        );
        let b = self.blind_mut();
        b.pp_low |= pp[pick] <= 3;
        if lab {
            // Never discard a runner on a minimum-stat rule. A weak or
            // disabled opening in the lab can still leave a great loadout.
            // Try a pivot only if there is no reliable offense and the lead
            // has the speed to scout. A slow attacker gets to play.
            b.retired = matches!(mine.ability, 4 | 25 | 37 | 53 | 54 | 74 | 75);
            b.look_for_runner = !b.retired
                && mine.stats[3] >= 13
                && mine.stats[0] >= 20
                && !player::has_offense(&v);
        }
        self.cursor(0x2023ffc, pick as u32)?;
        self.tap(256);
        Ok(())
    }
    pub(crate) fn blind_learning(&mut self) -> Result<bool> {
        if self.cb() == 0x08137f61 && self.blind_mut().slot.is_some() {
            let wanted = self.blind_mut().slot.unwrap();
            let pos = self.r(0x203b16d, 1) as usize;
            self.tap(if pos == wanted {
                256
            } else if pos < wanted {
                32
            } else {
                16
            });
            return Ok(true);
        }
        if self.cb() != 0x8011115 {
            return Ok(false);
        }
        let q = self.r(0x2023d74, 4);
        if q != 0x081d8a9c {
            if q != 0x081d8aab {
                self.blind_mut().slot = None
            }
            return Ok(false);
        }
        let id = self.r(0x2024022, 2) as usize;
        let r = Rom::open(&self.cart)?;
        let set = self.my_set(&r)?;
        let new = r.attack(id)?;
        let choice = if crate::coach::active() {
            self.coach_learn(&set, &new)?
        } else {
            player::learn(self.actor(0), &set, &new, &r.chart)
        };
        if choice.is_some() && self.blind_mut().slot.is_none() {
            println!("offer\t{}\t{} slot={choice:?}", self.inputs.len(), new.name)
        }
        self.blind_mut().slot = choice;
        self.tap(if choice.is_some() { 256 } else { 1 });
        Ok(true)
    }
    pub(crate) fn note_victory(&mut self) {
        crate::coach::clear_offer();
        crate::coach::event("Trainer defeated.");
        let map = self.map();
        let b = self.blind_mut();
        match map {
            3021 => b.route3_wins = b.route3_wins.saturating_add(1),
            6002 => b.pewter_wins = b.pewter_wins.saturating_add(1),
            7005 => b.cerulean_wins = b.cerulean_wins.saturating_add(1),
            9006 => b.vermilion_wins = b.vermilion_wins.saturating_add(1),
            10016 => b.celadon_wins = b.celadon_wins.saturating_add(1),
            _ => (),
        }
        b.wins += 1;
        b.notes = Notes::default();
        b.slot = None;
    }
    pub(crate) fn note_heal(&mut self) {
        if self.is_blind() {
            self.blind_mut().pp_low = false;
        }
    }
    pub(crate) fn low(&self) -> bool {
        if let Some(b) = self.straight.as_ref().and_then(|p| p.blind.as_ref()) {
            return b.pp_low;
        }
        self.r(0x2023c08, 1).min(self.r(0x2023c09, 1)) < 2
    }
}
/// Two observed field stops (not losses). Replay the unmodified controller
/// tape, not a savestate. No user-provided continuation, seed ranking, alternate
/// inputs or access to party data from the field partner.
pub fn finish_field(clean: &str, game: &str, old: &str, out: &str) -> Result<()> {
    let cart = fs::read(clean)?;
    if digest(&cart) != STOCK {
        return Err("not stock".into());
    }
    let tape = fs::read_to_string(format!("{old}.route"))?;
    let status = fs::read_to_string(format!("{old}.result"))?;
    let (tree, rom, n) = match (digest(tape.as_bytes()).as_str(), status.as_str()) {
        (
            "2bdff248e37bc513431bf0d6015d3061a043b993bb3a192cab21d16bacf360c3",
            "frames=305221 wins=42 status=v14,25: no path from (19, 23) to g(14, 26), tile (0, 3, 0)",
        ) => (
            true,
            "4cc6d128a6b1f4b8ac7e43267b347785b64247533847107665ff672eb1c7d1ce",
            305221,
        ),
        (
            "ff88572ec725711e4be58b0fb7c5823d98df812210baa8e4274d3015df2171de",
            "frames=323764 wins=42 status=helper: not an eligible wild encounter",
        ) => (
            false,
            "83b904cdd765674043a2e460b823c04ed478703f6b80f49d32f3ebe2a750eaad",
            323764,
        ),
        _ => return Err("not an unfinished field tape".into()),
    };
    let inputs = crate::tape::expand(&tape)?;
    let (mut c, header) = start("./core.so", game)?;
    if inputs.len() != n || header.split_whitespace().nth(1) != Some(rom) {
        return Err("field prefix mismatch".into());
    }
    c.forward_only();
    new_file(format!("{out}.start"), digest(tape.as_bytes()).as_bytes())?;
    for &key in &inputs {
        c.frame(key)
    }
    let mut p = Play {
        c,
        inputs,
        cart,
        straight: Some(Policy {
            blind: Some(Blind {
                wins: 42,
                ..Blind::default()
            }),
            ..Policy::default()
        }),
    };
    if p.locked()
        || p.r(0x20242da, 2) == 0
        || p.r(p.sb() + 0xfe4, 1) != 3
        || p.r(0x2024029, 1) != 1 + u32::from(tree)
        || if tree {
            p.map() != 3005 || p.pos() != (19, 23)
        } else {
            p.map() != 3024
        }
    {
        return Err("not a live two-badge field stop".into());
    }
    let (_, route) = include_str!("../../../routes/blind/erika.inputs")
        .split_once("teach-cut\n")
        .ok_or("missing Cut segment")?;
    println!("immutable prefix {n} frames; continuing in the field");
    let result = (|| -> Result<()> {
        if !tree {
            p.helper_remaining(2)?;
            p.fixed("s v15,6 heal")?;
        }
        p.teach_cut()?;
        p.fixed(route)
    })();
    let status = match result {
        Ok(()) => "stage complete".to_owned(),
        Err(e) => e.to_string(),
    };
    let wins = p.blind_mut().wins;
    let line = format!("frames={} wins={wins} status={status}", p.inputs.len());
    let encoded = crate::tape::encode(&p.inputs);
    if !crate::tape::expand(&encoded)?.starts_with(&crate::tape::expand(&tape)?) {
        return Err("changed prefix".into());
    }
    new_file(format!("{out}.route"), encoded.as_bytes())?;
    new_file(format!("{out}.result"), line.as_bytes())?;
    println!("{line}");
    Ok(())
}
pub fn finish_lab(clean: &str, game: &str, old: &str, out: &str) -> Result<()> {
    let result = fs::read_to_string(format!("{old}.result"))?;
    if !result.ends_with("wins=0 status=no modeled legal move")
        && !result.ends_with("wins=0 status=too many turns")
    {
        return Err("only an unfinished lab menu can be continued".into());
    }
    let inputs = crate::tape::expand(&fs::read_to_string(format!("{old}.route"))?)?;
    if !result.starts_with(&format!("frames={} ", inputs.len())) {
        return Err("wrong prefix length".into());
    }
    let cart = fs::read(clean)?;
    if digest(&cart) != STOCK {
        return Err("not stock".into());
    }
    new_file(format!("{out}.start"), b"finish unfinished lab only")?;
    let (mut c, _) = start("./core.so", game)?;
    c.forward_only();
    let mut prior_dialogue = crate::dialogue::Dialogue::default();
    let mut prior_notes = Notes::default();
    for &k in &inputs {
        c.frame(k);
        if c.read(0x30030f4, 4)? == 0x8011115
            && let Some(line) = prior_dialogue.line(&c)?
        {
            prior_notes.record(line);
        }
    }
    let mut p = Play {
        c,
        inputs,
        cart,
        straight: Some(Policy {
            blind: Some(Blind {
                lab: true,
                notes: prior_notes,
                ..Blind::default()
            }),
            ..Policy::default()
        }),
    };
    if p.map() != 4003 || !matches!(p.control(), 0x802ea25 | 0x80e799d) || p.r(MY + 40, 2) == 0 {
        return Err("not an unfinished, live lab choice".into());
    }
    println!(
        "immutable prefix {} frames; continuing on open Fight menu",
        p.inputs.len()
    );
    let status = match p.battle(0) {
        Ok(()) => "retire after lab".to_string(),
        Err(e) => e.to_string(),
    };
    new_file(
        format!("{out}.route"),
        crate::tape::encode(&p.inputs).as_bytes(),
    )?;
    println!("frames={} status={status}", p.inputs.len());
    Ok(())
}
/// Exact extension of the game-45 Route 1 UI interruption, not a retry.
/// Reconstruct every frame, including every rejected Run command. No state
/// loading, prefix replacement, free input stream or caller-controlled delay.
pub(crate) fn resume_45(clean: &str) -> Result<()> {
    let old = "../coached45-stop";
    let cart = fs::read(clean)?;
    let tape = fs::read_to_string(format!("{old}/000001.route"))?;
    if digest(&cart) != STOCK
        || digest(tape.as_bytes())
            != "90775940a93f402a1e80e0395aac4d0f050d8791b3ea094e058a9c60e187f177"
        || std::env::var_os("SKIM_RUN").is_some()
    {
        return Err("wrong interruption or input mode".into());
    }
    let (mut c, h) = start("./core.so", "adapter/game.gba")?;
    if h != "SKIM1 8e6bb9c78c51c27e520fd94a077d8da803e854fdaa637dd3c98797e1319a4cf0 e509fdf6f4b0e9075bd580487e28086a85740be1c57de4874745334f9908299c"
    {
        return Err("wrong interrupted cartridge or core".into());
    }
    let inputs = crate::tape::expand(&tape)?;
    if inputs.len() != 31356 {
        return Err("wrong interruption length".into());
    }
    c.forward_only();
    for (i, &key) in inputs.iter().enumerate() {
        c.frame(key);
        if i > 25390 && c.read(0x20242da, 2)? == 0 {
            return Err("lead already fainted".into());
        }
    }
    let mut p = Play {
        c,
        inputs,
        cart,
        straight: Some(Policy {
            blind: Some(Blind {
                wins: 1,
                runners: vec![155],
                route_balls: true,
                resume_trapped: true,
                ..Default::default()
            }),
            ..Default::default()
        }),
    };
    if p.map() != 3019
        || p.cb() != 0x8011115
        || p.r(0x2022b4c, 4) & 8 != 0
        || p.r(0x2024029, 1) != 1
        || p.r(MY, 2) != 155
        || p.r(MY + 40, 2) == 0
        || p.r(MY + 88, 2) != 141
    {
        return Err("not the unfinished wild bind".into());
    }
    new_file("000001.start", b"132")?;
    let res = (|| -> Result<()> {
        p.settle(false)?;
        let (_, travel) = ROAD.split_once(" n sample n ").ok_or("route split")?;
        let (before, after) = travel
            .split_once("w g33,5 done e v26,26 heal")
            .ok_or("rival split")?;
        p.sample()?;
        p.fixed(&format!("n {before}"))?;
        if p.field_choice("Route 22 rival: trade a full-health optional battle for XP before the locked Pewter gym",&["rival","skip"])?=="rival"{p.fixed("w g33,5 done e v26,26 heal")?;}
        p.fixed(after)?;
        p.fixed(include_str!("../../../routes/blind/ship.inputs"))?;
        p.fixed(include_str!("../../../routes/blind/erika.inputs"))?;
        p.late_game()
    })();
    let status = match res {
        Ok(()) => "Hall of Fame candidate, pending independent verification".to_owned(),
        Err(e) => e.to_string(),
    };
    let wins = p.blind_mut().wins;
    let line = format!("frames={} wins={wins} status={status}", p.inputs.len());
    let encoded = crate::tape::encode(&p.inputs);
    if !crate::tape::expand(&encoded)?.starts_with(&crate::tape::expand(&tape)?) {
        return Err("changed interruption".into());
    }
    new_file("000001.route", encoded.as_bytes())?;
    new_file("000001.result", line.as_bytes())?;
    let prefix = fs::read_to_string(format!("{old}/results.tsv"))?;
    let (identity, _) = prefix
        .split_once("frames=")
        .ok_or("missing interrupted draw identity")?;
    new_file("results.tsv", format!("{identity}{line}\n").as_bytes())?;
    println!("{line}");
    Ok(())
}
/// Only this interrupted capture has an extension. Both exits retain all
/// original commands. No replay of a loss and no way to supply a key or delay.
pub(crate) fn resume_120(clean: &str) -> Result<()> {
    let old = "../coached120-ball";
    let cart = fs::read(clean)?;
    let tape = fs::read_to_string(format!("{old}/000001.route"))?;
    let prior = fs::read_to_string(format!("{old}/results.tsv"))?;
    if digest(&cart) != STOCK
        || digest(tape.as_bytes())
            != "665e2b5d046e766386d56fe7aba32dbf6bbc3b8e40fa9653594c6553c1ec98be"
        || digest(prior.as_bytes())
            != "b17ba9d1fa4a2118edae93de39fe160a66c829db2f564ec23168c8dfaf21b46e"
        || std::env::var_os("SKIM_RUN").is_some()
    {
        return Err("not the original Block interruption".into());
    }
    let (mut c, h) = start("./core.so", "adapter/game.gba")?;
    if h != "SKIM1 f173b36adb1474e9b1faeffcc63fe10966b5faac955cc429f25b96d1e2031cb3 a6166491282a490e4a1544544616675208d493ceace4d7cc5fb987203d2280b4"
    {
        return Err("Block replay inputs changed".into());
    }
    c.forward_only();
    let inputs = crate::tape::expand(&tape)?;
    let mut seen = false;
    let mut dialogue = crate::dialogue::Dialogue::default();
    for (i, &k) in inputs.iter().enumerate() {
        c.frame(k);
        if i >= 47564 {
            if c.read(0x20242da, 2)? == 0 {
                return Err("already fainted".into());
            }
            if let Some(l) = dialogue.line(&c)? {
                seen |= l.contains("GYARADOS CAN'T ESCAPE NOW!");
            }
        }
    }
    let mut p = Play {
        c,
        inputs,
        cart,
        straight: Some(Policy {
            blind: Some(Blind {
                wins: 1,
                runners: vec![130],
                route_balls: true,
                permanent_block: true,
                ..Default::default()
            }),
            ..Default::default()
        }),
    };
    if !seen
        || p.inputs.len() != 58354
        || p.cb() != 0x8011115
        || p.map() != 1000
        || p.r(MY, 2) != 130
        || p.r(MY + 40, 2) == 0
        || p.r(MY + 88, 2) != 103
        || p.r(MY + 130, 1) != 8
    {
        return Err("not the live Exeggutor prompt".into());
    }
    new_file("000001.start", b"213")?;
    let res = (|| -> Result<()> {
        for _ in 0..60 {
            if p.control() == 0x802e44d {
                break;
            }
            p.mash(1, 2);
        }
        p.blind_mut().rescue_throws = 5;
        p.blocked_items()?;
        let (_, travel) = ROAD.split_once(" decide-pivot ").ok_or("route split")?;
        let (before, after) = travel
            .split_once("w g33,5 done e v26,26 heal")
            .ok_or("rival split")?;
        p.fixed(before)?;
        if p.field_choice("Route 22 rival: trade a full-health optional battle for XP before the locked Pewter gym",&["rival","skip"])?=="rival"{p.fixed("w g33,5 done e v26,26 heal")?;}
        p.fixed(after)?;
        p.fixed(include_str!("../../../routes/blind/ship.inputs"))?;
        p.fixed(include_str!("../../../routes/blind/erika.inputs"))?;
        p.late_game()
    })();
    let status = match res {
        Ok(()) => "Hall of Fame candidate, pending independent verification".to_owned(),
        Err(e) => e.to_string(),
    };
    let wins = p.blind_mut().wins;
    let line = format!("frames={} wins={wins} status={status}", p.inputs.len());
    let encoded = crate::tape::encode(&p.inputs);
    if !crate::tape::expand(&encoded)?.starts_with(&crate::tape::expand(&tape)?) {
        return Err("changed interruption".into());
    }
    new_file("000001.route", encoded.as_bytes())?;
    new_file("000001.result", line.as_bytes())?;
    let (identity, _) = prior
        .split_once("frames=")
        .ok_or("interrupted draw identity")?;
    new_file("results.tsv", format!("{identity}{line}\n").as_bytes())?;
    println!("{line}");
    Ok(())
}
/// The ability stop occurred on the very first menu of a newly committed
/// runner. Pickup is permitted but its products are not. The prior tape is
/// exact, including the post-catch Summary and the solo deposit check.
pub(crate) fn resume_151(clean: &str) -> Result<()> {
    let old = "../coached151-stop";
    let cart = fs::read(clean)?;
    let source = fs::read_to_string(format!("{old}/000001.route"))?;
    let prior = fs::read_to_string(format!("{old}/results.tsv"))?;
    if digest(&cart) != STOCK
        || digest(source.as_bytes())
            != "6a4803e08914c50512e4e3a2545758ce103253ea60b80f44ddf25e6d713aa1d2"
        || digest(prior.as_bytes())
            != "f5ae17c89e7c99700610b966a49baabab48685236cf7439db99eb6b7ab8ad043"
        || std::env::var_os("SKIM_RUN").is_some()
    {
        return Err("not the interrupted post-pivot prompt".into());
    }
    let (mut c, h) = start("./core.so", "adapter/game.gba")?;
    if h != "SKIM1 937e2490e441847769d7645defdef5013a69b48be97f42b89dbb4d9ff31587b7 a6166491282a490e4a1544544616675208d493ceace4d7cc5fb987203d2280b4"
    {
        return Err("post-pivot replay identity".into());
    }
    let inputs = crate::tape::expand(&source)?;
    c.forward_only();
    for (i, &key) in inputs.iter().enumerate() {
        c.frame(key);
        if i >= 41980 && c.read(0x20242da, 2)? == 0 {
            return Err("lead already fainted".into());
        }
    }
    let mut p = Play {
        c,
        inputs,
        cart,
        straight: Some(Policy {
            blind: Some(Blind {
                wins: 1,
                pivoted: true,
                route_balls: true,
                ..Default::default()
            }),
            ..Default::default()
        }),
    };
    if p.inputs.len() != 56489
        || p.control() != 0x802e44d
        || p.map() != 1000
        || p.r(0x2024029, 1) != 1
        || p.r(0x2022b4c, 4) & 8 == 0
        || p.r(MY + 32, 1) != 53
        || p.r(MY + 46, 2) != 0
        || p.r(MY + 40, 2) != 32
        || p.r(MY + 42, 1) != 8
    {
        return Err("not the original empty-handed trainer menu".into());
    }
    let r = Rom::open(&p.cart)?;
    let id = p.r(MY, 2) as usize;
    if r.species(id)?.name.to_uppercase() != "EXPLOUD" {
        return Err("wrong lead".into());
    }
    p.blind_mut().runners = vec![59, id];
    new_file("000001.start", b"123")?;
    finish_first_trainer(p, &source, &prior)
}
/// A legal trainer Thief proc interrupted the second foe of this battle.
/// Replay all original masks, including the Thief commitment, unaltered.
/// The only carried information is the lead and the public display history
/// from the send-out onward. There is no choice of command or timing here.
pub(crate) fn resume_192(clean: &str) -> Result<()> {
    let old = "../coached192-stop";
    let cart = fs::read(clean)?;
    let source = fs::read_to_string(format!("{old}/000001.route"))?;
    let prior = fs::read_to_string(format!("{old}/results.tsv"))?;
    if digest(&cart) != STOCK
        || digest(source.as_bytes())
            != "0baf1bcd37f53f8e2251ed257254edce48e5f38a1e163581bc8d4aa16ca166be"
        || digest(prior.as_bytes())
            != "4c26d2d642e5da842fba0277ff34314390818c6b43b621055568cf7f30dc5529"
        || fs::read(format!("{old}/000001.start"))? != b"321"
        || std::env::var_os("SKIM_RUN").is_some()
    {
        return Err("not the interrupted Thief draw".into());
    }
    let (mut c, h) = start("./core.so", "adapter/game.gba")?;
    if h != "SKIM1 956f958d1ace6720037301df52ee8dacbdd42fef2567a9cdd45ec59e76084cd1 a6166491282a490e4a1544544616675208d493ceace4d7cc5fb987203d2280b4"
    {
        return Err("Thief replay identity".into());
    }
    c.forward_only();
    let inputs = crate::tape::expand(&source)?;
    if inputs.len() != 60475 {
        return Err("Thief prefix length".into());
    }
    let mut p = Play {
        c,
        inputs: vec![],
        cart,
        straight: Some(Policy {
            blind: Some(Blind {
                wins: 1,
                route_balls: true,
                bought_balls: 6,
                ..Default::default()
            }),
            ..Default::default()
        }),
    };
    for &key in &inputs[..60112] {
        p.frames(key, 1);
    }
    let (v, _) = p.visible()?;
    let id = p.r(MY, 2) as usize;
    if p.control() != 0x802e44d
        || Rom::open(&p.cart)?.species(id)?.name != "SABLEYE"
        || v.hp != 29
        || v.foe.name != "CHARIZARD"
        || v.pixels != 48
        || v.moves[1].name != "THIEF"
        || v.pp[1] != 10
        || p.r(MY + 46, 2) != 0
    {
        return Err("Thief pre-action mismatch".into());
    }
    p.blind_mut().runners.push(id);
    p.blind_mut().notes.remember(&v, 1);
    crate::coach::carry_thief_prompt(&v)?;
    let mut dialogue = crate::dialogue::Dialogue::default();
    for &key in &inputs[60112..] {
        p.frames(key, 1);
        if p.r(MY + 40, 2) == 0 {
            return Err("already fainted".into());
        }
        p.trainer_text(&mut dialogue)?;
    }
    crate::coach::seal_thief_history()?;
    if p.inputs != inputs
        || p.control() != 0x802e44d
        || p.map() != 1000
        || p.r(0x2024029, 1) != 1
        || p.r(0x2022b4c, 4) & 8 == 0
        || p.r(MY + 32, 1) != 46
        || p.r(MY + 46, 2) != 185
        || p.blind_mut().stolen != Some(185)
        || p.r(MY + 40, 2) != 17
        || p.r(MY + 42, 1) != 9
    {
        return Err("not the original Mental Herb interruption".into());
    }
    new_file("000001.start", b"321")?;
    finish_first_trainer(p, &source, &prior)
}
/// Rejected Run while Fire Spin was active, en route to the first trainer.
/// No catch in the Forest, no partner. The wild can never be our runner.
pub(crate) fn resume_258(clean: &str) -> Result<()> {
    let old = "../coached258-stop";
    let cart = fs::read(clean)?;
    let source = fs::read_to_string(format!("{old}/000001.route"))?;
    let prior = fs::read_to_string(format!("{old}/results.tsv"))?;
    if digest(&cart) != STOCK
        || digest(source.as_bytes())
            != "000c2209507e5d4a795c9b1e7fcd267c8cdba0199fc954401255982f56e518bf"
        || digest(prior.as_bytes())
            != "53c3a430123a5fb2b7fc94321e4801b9f58ce0a9a05a99ecbf5b81e9859de971"
        || fs::read(format!("{old}/000001.start"))? != b"213"
        || std::env::var_os("SKIM_RUN").is_some()
    {
        return Err("wrong Forest vortex prefix".into());
    }
    let (mut c, h) = start("./core.so", "adapter/game.gba")?;
    if h != "SKIM1 9e63b6796af64221ca8c3c3a8d9fd090c9f1a5f1146917eaee038f0e9d430f49 a6166491282a490e4a1544544616675208d493ceace4d7cc5fb987203d2280b4"
    {
        return Err("vortex replay identity".into());
    }
    c.forward_only();
    let inputs = crate::tape::expand(&source)?;
    let mut seen = false;
    let mut denied = false;
    let mut text = crate::dialogue::Dialogue::default();
    for (i, &k) in inputs.iter().enumerate() {
        c.frame(k);
        if i > 35862 {
            if c.read(0x20242da, 2)? == 0 {
                return Err("lead already fainted".into());
            }
            if let Some(l) = text.line(&c)? {
                seen |= l.contains("SCIZOR WAS TRAPPED IN THE VORTEX!");
                denied |= seen && l.contains("CAN'T ESCAPE!");
            }
        }
    }
    let p = Play {
        c,
        inputs,
        cart,
        straight: Some(Policy {
            blind: Some(Blind {
                wins: 1,
                runners: vec![212],
                bought_balls: 6,
                route_balls: true,
                resume_trapped: true,
                ..Default::default()
            }),
            ..Default::default()
        }),
    };
    if !denied
        || p.inputs.len() != 38606
        || p.map() != 1000
        || p.cb() != 0x8011115
        || p.control() != 0x802e44d
        || p.r(0x2022b4c, 4) & 8 != 0
        || p.r(0x2024029, 1) != 1
        || p.r(MY, 2) != 212
        || p.r(MY + 40, 2) != 30
        || p.r(MY + 42, 1) != 9
        || p.r(MY + 130, 1) != 8
        || Rom::open(&p.cart)?.species(p.r(MY + 88, 2) as usize)?.name != "SALAMENCE"
        || p.ball_types() != [4, 2]
    {
        return Err("wrong trap or missing resources".into());
    }
    new_file("000001.start", b"213")?;
    finish_first_trainer(p, &source, &prior)
}
fn finish_first_trainer(mut p: Play, source: &str, prior: &str) -> Result<()> {
    let res = (|| -> Result<()> {
        let en_route = p.blind_mut().resume_trapped;
        p.settle(false)?;
        if en_route {
            p.fixed("t47,45 done")?;
        }
        let (_, travel) = ROAD
            .split_once("t47,45 done ")
            .ok_or("missing first trainer")?;
        let (before, after) = travel
            .split_once("w g33,5 done e v26,26 heal")
            .ok_or("rival split")?;
        p.fixed(before)?;
        if p.field_choice("Route 22 rival: trade a full-health optional battle for XP before the locked Pewter gym",&["rival","skip"])?=="rival"{p.fixed("w g33,5 done e v26,26 heal")?;}
        p.fixed(after)?;
        p.fixed(include_str!("../../../routes/blind/ship.inputs"))?;
        p.fixed(include_str!("../../../routes/blind/erika.inputs"))?;
        p.late_game()
    })();
    write_extension(p, source, prior, res)
}
fn write_extension(mut p: Play, source: &str, prior: &str, res: Result<()>) -> Result<()> {
    let status = match res {
        Ok(()) => "Hall of Fame candidate, pending independent verification".to_owned(),
        Err(e) => e.to_string(),
    };
    let wins = p.blind_mut().wins;
    let line = format!("frames={} wins={wins} status={status}", p.inputs.len());
    let encoded = crate::tape::encode(&p.inputs);
    if !crate::tape::expand(&encoded)?.starts_with(&crate::tape::expand(source)?) {
        return Err("changed interruption".into());
    }
    new_file("000001.route", encoded.as_bytes())?;
    new_file("000001.result", line.as_bytes())?;
    let (identity, _) = prior
        .split_once("frames=")
        .ok_or("interrupted draw identity")?;
    new_file("results.tsv", format!("{identity}{line}\n").as_bytes())?;
    crate::speed::mirror::send(&p.inputs);
    println!("{line}");
    Ok(())
}

/// The original fixed five-throw loop stopped after the ship. No reroll:
/// all five attempts and every mask before them must be reproduced first.
pub(crate) fn resume_34786(clean: &str) -> Result<()> {
    let old = "../coached34786";
    let cart = fs::read(clean)?;
    let source = fs::read_to_string(format!("{old}/000001.route"))?;
    let prior = fs::read_to_string(format!("{old}/results.tsv"))?;
    let checks = fs::read(format!("{old}/reference.check"))?;
    if !crate::coach::active()
        || digest(&cart) != STOCK
        || std::env::var_os("SKIM_RUN").is_some()
        || digest(source.as_bytes())
            != "0c5a5f355e3cc76f6d8515b7d4bf3f9a5cd984606b3a95419800dba44060d566"
        || digest(prior.as_bytes())
            != "7a8c17b4fa8a5988419e49201deaabec86bbfb8235cd02a9b9c72418bb4fc1ae"
        || digest(&checks) != "24c0feae521ec2ff37a574d7ca22e50b28cc818c3678d57841d7dde8d93742c3"
        || fs::read(format!("{old}/native.check"))? != checks
        || digest(&fs::read(format!("{old}/000001.log"))?)
            != "047136153b587c4d3f9087ad37e8c8bb823781b25033e12a3bb3ca5dacf25e80"
        || digest(&fs::read("draws.tsv")?)
            != "b97d204bb1bff26a4a47f6bdc6539b9335b22d3d179040dce7d86df96ac35d77"
        || fs::read(format!("{old}/000001.start"))? != b"312"
        || fs::read_to_string(format!("{old}/000001.result"))?
            != "frames=299082 wins=42 status=helper: five starter balls spent"
    {
        return Err("not the verified Route 6 interruption".into());
    }
    let (mut c, h) = start("./core.so", "adapter/game.gba")?;
    if h != "SKIM1 ae3da24cf29f43e9b7bfa06f9d3e420b99078d754ac9aba0de1285a62d04a64d a6166491282a490e4a1544544616675208d493ceace4d7cc5fb987203d2280b4"
    {
        return Err("wrong Route 6 replay core or game".into());
    }
    c.forward_only();
    let inputs = crate::tape::expand(&source)?;
    let committed = fs::read(format!("{old}/committed.keys"))?;
    if inputs.len() != 299082
        || committed.len() != 286627 * 2
        || !inputs
            .iter()
            .flat_map(|k| k.to_le_bytes())
            .take(committed.len())
            .eq(committed)
    {
        return Err("changed Route 6 commitments".into());
    }
    for (i, &key) in inputs.iter().enumerate() {
        c.frame(key);
        if (i + 1) % 128 == 0 {
            crate::speed::mirror::send(&inputs[..=i]);
        }
        if i >= 295105 && c.read(0x20242da, 2)? == 0 {
            return Err("already fainted during capture".into());
        }
    }
    if c.fingerprint() != "833fe61591fe6d5d685b8e2ad6c20a4e4d1d0cd9bc0fa875411d6ad28ae305c4" {
        return Err("wrong interruption fingerprint".into());
    }
    let mut p = Play {
        c,
        inputs,
        cart,
        straight: Some(Policy {
            blind: Some(Blind {
                wins: 42,
                pewter_wins: 2,
                cerulean_wins: 3,
                runners: vec![160],
                route_balls: true,
                bought_balls: 6,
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
        || p.r(MY, 2) != 160
        || p.r(MY + 42, 1) != 38
        || p.r(MY + 40, 2) != 70
        || p.r(MY + 44, 2) != 151
        || p.r(MY + 76, 4) & 255 != 0x10
        || p.ball_types() != [4, 9]
        || Rom::open(&p.cart)?.species(p.r(MY + 88, 2) as usize)?.name != "AZUMARILL"
    {
        return Err("not at the live solo Route 6 prompt with balls".into());
    }
    new_file("000001.start", b"312")?;
    let res = (|| -> Result<()> {
        p.helper_remaining(5)?;
        let (_, path) = include_str!("../../../routes/blind/erika.inputs")
            .split_once("g14,29 helper ")
            .ok_or("missing helper checkpoint")?;
        p.fixed(path)?;
        p.late_game()
    })();
    write_extension(p, &source, &prior, res)
}
pub fn run(clean: &str, game: &str, order: &str, out: &str) -> Result<()> {
    if !matches!(order, "123" | "132" | "213" | "231" | "312" | "321") {
        return Err("expected a precommitted ball order".into());
    }
    if std::env::var_os("SKIM_RUN").is_some() {
        return Err("fixed movement required".into());
    }
    let cart = fs::read(clean)?;
    if digest(&cart) != STOCK {
        return Err("public reference must be clean 1.1".into());
    }
    new_file(format!("{out}.start"), order.as_bytes())?;
    let (mut c, _) = start("./core.so", game)?;
    c.forward_only();
    let mut p = Play {
        c,
        inputs: vec![],
        cart,
        straight: Some(Policy {
            blind: Some(Blind {
                lab: true,
                ..Blind::default()
            }),
            ..Policy::default()
        }),
    };
    let res = (|| -> Result<()> {
        if crate::coach::active() {
            // Take the bedroom PC item without knowing its randomized value.
            // Restore the normal position facing the console before the stairs.
            let (options, stairs) = INTRO
                .split_once("Right:59")
                .ok_or("missing bedroom checkpoint")?;
            p.fixed(options)?;
            p.fixed("t1,1 -:75 *A:290 -:30 *B:270 g6,6 f6,5")?;
            crate::coach::event(&format!(
                "Bedroom PC withdrawn; bag IDs {:?}",
                p.bag_contents()
            ));
            p.fixed(&format!("Right:59{stairs}"))?;
        } else {
            p.fixed(INTRO)?;
        }
        p.starter_blind(order)?;
        if crate::coach::active() {
            // Collect our guaranteed Route 1 potion and reach the Forest
            // before any optional risky fight. No lab stat-based retirement.
            let (to_rival, after) = ROAD
                .split_once("w g33,5 done e v26,26 heal")
                .ok_or("missing Route 22 branch")?;
            let (_, travel) = to_rival
                .split_once("v6,12 n n v36,19")
                .ok_or("missing post-lab route")?;
            p.fixed("*B:200")?;
            p.unequip_lead(1, 0)?;
            let (before_mart, after_mart) = travel
                .split_once("sample n v26,26 heal g20,8 done")
                .ok_or("missing post-parcel Center leg")?;
            p.fixed(&format!(
                "v6,12 n n v36,19{before_mart}sample n v26,26 heal"
            ))?;
            p.buy_reserve()?;
            p.fixed(&format!("g20,8 done{after_mart}"))?;
            let next=p.field_choice("Route 22 rival: trade a full-health optional battle for XP before the locked Pewter gym",&["rival","skip"])?;
            if next == "rival" {
                p.fixed("w g33,5 done e v26,26 heal")?;
            }
            p.fixed(after)?;
        } else {
            p.fixed(ROAD)?;
        }
        println!("badge\tBrock\t{}", p.inputs.len());
        p.fixed(include_str!("../../../routes/blind/ship.inputs"))?;
        println!("stage\tAnne\t{}", p.inputs.len());
        p.fixed(include_str!("../../../routes/blind/erika.inputs"))?;
        println!("stage\tErika\t{}", p.inputs.len());
        if crate::coach::active() {
            p.late_game()?;
        }
        Ok(())
    })();
    let wins = p.blind_mut().wins;
    let status = match res {
        Ok(()) if crate::coach::active() => {
            "Hall of Fame candidate, pending independent verification".to_string()
        }
        Ok(()) => "stage complete".to_string(),
        Err(e) => e.to_string(),
    };
    let line = format!("frames={} wins={wins} status={status}", p.inputs.len());
    println!("{line}");
    new_file(
        format!("{out}.route"),
        crate::tape::encode(&p.inputs).as_bytes(),
    )?;
    new_file(format!("{out}.result"), line.as_bytes())?;
    crate::speed::mirror::send(&p.inputs);
    Ok(())
}
