//! Learn one small policy from paired, wholly synthetic counterfactuals.
//! Fit the change in checkpoint value, NOT a lookup table of winning seeds.
//! No game cartridge, RNG, hidden enemy or potential catch data in features.
use super::*;
const D: usize = 18;
type X = [f64; D];
struct Row {
    x: X,
    strength: u64,
    stay: ResultRow,
    scout: [ResultRow; 2],
}
fn features(lead: &Lead, t: &Tables) -> X {
    available(lead, t, false)
}
fn available(lead: &Lead, t: &Tables, corrected: bool) -> X {
    let a = lead.actor;
    let [h, atk, def, speed, spa, spd] = a.stats.map(f64::from);
    let s = player::checkpoint_strength(a, &lead.moves, &t.chart) as f64;
    let coverage = (s / 50000.).ln_1p();
    let top = lead
        .moves
        .iter()
        .filter(|m| m.power > 1)
        .map(|m| {
            f64::from(m.power)
                * if m.kind <= 8 { atk } else { spa }
                * if a.types.contains(&m.kind) { 1.5 } else { 1. }
                * f64::from(if m.accuracy == 0 && corrected {
                    100
                } else {
                    m.accuracy.max(1)
                })
                / 100.
        })
        .fold(0., f64::max)
        / 2000.;
    let swift = speed / 20.;
    let bulk = h * def.min(spd) / 600.;
    let has = |id| f64::from(lead.moves.iter().any(|m| m.id == id));
    [
        1.,
        coverage,
        coverage * coverage,
        swift,
        swift * swift,
        f64::from(speed < 13.),
        bulk,
        top,
        top * swift,
        top * bulk,
        swift * bulk,
        (f64::from(a.level) - 8.),
        atk / 20.,
        spa / 20.,
        def / 20.,
        spd / 20.,
        has(294) + has(347),
        has(14) + has(349),
    ]
}
fn row(t: &Tables, key: u64, budget: usize, shift: bool) -> Row {
    let mut g = Dice(key);
    let mut s = g.draw(&t.species);
    while !s.eligible() {
        s = g.draw(&t.species)
    }
    let level = 7 + g.get(3);
    let make = |g: &mut Dice, s: &Species, l| {
        let mut p = Lead::new(g, t, s, l);
        let skill = *g.draw(&[14, 74, 97, 111, 133, 294, 339, 347, 349]);
        p.moves[3] = t.public[skill - 1].clone();
        p.pp[3] = u32::from(p.moves[3].pp);
        p.setup = true;
        p.smart_plan = true;
        p.smart_bench = true;
        p.shift = shift;
        p
    };
    let p = make(&mut g, s, level);
    let x = features(&p, t);
    let strength = player::checkpoint_strength(p.actor, &p.moves, &t.chart);
    let slow = p.actor.stats[3] < 13;
    let stay = forest(p, t, key ^ 0xabc11, budget, true);
    let mut w = Dice(key ^ 0xa1ee9f7);
    let mut s = w.draw(&t.species);
    while !s.eligible() || bst(s) < 470 {
        s = w.draw(&t.species)
    }
    let level = 8 + w.get(3);
    let capture = w.get(100);
    let risk = w.get(100);
    let alt = if capture < 55 {
        forest(make(&mut w, s, level), t, key ^ 0xabc11, budget, true)
    } else {
        stay
    };
    let scout = std::array::from_fn(|i| {
        if risk < [[6, 18], [25, 45]][i][usize::from(slow)] {
            ResultRow::default()
        } else if capture < [55, 30][i] {
            alt
        } else {
            stay
        }
    });
    Row {
        x,
        strength,
        stay,
        scout,
    }
}
fn value(r: ResultRow) -> f64 {
    if r.survived {
        1. + 0.15 * f64::from(r.med)
    } else {
        0.
    }
}
fn dot(x: X, w: X) -> f64 {
    x.into_iter().zip(w).map(|(a, b)| a * b).sum()
}
fn fit(rows: &[Row], i: usize) -> X {
    let mut a = [[0.; D]; D];
    let mut b = [0.; D];
    for r in rows {
        let y = value(r.scout[i]) - value(r.stay);
        for (j, row) in a.iter_mut().enumerate() {
            b[j] += r.x[j] * y;
            for (cell, x) in row.iter_mut().zip(r.x) {
                *cell += r.x[j] * x;
            }
        }
    }
    for (i, r) in a.iter_mut().enumerate() {
        if i != 0 {
            r[i] += 10.
        }
    }
    for j in 0..D {
        let v = a[j][j];
        assert!(v > 0.);
        for x in &mut a[j][j..] {
            *x /= v;
        }
        let pivot = a[j];
        b[j] /= v;
        for (h, row) in a.iter_mut().enumerate() {
            if h != j {
                let z = row[j];
                for (x, y) in row[j..].iter_mut().zip(&pivot[j..]) {
                    *x -= z * y;
                }
                b[h] -= z * b[j];
            }
        }
    }
    assert!(b.iter().all(|v| v.is_finite()));
    b
}
pub(in crate::school) mod crossing;
type Sample = fn(&Tables, u64, usize, bool) -> Row;
fn collect(t: &Tables, n: u64, budget: usize, start: u64, shift: bool, row: Sample) -> Vec<Row> {
    let workers = thread::available_parallelism()
        .map_or(1, |k| k.get())
        .min(128) as u64;
    let mut records = thread::scope(|scope| {
        let mut jobs = vec![];
        for k in 0..workers {
            jobs.push(scope.spawn(move || {
                (k..n)
                    .step_by(workers as usize)
                    .map(|j| (j, row(t, start + j, budget, shift)))
                    .collect::<Vec<_>>()
            }));
        }
        jobs.into_iter()
            .flat_map(|j| j.join().unwrap())
            .collect::<Vec<_>>()
    });
    assert_eq!(records.len() as u64, n);
    records.sort_unstable_by_key(|r| r.0);
    records.into_iter().map(|x| x.1).collect()
}
fn choose(r: &Row, w: [X; 2], j: usize) -> bool {
    match j {
        0 => r.strength < 20000,
        1 => r.strength < 45000,
        2 => dot(r.x, w[1]) > 0.,
        3 => dot(r.x, w[0]) + dot(r.x, w[1]) > 0.,
        4 => dot(r.x, w[1]) > 0.025,
        _ => unreachable!(),
    }
}
fn evaluate(name: &str, rows: &[Row], w: [X; 2], j: usize) -> f64 {
    let mut worst = f64::INFINITY;
    for i in 0..2 {
        let mut score = Score::default();
        let mut scouts = 0;
        let mut gain = 0.;
        for r in rows {
            let policy = |k| if choose(r, w, k) { r.scout[i] } else { r.stay };
            let q = policy(j);
            let old = policy(0);
            scouts += usize::from(choose(r, w, j));
            score.add(q, old);
            gain += value(q) - value(old);
        }
        worst = worst.min(gain);
        println!(
            "{name} rule={j} harsh={i} n={} scouts={scouts} first={} through={} with-potion={} wins-gained={} wins-lost={} value-delta={gain:.2}",
            rows.len(),
            score.first,
            score.wins,
            score.med,
            score.better,
            score.worse
        );
    }
    worst
}
pub(in crate::school) fn check(t: &Tables, n: u64, budget: usize, offset: u64) -> Result<()> {
    if !(192..=12288).contains(&budget) || offset.checked_add(2 * n).is_none() {
        return Err("bad holdout range".into());
    }
    let w = player::crossing::FIT;
    for shift in [false, true] {
        let rows = collect(
            t,
            n,
            budget,
            offset + u64::from(shift) * n,
            shift,
            crossing::linked,
        );
        for r in &rows {
            assert_eq!(player::crossing::value(r.x) > 0., choose(r, w, 3));
        }
        let name = if shift { "holdout-shift" } else { "holdout" };
        evaluate(name, &rows, w, 0);
        evaluate(name, &rows, w, 3);
        for i in 0..2 {
            let mut score = Score::default();
            for r in &rows {
                let policy = |yes| if yes { r.scout[i] } else { r.stay };
                score.add(policy(choose(r, w, 3)), policy(r.strength < 15120));
            }
            println!(
                "{name} harsh={i} vs matched 15120: gained={} lost={}",
                score.better, score.worse
            );
        }
    }
    Ok(())
}
pub(in crate::school) fn run(
    t: &Tables,
    n: u64,
    budget: usize,
    offset: u64,
    travel: bool,
) -> Result<()> {
    let collect =
        |t, n, b, s, shift| collect(t, n, b, s, shift, if travel { crossing::row } else { row });
    println!("explicit scouting simulation={travel}");
    if !(192..=12288).contains(&budget) || offset.checked_add(4 * n).is_none() {
        return Err("bad reflex range".into());
    }
    let train = collect(t, n, budget, offset, false);
    let w = [fit(&train, 0), fit(&train, 1)];
    println!("fit n={n} budget={budget} offset={offset} coefficients={w:?}");
    let dev = collect(t, n / 2, budget, offset + n, false);
    let mut chosen = 0;
    let mut best = f64::NEG_INFINITY;
    for j in 0..5 {
        let d = evaluate("dev", &dev, w, j);
        if d > best {
            best = d;
            chosen = j;
        }
    }
    println!("frozen rule={chosen}, worst dev improvement={best:.2}");
    let mut by_strength = dev.iter().map(|r| r.strength).collect::<Vec<_>>();
    by_strength.sort_unstable();
    let rate = dev.iter().filter(|r| choose(r, w, chosen)).count();
    let equal_rate = by_strength.get(rate).copied().unwrap_or(u64::MAX);
    println!("frozen matched-frequency control threshold={equal_rate}");
    for (name, start, shift) in [
        ("test", offset + 2 * n, false),
        ("shift", offset + 3 * n, true),
    ] {
        let test = collect(t, n, budget, start, shift);
        evaluate(name, &test, w, 0);
        evaluate(name, &test, w, chosen);
        for i in 0..2 {
            let mut s = Score::default();
            let mut scouts = 0;
            for r in &test {
                let policy = |yes| if yes { r.scout[i] } else { r.stay };
                scouts += usize::from(r.strength < equal_rate);
                s.add(
                    policy(choose(r, w, chosen)),
                    policy(r.strength < equal_rate),
                );
            }
            println!(
                "{name} matched-control harsh={i} control-scouts={scouts} learned-gains={} learned-losses={}",
                s.better, s.worse
            );
        }
    }
    Ok(())
}
