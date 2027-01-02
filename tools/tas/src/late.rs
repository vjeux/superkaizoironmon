//! Post-Celadon navigation. The diagnostic entry accepts ONLY the historical,
//! manipulated cartridge. It cannot produce a submission or touch a live draw.
use crate::{
    Result,
    blind::{Blind, STOCK},
    core::Snapshot,
    digest,
    play::Play,
    start,
    straight::Policy,
};
use std::{fs, path::Path};
pub const FUCHSIA: &str = include_str!("../../../routes/blind/fuchsia.inputs");
pub const SAFFRON: &str = include_str!("../../../routes/blind/saffron.inputs");
pub const CINNABAR: &str = include_str!("../../../routes/blind/cinnabar.inputs");
pub const LEAGUE: &str = include_str!("../../../routes/blind/league.inputs");
const SAFARI_IN: &str = "badge:0f map:3.7 v25,31 g11,2 Up:6 -:10 A -:55 A -:60 A -:80 *A:13 -:42 Down -:10 A -:125 Right -:16 A -:13 A -:65 A -:120 *B:65 *A:26 *B:190";
const SAFARI_WEST: &str = "g7,8 Down:12 -:120 done g45,21 g45,6 v24,5 g4,4 Up:8 yes map:1.63 v43,16 v8,10 v11,34 map:1.66 t28,14 done key:353 v12,7 t6,5 done v4,9 v30,5 v21,34 g18,27 map:1.66";
const EXIT: &str = "A -:55 *A:86 *B:390 map:11.0 v4,7 g45,6 g45,17 g29,17 g29,26 v33,31 t3,5 done v6,9 v25,31 g11,2 map:11.5";
const PC: &str = "Up:6 -:10 A -:55 A -:60 A -:80 *A:13 -:42";
const DEPOSIT: &str = "Down -:7 A -:210 A -:50 A -:75 A -:180 *B:60 *A:18 *B:310";
const BACK: &str = "A -:210 A -:40 A -:75 A -:190 *B:60 *A:18 *B:310";
impl Play {
    pub(crate) fn late_token(&mut self, t: &str) -> Result<bool> {
        match t {
            "route11-trial" => {
                use crate::eleven_trial::{Arm, ENV};
                let arm = match std::env::var(ENV) {
                    Ok(s) => Arm::parse(&s).ok_or("invalid Route 11 assignment")?,
                    Err(std::env::VarError::NotPresent) => Arm::Outside,
                    Err(e) => return Err(e.into()),
                };
                if arm != Arm::Outside {
                    crate::coach::event(&format!(
                        "Checkpoint: Route 11 trial v1 {} before Surge.",
                        arm.name()
                    ));
                    if arm == Arm::Train {
                        self.route11_train()?;
                    }
                }
            }
            "tunnel-supply" => self.tunnel_supply()?,
            "fly-saffron" => self.fly_saffron()?,
            "fly-fuchsia" => self.fly_fuchsia()?,
            "fly-pallet" => self.fly_pallet()?,
            "fly-viridian" => self.fly_viridian()?,
            "teach-surf" => self.teach_partner(3)?,
            "teach-strength" => self.teach_partner(4)?,
            _ => return Ok(false),
        }
        Ok(true)
    }
    pub(crate) fn late_game(&mut self) -> Result<()> {
        self.fixed(FUCHSIA)?;
        self.enter()?;
        self.safari()?;
        if self.blind_mut().final_runner.is_none() {
            return Err("Safari pivot not established".into());
        }
        self.fixed(SAFFRON)?;
        self.fixed(CINNABAR)?;
        self.fixed(LEAGUE)?;
        // This is an ending candidate, NOT proof. Only check after the route
        // enters the Hall. Final validation is an independent power-on replay.
        for i in 0..3600 {
            if self.map() == 1080 && self.r(self.sb() + 0xfe4, 1) == 255 && self.r(0x20242da, 2) > 0
            {
                let sb = self.sb();
                let earned = |flag: u32| {
                    self.c
                        .read(sb + 0xee0 + flag / 8, 1)
                        .is_ok_and(|b| b & (1 << (flag % 8)) != 0)
                };
                if earned(0x4bc) && earned(0x82c) {
                    self.frames(0, 600);
                    return Ok(());
                }
            }
            self.frames(if i % 2 == 0 { 1 } else { 0 }, 1);
        }
        Err("Hall of Fame transition not confirmed".into())
    }
    pub(crate) fn expect_party(&self, n: u32) -> Result<()> {
        if self.r(0x2024029, 1) != n || self.r(0x20242da, 2) == 0 || self.cb() != 0x80565c9 {
            return Err(format!("expected {n} party members, live lead, and overworld").into());
        }
        Ok(())
    }
    pub(crate) fn start_menu(&mut self, row: u32) -> Result<()> {
        if self.locked() || self.cb() != 0x80565c9 {
            return Err("not free to open start menu".into());
        }
        self.fixed("Start -:60")?;
        for _ in 0..8 {
            let i = self.r(0x20370f4, 1);
            if i == row {
                return Ok(());
            }
            self.fixed(if i < row { "Down -:8" } else { "Up -:8" })?;
        }
        Err("start cursor did not settle".into())
    }
    fn enter(&mut self) -> Result<()> {
        self.expect_party(2)?;
        self.fixed(SAFARI_IN)?;
        self.expect_party(1)?;
        self.fixed(SAFARI_WEST)?;
        self.expect_party(1)
    }
    pub(crate) fn leave(&mut self) -> Result<()> {
        self.fixed("map:1.66")?;
        self.start_menu(0)?;
        self.fixed(EXIT)
    }
    pub(crate) fn box_others(&mut self, mut best: usize, n: usize) -> Result<()> {
        if n == 0 || n > 3 || best >= n {
            return Err("invalid candidate count".into());
        }
        for left in (2..=n).rev() {
            self.expect_party(left as u32 + 1)?;
            self.fixed("map:11.5 g11,2")?;
            self.fixed(PC)?;
            self.fixed("Down -:10 A -:160 Right -:16")?;
            if best == 0 {
                self.fixed("Down -:16")?;
            } else {
                best -= 1;
            }
            self.fixed("A -:30 A -:75 A -:180 *B:65 *A:26 *B:190")?;
            self.expect_party(left as u32)?;
        }
        Ok(())
    }
    pub(crate) fn transfer(&mut self) -> Result<()> {
        self.expect_party(2)?;
        self.fixed("map:11.5 g11,2")?;
        self.fixed(PC)?;
        self.fixed(DEPOSIT)?;
        self.expect_party(1)?;
        self.fixed(PC)?;
        // If the original starter was boxed, the helper occupies the next slot.
        if self.blind_mut().pivoted {
            self.fixed("A -:210 Right -:16 A -:40 A -:75 A -:190 *B:60 *A:18 *B:310")?;
        } else {
            self.fixed(BACK)?;
        }
        self.expect_party(2)
    }
    fn fly_to(&mut self, path: &str) -> Result<()> {
        self.expect_party(2)?;
        self.start_menu(1)?;
        self.fixed("A -:125 Right -:12 A -:30")?;
        if self.cb() != 0x811ec19 || self.r(0x203b0a9, 1) != 1 {
            return Err("Flight: expected helper".into());
        }
        self.fixed("Down -:7 Down -:7 A -:220")?;
        self.fixed(path)?;
        self.fixed("A -:26 *A:40 *B:430")
    }
    fn fly_saffron(&mut self) -> Result<()> {
        self.fixed("map:3.7")?;
        self.fly_to("Up -:10 Up -:10 Up -:10 Up -:10 Up -:10 Up -:10 Right -:10 Right -:15")?;
        self.fixed("map:3.10")
    }
    fn fly_fuchsia(&mut self) -> Result<()> {
        self.fixed("map:3.10")?;
        self.fly_to(
            "Down -:10 Down -:10 Down -:10 Down -:10 Down -:10 Down -:10 Left -:10 Left -:15",
        )?;
        self.fixed("map:3.7")
    }
    fn fly_pallet(&mut self) -> Result<()> {
        self.fixed("map:3.7")?;
        self.fly_to("Left -:10 Left -:10 Left -:10 Left -:10 Left -:10 Left -:10 Left -:10 Left -:10 Up -:10")?;
        self.fixed("map:3.0 g8,16 t8,17 yes s map:3.39")
    }
    fn fly_viridian(&mut self) -> Result<()> {
        self.fixed("map:3.8")?;
        self.fly_to("Up -:10 Up -:10 Up -:10 Up -:10 Up -:10 Up -:15")?;
        self.fixed("map:3.1 v36,10 map:5.1")
    }
}
// This is deliberately separate from blind::run. No generic token program or
// savestate support in the live player. Verify the fixture before loading it.
pub fn fixture(clean: &str, game: &str, from: &str, case: &str, out: &str) -> Result<()> {
    if digest(&fs::read(game)?) != crate::CART {
        return Err("field-test only runs on the ineligible fixed-seed movie cartridge".into());
    }
    let cart = fs::read(clean)?;
    if digest(&cart) != STOCK {
        return Err("need clean 1.1 reference".into());
    }
    let (mut c, h) = start("./core.so", game)?;
    let raw = fs::read(format!("{from}.keys"))?;
    let state = fs::read(format!("{from}.state"))?;
    if fs::read_to_string(format!("{from}.id"))?
        != format!("{h} {} {}", digest(&raw), digest(&state))
        || !raw.len().is_multiple_of(2)
    {
        return Err("wrong UI fixture".into());
    }
    c.restore(&Snapshot(state))?;
    c.forward_only();
    let mut p = Play {
        c,
        inputs: Vec::new(),
        cart,
        straight: Some(Policy {
            blind: Some(Blind::default()),
            ..Default::default()
        }),
    };
    let result = (|| match case {
        "reserve-balls" => {
            p.blind_mut().route_balls = true;
            p.buy_reserve()?;
            p.fixed("g20,8 done")
        }
        "restock" => {
            p.blind_mut().bought_balls = 6;
            p.blind_mut().rescue_throws = 2;
            p.blind_mut().route_balls = true;
            p.restock_helper(9)?;
            if p.blind_mut().bought_balls != 12
                || p.blind_mut().rescue_throws != 2
                || !p.ball_types().contains(&4)
            {
                return Err("unverified restock".into());
            }
            p.expect_party(1)
        }
        "ball-quote" => {
            p.frames(0, 1);
            p.ball_quote(1)
        }
        "route11-train" | "route11-direct" => {
            p.fixed("badge:03 map:3.5")?;
            let (_, route) = include_str!("../../../routes/blind/erika.inputs")
                .split_once("teach-cut\n")
                .ok_or("Cut exit")?;
            let (through, _) = route.split_once(" t8,13 done").ok_or("Surge entrance")?;
            p.fixed(through)?;
            let expected = if case == "route11-train" { 10 } else { 0 };
            if p.blind_mut().wins != expected
                || p.map() != 9006
                || p.pos() != (5, 19)
                || p.r(0x20242da, 2) != p.r(0x20242dc, 2)
                || p.r(0x20242d4, 4) != 0
            {
                return Err("unverified Route 11 trial at Surge entrance".into());
            }
            p.expect_party(2)
        }
        "tunnel-supply" => {
            p.fixed("badge:07 map:3.5 tunnel-supply map:3.5")?;
            if p.blind_mut().tunnel_repels != 4 || p.pos() != (29, 18) {
                return Err("no Repel purchase receipt".into());
            }
            p.expect_party(2)
        }
        "tunnel-pack" => {
            // Isolate renewals from survival: four real uses in one uninterrupted
            // walk outside the Mart on an ineligible cartridge. Use the same
            // field menu and verify that the fourth use removes the stack.
            p.fixed("badge:07 map:3.5 tunnel-supply map:3.5")?;
            if p.blind_mut().tunnel_repels != 4 || p.pos() != (29, 18) {
                return Err("missing four-Repel receipt".into());
            }
            for n in 0..4 {
                if n > 0 {
                    for _ in 0..3 {
                        p.fixed("g11,18 g29,18")?;
                    }
                }
                p.repel_menu()?;
                println!("Repel {} used on the uninterrupted supply fixture", n + 1);
            }
            if p.blind_mut().tunnel_repels != 0
                || p.bag_contents().contains(&86)
                || p.blind_mut().wins != 0
            {
                return Err("unverified Repel exhaustion".into());
            }
            p.expect_party(2)
        }
        "tunnel-traverse" => {
            p.fixed("badge:07 map:1.81")?;
            p.expect_party(2)?;
            if p.pos() != (17, 2) || !p.bag_contents().contains(&86) {
                return Err("need the four-Repel entrance fixture".into());
            }
            p.blind_mut().tunnel_repels = 4;
            p.blind_mut().tunnel_walked = 105;
            let route = include_str!("../../../routes/blind/erika.inputs");
            let (_, from) = route
                .split_once("v8,19 map:1.81\n")
                .ok_or("missing entrance")?;
            let (path, _) = from
                .split_once("\n# Route 10 south:")
                .ok_or("missing exit")?;
            let result = p.fixed(path);
            let state = p.blind_mut();
            println!(
                "supplies remaining {} counted steps {}",
                state.tunnel_repels, state.tunnel_walked
            );
            result?;
            if p.map() != 3028 || p.blind_mut().tunnel_repels >= 3 {
                return Err("unverified Rock Tunnel renewal".into());
            }
            p.expect_party(2)
        }
        "tunnel-spray" => {
            // Fixture gets here from a real four-Repel receipt. This case
            // only exercises the field bag and the visible item-use task.
            p.fixed("badge:07 map:3.5")?;
            p.blind_mut().tunnel_repels = 4;
            p.repel_menu()?;
            p.expect_party(2)
        }
        "celadon-first-center" => {
            p.fixed("badge:07 map:3.6")?;
            let route = include_str!("../../../routes/blind/erika.inputs");
            let (_, entry) = route
                .split_once("v6,8 w map:3.6 ")
                .ok_or("first Celadon entry")?;
            let (heal, tea) = entry.split_once(" v30,11 ").ok_or("Tea entrance")?;
            p.fixed(heal)?;
            if p.pos() != (48, 12)
                || p.r(0x20242da, 2) != p.r(0x20242dc, 2)
                || p.r(0x20242d4, 4) != 0
                || p.blind_mut().wins != 0
            {
                return Err("unverified first Celadon Center".into());
            }
            let (through_tea, _) = tea.split_once("\nw t41,11").ok_or("Fly route")?;
            p.fixed(&format!("v30,11 {through_tea} map:3.6"))?;
            if p.pos() != (30, 12) || p.blind_mut().wins != 0 {
                return Err("unexpected Tea exit".into());
            }
            p.expect_party(2)
        }
        "lavender-road" | "lavender-direct" => {
            p.fixed("badge:07 map:3.28")?;
            p.expect_party(2)?;
            if p.pos() != (8, 58) {
                return Err("expected south Rock Tunnel exit".into());
            }
            if case == "lavender-direct" {
                p.fixed("s map:3.4 v6,5 map:8.0 heal")?;
            } else {
                let route = include_str!("../../../routes/blind/erika.inputs");
                let (_, start) = route
                    .split_once("v18,37 map:3.28\n")
                    .ok_or("missing south exit")?;
                let (walk, _) = start
                    .split_once(" v18,6 v18,9 ")
                    .ok_or("missing first Tower visit")?;
                p.fixed(walk)?;
                if p.blind_mut().wins != 0 {
                    return Err("unexpected Route 10 battle".into());
                }
            }
            p.fixed("map:3.4")?;
            if p.pos() != (6, 6) || p.r(0x20242da, 2) != p.r(0x20242dc, 2) || p.r(0x20242d4, 4) != 0
            {
                return Err("Lavender heal not verified".into());
            }
            p.expect_party(2)
        }
        "rock-east" | "rock-west" | "rock-last" => {
            p.fixed("badge:07")?;
            p.expect_party(2)?;
            let path = include_str!("../../../routes/blind/erika.inputs");
            let (_, route) = path
                .split_once("v8,19 map:1.81\n")
                .ok_or("missing Rock Tunnel entrance")?;
            let (east, rest) = route
                .split_once("v20,13 map:1.82 ")
                .ok_or("missing west leg")?;
            let (west, rest) = rest.split_once("\ng44,26 ").ok_or("missing exit leg")?;
            let (last, _) = rest
                .split_once("\n# Route 10 south:")
                .ok_or("missing Rock Tunnel exit")?;
            match (case, p.map(), p.pos()) {
                ("rock-east", 1081, (17, 2)) => p.fixed(east)?,
                ("rock-west", 1082, (27, 12)) => p.fixed(west)?,
                ("rock-last", 1081, (45, 21)) => p.fixed(&format!("g44,26 {last}"))?,
                _ => return Err("wrong Rock Tunnel leg entrance".into()),
            }
            let expected = match case {
                "rock-east" => (1081, (4, 2)),
                "rock-west" => (1081, (45, 21)),
                _ => (3028, (8, 58)),
            };
            if (p.map(), p.pos()) != expected {
                return Err("wrong Rock Tunnel leg exit".into());
            }
            p.expect_party(2)
        }
        "rock-before" | "rock-after" => {
            p.fixed("badge:07 map:1.81")?;
            if p.pos() != (17, 2) {
                return Err("not at the Rock Tunnel entrance".into());
            }
            p.expect_party(2)?;
            if case == "rock-before" {
                p.fixed("v45,2 v33,3 v20,13 v2,3 v18,37 map:3.28")?;
            } else {
                let (_, tail) = include_str!("../../../routes/blind/erika.inputs")
                    .split_once("v8,19 map:1.81\n")
                    .ok_or("missing Rock Tunnel entrance")?;
                let (segment, _) = tail
                    .split_once("\n# Route 10 south:")
                    .ok_or("missing Rock Tunnel exit")?;
                p.fixed(segment)?;
            }
            p.fixed("badge:07 map:3.28")?;
            if !matches!(p.pos(), (8, 57) | (8, 58)) {
                return Err("not at the south exit".into());
            }
            p.expect_party(2)
        }
        "bill-road" | "bill-trainers" => {
            p.fixed("map:3.44")?;
            if case == "bill-trainers" {
                // The old demonstration's lead still holds its original item.
                // Remove it through the same Summary guard as the live player.
                p.unequip_lead(1, 1)?;
                p.fixed("w s v22,19 heal n e map:3.44")?;
            }
            p.walk_segment("v51,4", true)?;
            p.fixed("map:30.0")?;
            if case == "bill-trainers" && p.blind_mut().wins == 0 {
                return Err("no trainer coverage".into());
            }
            Ok(())
        }
        "bill-center" => p.fixed("map:3.44 w s v22,19 heal n e map:3.44"),
        "pickup-check" => p.check_pickup(),
        "equipment-lab" => p.unequip_lead(1, 0),
        "equipment-solo" => p.unequip_lead(1, 1),
        "equipment-switch" => {
            p.expect_party(2)?;
            p.start_menu(1)?;
            p.fixed("A -:122 Right -:12 A -:33")?;
            p.party_row_from_bottom(1, 2)?;
            p.fixed("A -:24 Left -:12 A -:130 *B:220")?;
            p.unequip_lead(2, 1)
        }
        "equipment-duo" => p.unequip_lead(2, 1),
        "forest" => p.forest_strength().map(|_| ()),
        "routes" => p.fixed(SAFFRON),
        "silph" => p.fixed(
            SAFFRON
                .split_once("# The Silph")
                .unwrap()
                .1
                .split_once('\n')
                .unwrap()
                .1,
        ),
        "sabrina" => p.fixed(
            SAFFRON
                .split_once("# Saffron before")
                .unwrap()
                .1
                .split_once('\n')
                .unwrap()
                .1,
        ),
        "koga" => p.fixed(&format!(
            "fly-fuchsia {}",
            SAFFRON.split_once("fly-fuchsia").unwrap().1
        )),
        "island" => p.fixed(CINNABAR),
        "mansion" => p.fixed(CINNABAR.split_once("map:1.59").unwrap().1),
        "fire-gym" => p.fixed(&format!(
            "v14,11 heal {}",
            CINNABAR.split_once("v14,11 heal\n").unwrap().1
        )),
        "earth" => p.fixed(CINNABAR.split_once("fly-viridian").unwrap().1),
        "road" => p.fixed(LEAGUE),
        "guard" => p.fixed(
            LEAGUE
                .split_once("t7,18 yes")
                .unwrap()
                .1
                .split_once(" t14,6")
                .unwrap()
                .0,
        ),
        "b1" => p.fixed(&format!(
            "g27,6 {}",
            CINNABAR
                .split_once("g27,6")
                .unwrap()
                .1
                .split_once("map:3.8")
                .unwrap()
                .0
        )),
        "saffron-start" => p.fixed(SAFFRON.split_once("fly-saffron").unwrap().1),
        "after-key" => p.fixed(SAFFRON.split_once("key:355").unwrap().1),
        "last-rock" => p.fixed(
            LEAGUE
                .split_once("v34,18 map:1.40")
                .unwrap()
                .1
                .split_once("map:13.0")
                .unwrap()
                .0,
        ),
        "cave" => p.fixed(LEAGUE.split_once("t7,18 yes").unwrap().1),
        "end" => p.fixed(LEAGUE.split_once("map:1.75").unwrap().1),
        "route13" => p.fixed(FUCHSIA.split_once("t14,70 yes").unwrap().1),
        "fly" => p.teach_partner(2),
        "erika" => p.fixed(FUCHSIA),
        "west" => p.enter(),
        "leave" => p.leave(),
        "transfer" => p.transfer(),
        "pivot" | "pivot2" => {
            p.blind_mut().runners.push(131);
            p.safari()
        }
        "inspect" => {
            p.fixed("*B:330")?;
            p.inspect_catch(1, 327, 41).map(|_| ())
        }
        "after-scope" => p.fixed(FUCHSIA.split_once("key:359").unwrap().1),
        "ghost" => p.fixed(FUCHSIA.split_once("map:1.93").unwrap().1),
        "pc" => {
            p.fixed("*B:330")?;
            p.transfer()
        }
        "saffron" => p.fly_saffron(),
        "fuchsia" => p.fly_fuchsia(),
        "pallet" => p.fly_pallet(),
        "viridian" => p.fly_viridian(),
        "league" => p.fixed("badge:ff t13,11 yes v4,1 map:1.75"),
        "sea" => {
            p.teach_partner(3)?;
            p.teach_partner(4)?;
            p.fly_pallet()
        }
        _ => Err("unknown test case".into()),
    })();
    println!(
        "ineligible fixture {case} frames={} map={} position={:?} callback={:x} party={} hp={} level={} wins={}",
        p.inputs.len(),
        p.map(),
        p.pos(),
        p.cb(),
        p.r(0x2024029, 1),
        p.r(0x20242da, 2),
        p.r(0x20242d8, 1),
        p.blind_mut().wins
    );
    // A rejected entrance can fail before the first rendered frame. Preserve
    // the actual guard's diagnostic even when there is no screen to save.
    let capture = p.c.screenshot(Path::new(out));
    result?;
    capture
}
