//! Bridge from observed singles battle information to the offline planner.
//! Only after every alternative has been compared do we advance any frames.
use crate::{
    Result, campaign,
    horizon::{self, Resources},
    mind::{self, Info},
    play::Play,
    rom::{Move, Rom},
};
const MON: u32 = 0x2023be4;
impl Play {
    fn active(&self, i: u32) -> Info {
        let a = MON + i * 88;
        let d = 0x2023e0c + i * 28;
        let mut p = Info::fresh(self.observed(i));
        p.hp = self.r(a + 40, 2);
        p.stages = std::array::from_fn(|j| self.r(a + 24 + j as u32, 1));
        p.status = [
            self.r(a + 76, 4),
            self.r(a + 80, 4),
            self.r(0x2023dfc + 4 * i, 4),
            self.r(0x2023dde + 2 * i, 2),
        ];
        p.last = self.r(0x2023d98 + 2 * i, 2) as usize;
        p.seen[0] = p.last;
        p.disabled = [self.r(d + 4, 2) as usize, self.r(d + 6, 2) as usize];
        p.first = self.r(d + 22, 1);
        p.taunt = self.r(d + 19, 1) & 15;
        p.stock = self.r(d + 9, 1);
        p.protect = self.r(d + 8, 1);
        p
    }
    fn current_moves(&self, r: &Rom, i: u32) -> Result<([Move; 4], [u32; 4])> {
        let a = MON + i * 88;
        let mut moves = std::array::from_fn(|_| Move::default());
        for (j, m) in moves.iter_mut().enumerate() {
            let id = self.r(a + 12 + j as u32 * 2, 2) as usize;
            if id != 0 {
                *m = r.attack(id)?;
            }
        }
        Ok((moves, std::array::from_fn(|j| self.r(a + 36 + j as u32, 1))))
    }
    pub(crate) fn deliberate(&mut self) -> Result<()> {
        let r = Rom::open(&self.cart)?;
        let id = self.r(0x20386ae, 2) as usize;
        let mut p = self.active(0);
        let e = self.active(1);
        let me = p.mon;
        let species = self.r(MON, 2) as usize;
        p.possibilities = r.species(species)?.abilities;
        let (moves, left) = self.current_moves(&r, 0)?;
        let (enemy_moves, opp_pp) = self.current_moves(&r, 1)?;
        let weather = self.r(0x2023f1c, 2);
        let s = Resources {
            player: p,
            moves,
            left,
            friendship: self.r(MON + 43, 1),
            weather,
        };
        let turn = self.r(0x3004fa3, 1);
        let ix = self.r(0x2023bd0, 2) as usize;
        let trainer = self.r(0x2022b4c, 4) & 8 != 0;
        let mut squad = if trainer {
            horizon::lineup(&r, &[id], me)?
        } else {
            vec![horizon::Match {
                trainer: 0,
                enemy: e,
                moves: vec![],
                held: 0,
                xp: 0,
                odds: [0.; 4],
                bags: [0; 4],
                me,
                turn,
            }]
        };
        if ix >= squad.len() {
            return Err("active party index out of bounds".into());
        }
        let mut active = squad.remove(ix);
        let mut queue = vec![];
        for (j, mut f) in squad.into_iter().enumerate() {
            let k = j + usize::from(j >= ix);
            let hp = self.r(0x202402c + 100 * k as u32 + 86, 2);
            if hp > 0 {
                f.enemy.hp = hp.min(f.enemy.mon.stats[0]);
                queue.push(f)
            }
        }
        active.enemy = e;
        active.enemy.reserves = queue.len() as u32;
        active.moves = enemy_moves.into_iter().take_while(|m| m.id != 0).collect();
        active.held = self.r(MON + 88 + 46, 2) as usize;
        active.turn = turn;
        if trainer {
            active.predict(&r, p, weather, opp_pp, 64)?;
        } else {
            active.odds = [1. / active.moves.len() as f64; 4];
        }
        let replies = active
            .moves
            .iter()
            .zip(active.odds)
            .map(|(m, x)| format!("{}:{:.2}", m.name, x))
            .collect::<Vec<_>>()
            .join(",");
        let mut fights = vec![active];
        fights.extend(queue);
        if trainer {
            fights.extend(horizon::lineup(&r, campaign::after(id), me)?);
        }
        let mut xp = mind::threshold(&r, species, me.level) + fights[0].xp;
        let mut lv = me.level;
        let mut base = self.actor(0);
        let badges = self.r(self.sb() + 0xfe4, 1);
        for (j, x) in base.stats.iter_mut().enumerate().skip(1) {
            if badges & [0, 1, 16, 4, 64, 64][j] != 0 {
                *x = *x * 11 / 10
            }
        }
        for f in fights.iter_mut().skip(1) {
            while lv < 100 && xp >= mind::threshold(&r, species, lv + 1) {
                lv += 1
            }
            xp += f.xp;
            let mut projected = if f.trainer == id { me } else { base };
            projected.level = lv;
            for (j, x) in projected.stats.iter_mut().enumerate() {
                let k = if j == 0 { 10 } else { 5 };
                *x = x.saturating_sub(k) * lv / me.level + k;
            }
            f.me = projected;
            f.predict(&r, Info::fresh(projected), 0, [1; 4], 8)?;
        }
        let best = horizon::solve(&r, &s, &fights, if fights.len() >= 20 { 24 } else { 36 })
            .ok_or("no legal response")?;
        let &(_, slot, low) = best.path.first().ok_or("no legal action in this state")?;
        let m = &s.moves[slot];
        println!(
            "turn\t{}\t{id}\t{species} L{} {}/{} vs {} L{} {} ab={} use #{} {} pp={} low={low} AI=[{replies}] through={}/{} forecastHP={} ppLeft={:?} risk={}",
            self.inputs.len(),
            me.level,
            p.hp,
            me.stats[0],
            self.r(MON + 88, 2),
            e.mon.level,
            e.hp,
            e.mon.ability,
            m.id,
            m.name,
            s.left[slot],
            best.reached,
            fights.len(),
            best.hp,
            best.pp,
            best.risk
        );
        self.straight.as_mut().unwrap().turns += 1;
        self.cursor(0x2023ffc, slot as u32)?;
        self.tap(256);
        Ok(())
    }
}
