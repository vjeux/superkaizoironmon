//! Infer a successful enemy Transform from the two rendered messages. Keep
//! the previous menu's public runner data, never any opposing battle struct.
use crate::{
    player::{View, setup::Stages, tree::Replica},
    scout::Actor,
};

#[derive(Clone, Copy)]
struct Snapshot {
    form: Replica,
    ids: [usize; 4],
    // Only count displayed use. Ignore our remaining PP entirely. When a
    // copied slot might be gone, stop predicting from a full four-slot set.
    left: [u8; 4],
}
#[derive(Default)]
pub(super) struct Trace {
    prior: Option<Snapshot>,
    active: Option<Snapshot>,
}
impl Trace {
    pub(super) fn form(&self) -> Option<Replica> {
        self.active.map(|s| s.form)
    }
    pub(super) fn attacks(&self) -> Option<[usize; 4]> {
        self.active
            .filter(|s| !s.left.contains(&0) && !s.ids.contains(&0))
            .map(|s| s.ids)
    }
    pub(super) fn observe(&mut self, lines: &str, v: &View, own: Actor, stages: Stages) -> bool {
        let switched = lines.contains(" SENT OUT ") || lines.contains(" WOULD LIKE TO BATTLE!");
        if switched {
            self.active = None;
            self.prior = None;
        }
        let mut announced = None;
        let mut changed = false;
        for line in lines
            .lines()
            .filter(|l| !crate::player::berry_hustle(l))
            .filter_map(|l| l.strip_prefix("FOE "))
        {
            if let Some((who, name)) = line.split_once(" USED ") {
                announced = (name == "TRANSFORM!").then_some(who);
                if let Some(active) = self.active.as_mut() {
                    if let Some(i) = v
                        .moves
                        .iter()
                        .position(|m| m.name == name.trim_end_matches('!'))
                    {
                        active.left[i] = active.left[i].saturating_sub(1);
                    } else {
                        active.left = [0; 4];
                    }
                }
            } else if let Some((who, into)) = line.split_once(" TRANSFORMED INTO ")
                && announced == Some(who)
                && into.strip_suffix('!') == Some(v.foe.name.as_str())
                && let Some(prior) = self.prior
                && prior.ids == v.moves.each_ref().map(|m| m.id)
                && prior.form.types == own.types
                && v.foe.types == own.types
            {
                self.active = Some(prior);
                changed = true;
                announced = None;
            }
        }
        if let Some(s) = self.active
            && s.ids != v.moves.each_ref().map(|m| m.id)
        {
            self.active = None;
        }
        self.prior = Some(Snapshot {
            form: Replica {
                source_base: v.foe.base,
                types: own.types,
                ability: own.ability,
                stats: std::array::from_fn(|i| {
                    stages.scale(Stages::default(), i, own.stats[i + 1])
                }),
            },
            ids: v.moves.each_ref().map(|m| m.id),
            left: v.moves.each_ref().map(|m| {
                if own.ability == 46 {
                    m.pp.min(5).div_ceil(2)
                } else {
                    m.pp.min(5)
                }
            }),
        });
        changed
    }
}
#[test]
fn requires_success_refills_spent_slots_and_releases_on_sendout() {
    use crate::rom::{Move, Species};
    let own = Actor {
        stats: [222, 53, 42, 143, 182, 63],
        types: [11, 11],
        ability: 1,
        level: 49,
    };
    let mut v = View {
        mine: own,
        hp: 119,
        moves: [
            (299, "BLAZE KICK"),
            (225, "DRAGONBREATH"),
            (202, "GIGA DRAIN"),
            (323, "WATER SPOUT"),
        ]
        .map(|(id, n)| Move {
            id,
            name: n.into(),
            pp: 10,
            ..Default::default()
        }),
        pp: [0, 16, 0, 0],
        foe: Species {
            name: "REGICE".into(),
            types: [15, 15],
            base: [100; 6],
            ..Default::default()
        },
        level: 36,
        pixels: 36,
        lab: false,
        disabled: 0,
        last_forbidden: 0,
        long_window: true,
    };
    let mut trace = Trace::default();
    let stages = Stages::default();
    assert!(!trace.observe("WRITER SENT OUT REGICE!", &v, own, stages));
    assert!(!trace.observe(
        "FOE REGICE USED TRANSFORM!\nBUT IT FAILED!",
        &v,
        own,
        stages
    ));
    assert!(!trace.observe(
        "FOE REGICE TRANSFORMED INTO THE WATER TYPE!",
        &v,
        own,
        stages
    ));
    v.foe.name = "FERALIGATR".into();
    v.foe.types = own.types;
    v.foe.base = [90; 6];
    assert!(trace.observe(
        "FOE REGICE USED TRANSFORM!\nFOE REGICE TRANSFORMED INTO FERALIGATR!",
        &v,
        own,
        stages
    ));
    assert_eq!(trace.form().unwrap().source_base, [100; 6]);
    assert_eq!(trace.form().unwrap().stats[2], 143);
    // Hold the lead data and synthetic rolls fixed. Model an exposed
    // paralyzed runner against a copy with its own speed, not ours / 4.
    // All four copied moves are present despite only one available to us.
    use crate::player::{
        Notes,
        tree::{self, Context, Pool},
    };
    v.mine.stats[3] = 35;
    let mut dex = vec![Move::default(); 354];
    for (m, (kind, power)) in v
        .moves
        .iter_mut()
        .zip([(10, 85), (16, 60), (12, 60), (11, 150)])
    {
        m.kind = kind;
        m.power = power;
        m.accuracy = 100;
        dex[m.id - 1] = m.clone();
    }
    let mut chart = [[10; 18]; 18];
    chart[10][11] = 5;
    chart[12][11] = 20;
    chart[11][11] = 5;
    let opts = Context {
        mask: 2,
        paralyzed: true,
        ..Default::default()
    };
    let notes = Notes::default();
    let base = tree::search(&v, &notes, &chart, opts, 12288).unwrap();
    let informed = tree::search_with(
        &v,
        &notes,
        &chart,
        Context {
            replica: trace.form(),
            ..opts
        },
        12288,
        Some(Pool {
            all: &dex,
            seen: trace.attacks().unwrap(),
            last: None,
        }),
    )
    .unwrap();
    let cleared = |report: &str| {
        report
            .split_once("clear=")
            .unwrap()
            .1
            .split(',')
            .next()
            .unwrap()
            .parse::<usize>()
            .unwrap()
    };
    println!(
        "synthetic pressure: {}\nsynthetic copy: {}",
        base.report, informed.report
    );
    assert_eq!(base.first, 1);
    assert_eq!(informed.first, 1);
    assert!(cleared(&informed.report) < cleared(&base.report));
    for _ in 0..5 {
        assert_eq!(trace.attacks(), Some([299, 225, 202, 323]));
        trace.observe("FOE REGICE USED GIGA DRAIN!", &v, own, stages);
    }
    assert!(trace.attacks().is_none());
    trace.observe("WRITER SENT OUT FERALIGATR!", &v, own, stages);
    assert!(trace.form().is_none());
}
