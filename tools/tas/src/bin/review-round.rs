//! Frozen-policy, serial, forward-only play. A completed game must have a
//! validated reflection and matching independent replays before another draw.
//! No seed selection. An exception, new milestone or unclassified result ends
//! the round for external review, never causing a replacement draw.
#[path = "coach-log/audit.rs"]
mod audit;
#[path = "review-round/decision.rs"]
mod decision;
#[path = "coach-log/reflect.rs"]
mod reflect;
use std::{
    env, fs,
    io::{Read, Write},
    os::unix::net::{UnixListener, UnixStream},
    path::{Path, PathBuf},
    process::Command,
    time::Instant,
};
type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;
fn exe(x: &str) -> Result<PathBuf> {
    Ok(env::current_exe()?.with_file_name(x))
}
fn run(bin: &str, args: &[&str], alert: &Path) -> Result<()> {
    let out = Command::new(exe(bin)?)
        .args(args)
        .env("SKIM_PROMPT_ALERT", alert)
        .output()?;
    if !out.status.success() {
        return Err(format!(
            "{bin} failed: {}. Inspect original run; do not redraw.",
            String::from_utf8_lossy(&out.stderr)
        )
        .into());
    }
    Ok(())
}
fn classify(end: &str) -> Result<usize> {
    let (receipt, status) = end.trim_end().split_once(" status=").ok_or("bad result")?;
    let wins = receipt
        .split_once(" wins=")
        .ok_or("missing victories")?
        .1
        .parse()?;
    if ![
        "lead fainted",
        "lead fainted during pivot",
        "lead fainted in field or wild encounter",
        "lead fainted during capture",
        "lead fainted while catching",
    ]
    .iter()
    .any(|e| status == *e || status.ends_with(&format!(": {e}")))
    {
        return Err(
            format!("unclassified terminal or possible win: {end}; stop for inspection").into(),
        );
    }
    Ok(wins)
}
fn dry(repo: &str, from: usize, to: usize) -> Result<()> {
    let mut decisions = 0;
    let mut matched = 0;
    let root = Path::new(repo).join("routes/blind");
    for n in from..=to {
        let log = fs::read_to_string(root.join(format!("coach-{n:02}.txt")))?;
        let r = decision::review(&log).map_err(|e| format!("game {n}: {e}"))?;
        decisions += reflect::validate(&log, &r.rows)?;
        matched += 1;
    }
    println!(
        "dry audit only: {matched} terminal journals, {decisions} decisions; complete, legal, ordered. No games run or changed."
    );
    Ok(())
}
// Eight wins used to be the high-water mark. Don't stop merely for reaching
// Brock again: the only ordinary eight-win case we can safely pass is a
// classified faint with both the camper and Brock recorded, no victory over
// Brock and no later trainer. With a skipped rival, eight wins could already
// include the badge. Unclear progress is still a checkpoint, never a redraw.
fn checkpoint(wins: usize, denied: usize, journal: &str) -> bool {
    if denied != 0 || wins > 8 {
        return true;
    }
    if wins < 8 {
        return false;
    }
    let mut camper = false;
    let mut brock = false;
    for l in journal.lines() {
        if l.starts_with("battle trainer wins=7 map=6002 ") {
            camper = true;
        }
        if l.starts_with("battle trainer wins=8 map=6002 ") && camper {
            brock = true;
        }
        if brock
            && (l == "Trainer defeated."
                || l.starts_with("battle trainer ")
                    && !l.starts_with("battle trainer wins=8 map=6002 "))
        {
            return true;
        }
    }
    !brock
}
#[test]
fn ordinary_brock_faint_is_not_a_new_milestone() {
    let fight = "battle trainer wins=7 map=6002 | A\nTrainer defeated.\nbattle trainer wins=8 map=6002 | A\n";
    assert!(!checkpoint(8, 0, fight));
    assert!(checkpoint(
        8,
        0,
        "battle trainer wins=7 map=6002 | A\nTrainer defeated.\n"
    ));
    assert!(checkpoint(8, 0, &format!("{fight}Trainer defeated.\n")));
    assert!(checkpoint(8, 1, fight));
    assert!(checkpoint(9, 0, fight));
    assert!(!checkpoint(
        8,
        0,
        include_str!("../../../../routes/blind/coach-186.txt")
    ));
}
fn play(repo: &str, zx: &str, core: &str, start: usize, count: usize, path: &Path) -> Result<()> {
    if !(1..=480).contains(&count) || start < 36 || start.checked_add(count).is_none() {
        return Err("need 1..480 games starting after game 35".into());
    }
    let root = Path::new(repo).join("routes/blind");
    let ledger = root.join("coached.tsv");
    if start != fs::read_to_string(&ledger)?.lines().count() + 1 {
        return Err("not the next round".into());
    }
    let mut report = fs::File::create_new(root.join(format!("round-{start:04}.tsv")))?;
    writeln!(
        report,
        "game\twins\tdecisions\tbattle\tfirst_forest\tsecond_forest\tpewter\tclose\tno_clear\tunscored_alt\theal_risk\titems\trejected\tescape_failures\tfirst_risk\tlast_enemy_move\tframes"
    )?;
    let frozen = ["skim", "blind-deal", "one-game", "coach-log"]
        .map(|x| -> Result<_> { Ok((x, fs::read(exe(x)?)?)) })
        .into_iter()
        .collect::<Result<Vec<_>>>()?;
    let mut totals = [0usize; 10];
    let begin = Instant::now();
    for n in start..start + count {
        for (bin, bytes) in &frozen {
            if fs::read(exe(bin)?)? != *bytes {
                return Err("engine changed during round; no new draw".into());
            }
        }
        let d = PathBuf::from(format!("coached{n:02}"));
        let num = n.to_string();
        let name = d.to_str().unwrap();
        if d.exists() || d.with_extension("tsv").exists() {
            return Err("game already started; do not replace".into());
        }
        run("one-game", &["play", repo, zx, core, &num], path)?;
        let end = fs::read_to_string(d.join("000001.result"))?;
        let wins = classify(&end).map_err(|e| format!("game {n}: {e}"))?;
        let export = d.join("review-input.txt");
        run("coach-log", &[name, export.to_str().unwrap()], path)?;
        let public = fs::read_to_string(export)?;
        let r = decision::review(&public).map_err(|e| format!("game {n}: {e}"))?;
        let choices = reflect::validate(&public, &r.rows)?;
        let journal = fs::read_to_string(d.join("decisions.txt"))?;
        let a = audit::audit(&journal);
        if a.denied > 0 || r.gym {
            println!("game {n}: {}", a.report());
        }
        if choices != a.choices || choices != r.choices {
            return Err("review coverage mismatch".into());
        }
        if journal
            .lines()
            .filter(|l| l.starts_with("Alternative: "))
            .count()
            != choices
        {
            return Err(format!("game {n}: manual intervention. Run worksheet and review before signing; no further draw.").into());
        }
        let frames = end
            .strip_prefix("frames=")
            .and_then(|l| l.split_whitespace().next())
            .ok_or("no frames")?
            .parse::<usize>()?;
        let key = |s: &str| {
            s.bytes()
                .all(|c| c.is_ascii_uppercase() || c.is_ascii_digit() || b" -.'".contains(&c))
        };
        let last = a
            .last_reply
            .as_deref()
            .filter(|v| key(v) && v.len() <= 18)
            .unwrap_or("-");
        let prefix = if r.gym {
            "Pewter"
        } else if r.first_forest {
            "Forest"
        } else if wins > 0 {
            "travel"
        } else {
            "lab"
        };
        let risk = r
            .first_risk
            .map_or_else(|| "-".to_owned(), |v| v.to_string());
        let heading = format!("{prefix} loss — Rust review.");
        let evidence = format!(
            "{wins} trainer wins, {choices} decisions, {} own and {} opposing move announcements. Last opposing move: {last}. Escape failures: {}. Rejected: {}.",
            a.our_actions, a.foe_actions, a.escape_failures, a.denied
        );
        let focus = if a.denied != 0 {
            "Inspect UI rejection before resuming"
        } else if a.our_actions == 0 {
            "Check priority and action denial; do not infer attack damage"
        } else if r.heal > 0 {
            "Compare spending medicine against repeat pressure"
        } else if r.zero > 0 {
            "Revisit weak lines and missing mechanics, not the cartridge"
        } else if a.escape_failures > 0 {
            "Assess escape and travel cost"
        } else {
            "Compare alternate actions across the round"
        };
        let lesson = format!(
            "{focus}. Close: {}; zero sampled clears: {}; alternatives without scores: {}; first flagged choice: {risk}. Policy held fixed.",
            r.close, r.zero, r.unscored
        );
        let check = format!(
            "Rust audit: {choices} commitments validated; native and stock replay checks matched through {frames} frames."
        );
        let mut f = fs::File::create_new(root.join(format!("what-if-{n:02}.tsv")))?;
        f.write_all(r.rows.as_bytes())?;
        f.sync_all()?;
        run(
            "one-game",
            &["sign", repo, &num, &heading, &evidence, &lesson, &check],
            path,
        )?;
        if fs::read_to_string(&ledger)?.lines().count() != n {
            return Err("filing mismatch".into());
        }
        writeln!(
            report,
            "{n}\t{wins}\t{choices}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{risk}\t{last}\t{frames}",
            r.battle,
            r.first_forest,
            r.second_forest,
            r.gym,
            r.close,
            r.zero,
            r.unscored,
            r.heal,
            r.spend,
            a.denied,
            a.escape_failures
        )?;
        report.sync_all()?;
        for (x, y) in totals.iter_mut().zip([
            1,
            usize::from(wins > 0),
            usize::from(r.second_forest),
            usize::from(r.gym),
            usize::from(wins >= 9),
            r.choices,
            r.close,
            r.zero,
            usize::from(a.our_actions == 0),
            r.heal,
        ]) {
            *x += y;
        }
        println!(
            "through {n} elapsed={:.1}s games={} lab-wins={} reached-second={} pewter={} badge-candidates={} choices={} close={} zero-clear={} no-use={} heal-risk={}",
            begin.elapsed().as_secs_f32(),
            totals[0],
            totals[1],
            totals[2],
            totals[3],
            totals[4],
            totals[5],
            totals[6],
            totals[7],
            totals[8],
            totals[9]
        );
        if checkpoint(wins, a.denied, &journal) {
            println!(
                "Review checkpoint at game {n}: wins={wins}, rejected={}, no further draw.",
                a.denied
            );
            break;
        }
    }
    Ok(())
}
#[path = "../eleven_trial.rs"]
mod eleven_trial;
#[path = "review-round/extension.rs"]
mod extension;
#[path = "../forest_trial.rs"]
mod forest_trial;
#[path = "review-round/strategy.rs"]
mod strategy;
#[path = "review-round/wave.rs"]
mod wave;
fn bank_ids_digest(ids: &str) -> Result<String> {
    use std::process::Stdio;
    let mut child = Command::new("sha256sum")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()?;
    child
        .stdin
        .take()
        .ok_or("digest pipe")?
        .write_all(ids.as_bytes())?;
    let o = child.wait_with_output()?;
    if !o.status.success() {
        return Err("digest failed".into());
    }
    Ok(String::from_utf8(o.stdout)?
        .split_whitespace()
        .next()
        .ok_or("no hash")?
        .to_owned())
}
fn main() -> Result<()> {
    let args = env::args().skip(1).collect::<Vec<_>>();
    match args.as_slice(){
    [mode] if mode=="rebuild-fragment-318738"=>wave::interruption::rebuild_fragment(),
    [mode,file] if mode=="bank-inventory-311299"=>wave::interruption::inventory(file),
    [mode,file,dest,root] if mode=="archive-bank-311299"=>wave::archive_banked_trial(file,dest,Path::new(root)),
    [mode,file,dest,root] if mode=="archive-loss-262147"=>wave::archive_interrupted_trial(file,dest,Path::new(root)),
    [mode,num,dest] if mode=="extension"=>extension::export(num.parse()?,dest),
    [mode,root] if mode=="runner-depth"=>strategy::runner_depth(Path::new(root)),
    [mode,root,dest] if mode=="rival-bank"=>strategy::frontier::rival_bank(Path::new(root),Path::new(dest)),
    [mode,root,dest] if mode=="frontier"=>strategy::frontier::run(Path::new(root),Path::new(dest)),
    [mode,root] if mode=="forest-cap"=>{print!("{}",strategy::design::cap(Path::new(root))?);Ok(())},
    [mode,root] if mode=="forest-design"=>{print!("{}",strategy::design::run(Path::new(root))?);Ok(())},
    [mode,root,last] if mode=="strategy"=>{print!("{}",strategy::compare(Path::new(root),last.parse()?,None)?);Ok(())},
    [mode,file,digest,first,parts,dest] if mode=="collect"=>wave::collect(file,digest,first.parse()?,parts.parse()?,dest,None),
    [mode,file,digest,first,parts,dest,root] if mode=="collect"=>wave::collect(file,digest,first.parse()?,parts.parse()?,dest,Some(Path::new(root))),
    [mode,zx,native,file,digest,first,part,parts,workers,alert] if mode=="wave"=>wave::run(zx,native,file,digest,first.parse()?,part.parse()?,parts.parse()?,workers.parse()?,alert),
    [mode,repo,num] if mode=="worksheet"=>{
        let n=num.parse::<usize>()?;let name=format!("coached{n:02}");let d=Path::new(&name);
        let terminal=fs::read_to_string(d.join("000001.result"))?;
        let check=fs::read(d.join("reference.check"))?;
        if check.is_empty()||check!=fs::read(d.join("native.check"))?||!fs::read_to_string(d.join("decisions.txt"))?.ends_with(&format!("ended: {terminal}\n")){return Err("unverified exception".into());}
        let export=d.join("review-input.txt");
        if !export.exists(){run("coach-log",&[&name,export.to_str().unwrap()],Path::new(""))?;}
        let public=fs::read_to_string(export)?;
        let mut r=decision::review(&public)?;
        if n==120 {
            use std::fmt::Write as _;
            // Prefix 25..418 is a documented no-turn loop after a visible
            // Block. Keep every commitment, but don't invent 394 wild hits.
            let mut rows=String::new();
            for (i,line) in r.rows.lines().enumerate(){
                let index=i+1;
                if (25..=418).contains(&index){
                    if !line.starts_with(&format!("{index}\tflee\titem1\t")){return Err("wrong Block prefix".into());}
                    writeln!(rows,"{index}\tflee\titem1\tchange\tBlock was announced. At 19/36 a Hyper Potion could restore 17, but cannot break Block and exposes us to another attack. Run cannot advance a blocked turn.\tDo not reissue Run. Offer the reserved ball on the existing capture commitment; neither attack nor reset.")?;
                }else{writeln!(rows,"{line}")?;}
            }
            r.rows=rows;
        }
        let count=reflect::validate(&public,&r.rows)?;
        let mut f=fs::File::create_new(Path::new(repo).join(format!("routes/blind/what-if-{n:02}.tsv")))?;
        f.write_all(r.rows.as_bytes())?;f.sync_all()?;println!("{count} actions covered. Not signed. No game drawn.");Ok(())
    },
    [mode,repo,lo,hi] if mode=="calibrate"=>decision::calibrate::run(repo,lo.parse()?,hi.parse()?),
    [mode,repo,lo,hi] if mode=="dry"=>dry(repo,lo.parse()?,hi.parse()?),
    [mode,path] if mode=="listen" || mode=="listen-turn"=>{
        let l=UnixListener::bind(path)?;
        loop {
            let mut msg=String::new();
            l.accept()?.0.take(1024).read_to_string(&mut msg)?;
            // A completed guard stop has a permanent receipt. It must not
            // consume the listener needed for an actual unanswered turn.
            if mode=="listen-turn" && msg.starts_with("inspect game ") {continue;}
            fs::remove_file(path)?;println!("{msg}");return Ok(());
        }
    },
    [mode,repo,zx,fast,start,count,socket] if mode=="play"=>{
        let p=Path::new(socket).canonicalize()?;
        use std::os::unix::fs::FileTypeExt;
        if !p.metadata()?.file_type().is_socket(){return Err("start the exception listener first".into());}
        let result=play(repo,zx,fast,start.parse()?,count.parse()?,&p);
        if let Ok(mut s)=UnixStream::connect(&p){let _=writeln!(s,"round ended; use the round result");}result
    },_=>Err("review-round dry REPO FIRST LAST | calibrate REPO FIRST LAST | listen SOCKET | play REPO ZX CORE START COUNT(1..480) SOCKET | worksheet REPO N".into())}
}
#[test]
fn no_automatic_redraw_after_a_stop() {
    assert_eq!(
        classify("frames=777 wins=1 status=done: lead fainted").unwrap(),
        1
    );
    for s in [
        "no path",
        "Hall of Fame candidate, pending independent verification",
        "all starters banned",
        "timeout",
        "controller error",
    ] {
        assert!(classify(&format!("frames=1 wins=0 status={s}")).is_err());
    }
}
