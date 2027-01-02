//! Guarded ball supply and Rock Tunnel Repels. No other purchases.
//! Checks use the selected line and visible order total,
//! the actual shop UI, never inventory quantity words or the money key.
use crate::{Result, play::Play};
const QUANTITY: u32 = 0x809bda1;
const BUY: u32 = 0x809adf9;
const LIST: u32 = 0x809bbd5;
const PAID: u32 = 0x809bf7d;
const BALL: u32 = 4;
const EXTRA: u32 = 6;
const REPEL: u32 = 86;
const PACK: u32 = 4;
fn repel_quote(id: u32, count: u32, total: u32, want: u32) -> Result<()> {
    if id != REPEL || !matches!(want, 1 | PACK) || count != want || total != 350 * want {
        return Err("not the requested Repel quote; do not purchase".into());
    }
    Ok(())
}
#[test]
fn reject_any_change_to_the_repel_order() {
    assert!(repel_quote(86, 4, 1400, 4).is_ok());
    assert!(repel_quote(86, 1, 350, 1).is_ok());
    for (id, count, price, want) in [
        (4, 4, 1400, 4),
        (86, 3, 1050, 4),
        (86, 4, 350, 4),
        (86, 6, 2100, 6),
        (86, 0, 0, 0),
    ] {
        assert!(repel_quote(id, count, price, want).is_err());
    }
}
fn check_order(id: u32, count: u32, total: u32, want: u32) -> Result<()> {
    if id != BALL || count != want || !(1..=EXTRA).contains(&want) || total != 200 * want {
        return Err("not the requested Poké Ball quote; do not purchase".into());
    }
    Ok(())
}
impl Play {
    /// While the open shop is asking for a quantity, read only the selected
    /// item, displayed count and price. No pointer to the merchandise list.
    pub(crate) fn ball_quote(&self, want: u32) -> Result<()> {
        let (item, count, price) = self.visible_quote()?;
        check_order(item, count, price, want)
    }
    fn visible_quote(&self) -> Result<(u32, u32, u32)> {
        if !self.is_blind() || !matches!(self.map(), 5003 | 9005) || self.cb() != BUY {
            return Err("not the Viridian or Vermilion purchase menu".into());
        }
        let task = (0..16)
            .map(|n| 0x3005090 + 40 * n)
            .find(|&p| self.r(p + 4, 1) != 0 && self.r(p, 4) == QUANTITY)
            .ok_or("no quantity selector")?;
        // gTasks[task].data[5], data[1] and sShopData.itemPrice (US 1.1).
        let item = self.c.read(task + 18, 2)?;
        let count = self.c.read(task + 10, 2)?;
        let price = self.c.read(0x203993c, 4)?;
        println!("quote\t{item}\t{count}\t{price}");
        Ok((item, count, price))
    }
    pub(crate) fn tunnel_supply(&mut self) -> Result<()> {
        if !self.is_blind()
            || self.map() != 3005
            || self.pos() != (15, 7)
            || self.locked()
            || self.r(self.sb() + 0xfe4, 1) != 7
            || self.blind_mut().tunnel_repels != 0
        {
            return Err("not at the post-Surge Center exit".into());
        }
        self.expect_party(2)?;
        let items = self.bag_contents();
        // Don't risk losing item space, buying over an unknown stack, or
        // interpreting an unknown quantity as a guaranteed supply.
        if items.len() >= 38 || items.contains(&REPEL) {
            crate::coach::event(
                "Checkpoint: skipped Repel purchase; pocket crowded or existing stack.",
            );
            return Ok(());
        }
        self.fixed("v29,17 map:9.5 g4,3 f3,3 -:15 A -:130 A -:155")?;
        if self.cb() != BUY || !self.active_task(LIST) {
            return Err("no Vermilion Buy list".into());
        }
        for _ in 0..6 {
            self.fixed("Down -:10")?;
        }
        self.fixed("A -:90")?;
        let (item, n, cost) = self.visible_quote()?;
        repel_quote(item, n, cost, 1)?;
        for _ in 1..PACK {
            self.fixed("Up -:10")?;
        }
        let (item, n, cost) = self.visible_quote()?;
        repel_quote(item, n, cost, PACK)?;
        self.fixed("A -:100")?;
        if self.cb() != BUY
            || self.active_task(QUANTITY)
            || self.r(0x203ade6, 1) != 0
            || self.r(0x203ade8, 1) != 1
        {
            return Err("no Repel confirmation".into());
        }
        self.fixed("A -:110")?;
        if self.cb() != BUY || !self.active_task(PAID) || !self.bag_contents().contains(&REPEL) {
            return Err("no paid Repel receipt".into());
        }
        self.fixed("*B:460 v4,7 map:3.5")?;
        self.expect_party(2)?;
        self.blind_mut().tunnel_repels = PACK as u8;
        self.blind_mut().tunnel_walked = 105;
        crate::coach::event(
            "Checkpoint: bought four Repels for 1400 at Vermilion Mart after Surge, for Rock Tunnel.",
        );
        Ok(())
    }
    pub(crate) fn tunnel_spray(&mut self) -> Result<()> {
        if !matches!(self.map(), 1081 | 1082) || self.blind_mut().tunnel_walked < 105 {
            return Err("not a Rock Tunnel spray checkpoint".into());
        }
        self.repel_menu()
    }
    pub(crate) fn repel_menu(&mut self) -> Result<()> {
        let pos = self.pos();
        let map = self.map();
        self.expect_party(2)?;
        let left = self.blind_mut().tunnel_repels;
        if !(1..=4).contains(&left) || self.r(self.sb() + 0xfe4, 1) != 7 || self.locked() {
            return Err("not ready to use Repel".into());
        }
        let row = self
            .bag_contents()
            .iter()
            .position(|&id| id == REPEL)
            .ok_or("no Repel row")?;
        self.start_menu(2)?;
        self.fixed("A -:125")?;
        self.open_item_row(row, REPEL)?;
        if self.cb() != 0x8107f59
            || self.r(0x203ad30, 2) != REPEL
            || self.r(0x203ade6, 1) != 0
            || self.r(0x203ade8, 1) != 3
        {
            return Err("wrong Repel context menu".into());
        }
        self.fixed("A -:5")?;
        if !self.active_task(0x80a19fd) {
            return Err("no Repel use animation".into());
        }
        self.fixed("-:105 *B:300 done")?;
        self.expect_party(2)?;
        if self.map() != map
            || self.pos() != pos
            || self.locked()
            // We may pick up another copy en route. Do not infer that the
            // pocket must be empty after our fourth purchase has been used.
            || (left > 1 && !self.bag_contents().contains(&REPEL))
        {
            return Err("unexpected field return after Repel".into());
        }
        self.blind_mut().tunnel_repels -= 1;
        self.blind_mut().tunnel_walked = 0;
        crate::coach::event(&format!(
            "Checkpoint: used Repel on map {map} at {pos:?}; {} purchases left.",
            left - 1
        ));
        Ok(())
    }
    pub(crate) fn buy_reserve(&mut self) -> Result<()> {
        if !self.is_blind()
            || self.map() != 3001
            || self.r(self.sb() + 0xfe4, 1) != 0
            || !self.blind_mut().route_balls
            || self.blind_mut().bought_balls != 0
            || self.locked()
        {
            return Err("expected first post-parcel Viridian visit".into());
        }
        if self.blind_mut().early_friend {
            return self.expect_party(2);
        }
        self.expect_party(1)?;
        self.fixed("v36,19 g4,3 f3,3 -:15")?;
        self.buy_six_at(5003)?;
        crate::coach::event(
            "Checkpoint: paid 1200 for six Poké Balls in Viridian. Keep the four-throw scouting limit; reserve extra balls for traps and the field partner.",
        );
        self.fixed("*B:460 v4,7 map:3.1")?;
        self.expect_party(1)
    }
    /// Spend all remaining starter and Viridian balls first. Leave the wild
    /// encounter by Run; never attack it or restore a previous encounter.
    pub(crate) fn restock_helper(&mut self, spent: u32) -> Result<()> {
        if !self.is_blind()
            || self.map() != 3024
            || self.r(0x2024029, 1) != 1
            || self.r(self.sb() + 0xfe4, 1) != 3
        {
            return Err("not on the solo pre-Surge capture route".into());
        }
        let state = self.blind_mut();
        if !state.route_balls
            || state.early_friend
            || state.bought_balls != EXTRA
            || state.rescue_throws.checked_add(spent) != Some(5 + EXTRA)
        {
            return Err("no verified Route 6 restock needed".into());
        }
        if self.cb() == 0x8011115 && (self.control() != 0x802e44d || self.r(0x2022b4c, 4) & 8 != 0)
        {
            return Err("not at the wild Run prompt".into());
        }
        self.settle(false)?;
        self.expect_party(1)?;
        self.fixed("s map:3.5 v15,6 heal v29,17 map:9.5 g4,3 f3,3 -:15")?;
        self.buy_six_at(9005)?;
        crate::coach::event(
            "Checkpoint: eleven throws accounted for. Paid 1200 in Vermilion for six additional Poké Balls, only for the field partner.",
        );
        self.fixed("*B:460 v4,7 map:3.5 n g14,29 map:3.24")?;
        self.expect_party(1)
    }
    fn buy_six_at(&mut self, map: u32) -> Result<()> {
        if self.map() != map || !matches!(map, 5003 | 9005) || self.pos() != (4, 3) {
            return Err("not facing Mart clerk".into());
        }
        self.fixed("A -:130 A -:155")?;
        if self.cb() != BUY || !self.active_task(LIST) {
            return Err("missing Viridian Buy menu".into());
        }
        self.fixed("A -:90")?;
        self.ball_quote(1)?;
        for _ in 1..EXTRA {
            self.fixed("Up -:10")?;
        }
        self.ball_quote(EXTRA)?;
        self.fixed("A -:100")?;
        if self.cb() != BUY
            || self.active_task(QUANTITY)
            || self.r(0x203ade6, 1) != 0
            || self.r(0x203ade8, 1) != 1
        {
            return Err("missing Yes/No confirmation".into());
        }
        self.fixed("A -:110")?;
        if self.cb() != BUY || !self.active_task(PAID) || !self.ball_types().contains(&BALL) {
            return Err("missing paid Poké Ball receipt".into());
        }
        self.blind_mut().bought_balls += EXTRA;
        Ok(())
    }
}
#[test]
fn never_confirm_a_wrong_quote() {
    assert!(check_order(4, 6, 1200, 6).is_ok());
    for (id, n, p) in [
        (13, 6, 1800),
        (13, 6, 1200),
        (4, 5, 1000),
        (4, 6, 600),
        (4, 1, 200),
    ] {
        assert!(check_order(id, n, p, 6).is_err());
    }
}
