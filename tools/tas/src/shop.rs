//! Guarded Viridian reserve and one emergency Vermilion resupply. Buy only
//! ordinary Poké Balls. Checks use the selected line and visible order total,
//! the actual shop UI, never inventory quantity words or the money key.
use crate::{Result, play::Play};
const QUANTITY: u32 = 0x809bda1;
const BUY: u32 = 0x809adf9;
const LIST: u32 = 0x809bbd5;
const PAID: u32 = 0x809bf7d;
const BALL: u32 = 4;
const EXTRA: u32 = 6;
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
        check_order(item, count, price, want)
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
