//! Compile curated event selections from public map metadata, not map graphics or tile data.
use std::{collections::BTreeMap, env, fs, path::Path};
fn val<'a>(s: &'a str, k: &str) -> &'a str {
    s.split_once(&format!("\"{k}\": "))
        .map(|(_, t)| {
            t.split([',', '\n', '}'])
                .next()
                .unwrap()
                .trim()
                .trim_matches('"')
        })
        .unwrap_or("")
}
fn records<'a>(s: &'a str, k: &str) -> Vec<&'a str> {
    let Some((_, rest)) = s.split_once(&format!("\"{k}\": [")) else {
        return vec![];
    };
    rest.split(']')
        .next()
        .unwrap()
        .split('{')
        .skip(1)
        .map(|t| t.split('}').next().unwrap())
        .collect()
}
fn names<'a>(s: &'a str, k: &str) -> Vec<&'a str> {
    s.split_once(&format!("\"{k}\": ["))
        .unwrap()
        .1
        .split(']')
        .next()
        .unwrap()
        .split(',')
        .map(|x| x.trim().trim_matches('"'))
        .collect()
}
struct Map {
    name: String,
    id: String,
    w: i32,
    h: i32,
    json: String,
}
fn label(t: &str) -> &str {
    let sc = val(t, "script");
    if sc == "0" || sc.is_empty() {
        val(t, "graphics_id").trim_start_matches("OBJ_EVENT_GFX_")
    } else {
        sc.split("EventScript_").last().unwrap()
    }
}
const SECTIONS: [(&str, &str); 5] = [
    ("w", "warp_events"),
    ("o", "object_events"),
    ("c", "coord_events"),
    ("b", "bg_events"),
    ("e", "connections"),
];
fn coord(t: &str, k: &str) -> i32 {
    val(t, k).parse().unwrap()
}
fn main() {
    let args: Vec<_> = env::args().collect();
    let root = Path::new(&args[1]);
    let groups = fs::read_to_string(root.join("groups.json")).unwrap();
    let layouts = fs::read_to_string(root.join("layouts.json")).unwrap();
    let dims = records(&layouts, "layouts")
        .into_iter()
        .filter(|t| !val(t, "width").is_empty())
        .map(|t| (val(t, "id"), (coord(t, "width"), coord(t, "height"))))
        .collect::<BTreeMap<_, _>>();
    let mut maps = BTreeMap::new();
    let mut ids = BTreeMap::new();
    for (g, group) in names(&groups, "group_order").into_iter().enumerate() {
        for (n, name) in names(&groups, group).into_iter().enumerate() {
            let Ok(json) = fs::read_to_string(root.join(format!("wayfacts/{name}.json"))) else {
                continue;
            };
            let (w, h) = dims[val(&json, "layout")];
            let id = format!("{g}.{n}");
            ids.insert(val(&json, "id").to_string(), id.clone());
            maps.insert(
                id.clone(),
                Map {
                    name: name.to_string(),
                    id,
                    w,
                    h,
                    json,
                },
            );
        }
    }
    if args[2] == "manifest" {
        let text = maps
            .values()
            .map(|m| format!("{}\t{}\n", m.id, m.name))
            .collect::<String>();
        fs::write(&args[3], text).unwrap();
        return;
    }
    let manifest = fs::read_to_string("maps.tsv").expect("run in the waypoint directory");
    for row in manifest.lines() {
        let (id, name) = row.split_once('\t').unwrap();
        assert_eq!(
            maps.get(id)
                .unwrap_or_else(|| panic!("missing {name}"))
                .name,
            name
        );
    }
    assert_eq!(
        maps.len(),
        manifest.lines().count(),
        "use only the maps listed in maps.tsv"
    );
    let short = |x: &str| {
        ids.get(x)
            .cloned()
            .unwrap_or_else(|| x.trim_start_matches("MAP_").to_string())
    };
    if args[2] == "list" {
        for m in maps.values() {
            if args.len() > 3
                && !args[3..]
                    .iter()
                    .any(|q| m.name.starts_with(q) || m.id == *q)
            {
                continue;
            }
            println!("{} {} {}x{}", m.id, m.name, m.w, m.h);
            for (tag, key) in SECTIONS {
                let mut line = String::new();
                for (i, t) in records(&m.json, key).iter().enumerate() {
                    let desc = match tag {
                        "w" => format!("{}:{}", short(val(t, "dest_map")), val(t, "dest_warp_id")),
                        "e" => format!(
                            "{}{}:{}",
                            val(t, "direction"),
                            val(t, "offset"),
                            short(val(t, "map"))
                        ),
                        _ => label(t).into(),
                    };
                    if tag == "e" {
                        line += &format!(" {tag}{i}={desc}");
                    } else {
                        line += &format!(" {tag}{i}@{},{}={desc}", val(t, "x"), val(t, "y"));
                    }
                }
                if !line.is_empty() {
                    println!("{line}");
                }
            }
        }
        return;
    }
    if args[2] == "catalog" {
        let mut out = String::from("stage\tmap\tx\ty\taction\tnotes\n");
        for m in maps.values() {
            for (i, t) in records(&m.json, "object_events").iter().enumerate() {
                let trainer = val(t, "trainer_type");
                let gfx = val(t, "graphics_id");
                let kind = if trainer != "" && trainer != "TRAINER_TYPE_NONE" {
                    "xp"
                } else if gfx == "OBJ_EVENT_GFX_CUT_TREE" {
                    "cut"
                } else if label(t) == "Nurse" {
                    "nurse"
                } else {
                    continue;
                };
                let x = coord(t, "x");
                let y = coord(t, "y");
                if x < 0 || y < 0 || x >= m.w || y >= m.h {
                    continue;
                }
                out += &format!(
                    "catalog\t{}\t{x}\t{y}\t{kind}\t{} {} local={} {} sight={} {}\n",
                    m.id,
                    m.name,
                    label(t),
                    i + 1,
                    trainer,
                    val(t, "trainer_sight_or_berry_tree_id"),
                    val(t, "movement_type").trim_start_matches("MOVEMENT_TYPE_")
                );
            }
        }
        fs::write(&args[3], out).unwrap();
        return;
    }
    let plan = args[2]
        .split(',')
        .map(|name| fs::read_to_string(name).unwrap())
        .collect::<Vec<_>>()
        .join("\n");
    let mut out = String::from("stage\tmap\tx\ty\taction\tnotes\n");
    let mut stage = "";
    let mut count = 0;
    for l in plan
        .lines()
        .map(str::trim)
        .filter(|s| !s.is_empty() && !s.starts_with('#'))
    {
        if let Some(s) = l.strip_prefix('>') {
            stage = s;
            continue;
        }
        let mut fields = l.splitn(4, ' ');
        let id = fields.next().unwrap();
        let event = fields.next().unwrap();
        let action = fields.next().unwrap();
        let note = fields.next().unwrap_or("");
        let m = maps.get(id).unwrap_or_else(|| panic!("missing {id}"));
        let tag = &event[..1];
        let (x, y, description) = if tag == "@" {
            let (x, y) = event[1..].split_once(',').unwrap();
            (x.parse().unwrap(), y.parse().unwrap(), String::new())
        } else {
            let key = SECTIONS.iter().find(|(a, _)| *a == tag).unwrap().1;
            let i: usize = event[1..].parse().unwrap();
            let t = records(&m.json, key)[i];
            if tag == "e" {
                let dir = val(t, "direction");
                let dest = short(val(t, "map"));
                let target = &maps[&dest];
                let offset = coord(t, "offset");
                let h = matches!(dir, "left" | "right");
                let end = if h {
                    m.h.min(offset + target.h)
                } else {
                    m.w.min(offset + target.w)
                };
                let start = 0.max(offset);
                assert!(start < end);
                let mid = (start + end - 1) / 2;
                let (x, y) = match dir {
                    "up" => (mid, 0),
                    "down" => (mid, m.h - 1),
                    "left" => (0, mid),
                    "right" => (m.w - 1, mid),
                    _ => panic!(),
                };
                (
                    x,
                    y,
                    format!(
                        "{dir} -> {dest} {} axis={start}..{} offset={offset}",
                        target.name,
                        end - 1
                    ),
                )
            } else {
                let desc = if tag == "w" {
                    let dest = short(val(t, "dest_map"));
                    let wid = val(t, "dest_warp_id");
                    if let Some(target) = maps.get(&dest) {
                        if let Ok(n) = wid.parse::<usize>() {
                            let warp = records(&target.json, "warp_events")[n];
                            format!(
                                "-> {dest} {} warp={wid} at {},{}",
                                target.name,
                                val(warp, "x"),
                                val(warp, "y")
                            )
                        } else {
                            format!("-> {dest} warp={wid}")
                        }
                    } else {
                        format!("-> {dest} warp={wid}")
                    }
                } else {
                    let flag = val(t, "flag");
                    let var = val(t, "var");
                    let mut text = label(t).to_owned();
                    if tag == "o" {
                        text += &format!(" local={}", i + 1);
                    }
                    if !flag.is_empty() && flag != "0" {
                        text += &format!(" hide={flag}");
                    }
                    if !var.is_empty() && var != "0" {
                        text += &format!(" {var}={}", val(t, "var_value"));
                    }
                    text
                };
                (coord(t, "x"), coord(t, "y"), desc)
            }
        };
        assert!(
            !stage.is_empty() && x >= 0 && y >= 0 && x < m.w && y < m.h,
            "{l}"
        );
        let line = format!(
            "{stage}\t{id}\t{x}\t{y}\t{action}\t{} {event} {description} {note}",
            m.name
        );
        assert_eq!(line.split('\t').count(), 6);
        out.push_str(line.trim_end());
        out.push('\n');
        count += 1;
    }
    let rows: Vec<_> = out
        .lines()
        .skip(1)
        .map(|row| row.split('\t').collect::<Vec<_>>())
        .collect();
    let mut links = 0;
    for pair in rows.windows(2) {
        let a = &pair[0];
        let b = &pair[1];
        let dest = match a[4] {
            "warp" | "edge" | "surf" => a[5]
                .split_once("-> ")
                .unwrap()
                .1
                .split_whitespace()
                .next()
                .unwrap(),
            "retire" => "11.0",
            "fly" => match a[1] {
                "3.7" => "3.0",
                "3.8" => "3.1",
                _ => panic!(),
            },
            _ => match (a[1], a[4]) {
                ("3.0", "walk") => "4.3",
                ("1.94", "interact") => "8.2",
                ("1.79", "auto") => "1.80",
                _ => a[1],
            },
        };
        if dest != "DYNAMIC" {
            assert_eq!(dest, b[1], "bad transition {a:?} -> {b:?}");
        }
        if a[1] != b[1] {
            links += 1;
        }
    }
    fs::write(&args[3], out).unwrap();
    println!("{count} rows, {links} map transitions");
}
