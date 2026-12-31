use std::{collections::HashMap, fs};
fn data(s: &str) -> String {
    fs::read_to_string(format!(
        "{}/{s}.h",
        std::env::args().nth(1).expect("harvest FACT_ROOT")
    ))
    .unwrap()
}
fn mon(s: &str) -> String {
    data(&format!("src/data/pokemon/{s}"))
}
fn val<'a>(s: &'a str, k: &str) -> &'a str {
    s.split_once(&format!(".{k} = "))
        .unwrap_or_else(|| panic!("{k} {s}"))
        .1
        .split(',')
        .next()
        .unwrap()
}
fn entries<'a>(s: &'a str, p: &str) -> HashMap<&'a str, &'a str> {
    s.split(&format!("[{p}_"))
        .skip(1)
        .map(|b| b.split_once(']').unwrap())
        .collect()
}
fn labels(s: &str, p: &str, n: usize) -> Vec<String> {
    let mut v = vec![String::new(); n + 1];
    for l in data(&format!("include/constants/{s}")).lines() {
        if let Some(l) = l.strip_prefix(&format!("#define {p}_")) {
            let mut it = l.split_ascii_whitespace();
            let a = it.next().unwrap();
            if let Some(i) = it
                .next()
                .and_then(|i| i.parse::<usize>().ok())
                .filter(|&i| i <= n)
            {
                v[i] = a.into();
            }
        }
    }
    v
}
fn main() {
    let dex = data("include/constants/pokedex");
    let ids: Vec<_> = dex
        .lines()
        .filter_map(|l| l.trim().strip_prefix("NATIONAL_DEX_"))
        .map(|l| l.split(',').next().unwrap())
        .take(387)
        .collect();
    assert_eq!(ids[386], "DEOXYS");
    let info = mon("species_info");
    let info = entries(&info, "SPECIES");
    let evo = mon("evolution");
    let evo = entries(&evo, "SPECIES");
    let ptr = mon("level_up_learnset_pointers");
    let ptr = entries(&ptr, "SPECIES");
    let mut ls = mon("level_up_learnsets");
    while let Some((_, x)) = ls.split_once("#elif defined(LEAFGREEN)") {
        let s = x.split_once("#endif").unwrap().0.to_string();
        ls = ls.replace(&format!("#elif defined(LEAFGREEN){s}#endif"), "");
    }
    let mut male = 0;
    let mut ct = 0;
    let mut out = String::new();
    for (i, &name) in ids.iter().enumerate().skip(1) {
        let b = info[name];
        let bst: u32 = ["HP", "Attack", "Defense", "Speed", "SpAttack", "SpDefense"]
            .iter()
            .map(|s| val(b, &format!("base{s}")).parse::<u32>().unwrap())
            .sum();
        let ty = b
            .split_once(".types = {")
            .unwrap()
            .1
            .split_once('}')
            .unwrap()
            .0
            .replace("TYPE_", "")
            .replace(", ", "/");
        let guaranteed =
            val(b, "itemCommon") != "ITEM_NONE" && val(b, "itemCommon") == val(b, "itemRare");
        if guaranteed {
            println!("guaranteed {name}");
        }
        if i <= 251
            && !matches!(
                val(b, "genderRatio"),
                "MON_FEMALE" | "MON_GENDERLESS" | "PERCENT_FEMALE(100)"
            )
        {
            male += 1;
        }
        let ev: Vec<_> = evo
            .get(name)
            .unwrap_or(&"")
            .split("SPECIES_")
            .skip(1)
            .map(|s| {
                let dst = s.split('}').next().unwrap().trim();
                ids.iter()
                    .position(|&a| a == dst)
                    .unwrap_or_else(|| panic!("{dst}"))
                    .to_string()
            })
            .collect();
        ct += ev.len();
        let learning = ptr[name]
            .split_once("= ")
            .unwrap()
            .1
            .split(',')
            .next()
            .unwrap();
        let levels: Vec<_> = ls
            .split_once(&format!("{learning}[]"))
            .unwrap()
            .1
            .split_once("LEVEL_UP_END")
            .unwrap()
            .0
            .split("LEVEL_UP_MOVE(")
            .skip(1)
            .map(|s| s.split_once(',').unwrap().0.trim().parse::<u8>().unwrap())
            .collect();
        assert_eq!(levels[0], 1);
        assert!(levels.is_sorted());
        let mut levels = levels;
        while levels.iter().filter(|&&x| x == 1).count() < 4 {
            levels.insert(0, 1);
        }
        let levels = levels
            .iter()
            .map(|l| l.to_string())
            .collect::<Vec<_>>()
            .join(",");
        out += &format!(
            "{i} {name} {bst} {ty} {} {} {levels}\n",
            guaranteed as u8,
            if ev.is_empty() {
                "-".into()
            } else {
                ev.join(",")
            }
        );
    }
    println!("{ct} evos {male} males");
    fs::write("species.txt", out).unwrap();
    let moves = data("src/data/battle_moves");
    let moves = entries(&moves, "MOVE");
    let mut out = String::new();
    for (i, name) in labels("moves", "MOVE", 354).iter().enumerate().skip(1) {
        let b = moves[name.as_str()];
        out += &format!(
            "{i} {name} {} {} {} {}\n",
            val(b, "type").strip_prefix("TYPE_").unwrap(),
            val(b, "power"),
            val(b, "accuracy"),
            val(b, "pp")
        );
    }
    fs::write("moves.txt", out).unwrap();
    fs::write(
        "abilities.txt",
        labels("abilities", "ABILITY", 77).join("\n") + "\n",
    )
    .unwrap();
}
