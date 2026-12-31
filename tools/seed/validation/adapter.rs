// Construct a no-ROM test double with only three data adapters: super(random), a map getter, and a no-op setter.
fn adapter() {
    let mut b = vec![202, 254, 186, 190, 0, 0, 0, 49, 0, 17];
    let utf = |b: &mut Vec<u8>, s: &str| {
        b.push(1);
        b.extend((s.len() as u16).to_be_bytes());
        b.extend(s.as_bytes());
    };
    utf(&mut b, "Facts");
    b.extend([7, 0, 1]);
    utf(&mut b, "com/dabomstew/pkrandom/romhandlers/Gen3RomHandler");
    b.extend([7, 0, 3]);
    utf(&mut b, "<init>");
    utf(&mut b, "(Ljava/util/Random;)V");
    b.extend([12, 0, 5, 0, 6, 10, 0, 4, 0, 7]);
    utf(&mut b, "Code");
    utf(&mut b, "getMovesLearnt");
    utf(&mut b, "()Ljava/util/Map;");
    utf(&mut b, "setMovesLearnt");
    utf(&mut b, "(Ljava/util/Map;)V");
    utf(&mut b, "levels");
    utf(&mut b, "Ljava/util/Map;");
    b.extend([12, 0, 14, 0, 15]);
    b[9] = 18;
    b.extend([9, 0, 2, 0, 16]);
    b.extend([
        0, 33, 0, 2, 0, 4, 0, 0, 0, 1, 0, 1, 0, 14, 0, 15, 0, 0, 0, 3,
    ]);
    let mut member = |name: u8, code: &[u8]| {
        b.extend([
            0,
            1,
            0,
            name,
            0,
            name + 1,
            0,
            1,
            0,
            9,
            0,
            0,
            0,
            12 + code.len() as u8,
            0,
            2,
            0,
            2,
            0,
            0,
            0,
            code.len() as u8,
        ]);
        b.extend(code);
        b.extend([0, 0, 0, 0]);
    };
    member(5, &[42, 43, 183, 0, 8, 177]);
    member(10, &[42, 180, 0, 17, 176]);
    member(12, &[177]);
    b.extend([0, 0]);
    std::fs::write("Facts.class", b).unwrap();
}
fn feed(handler: P, target: P) -> Vec<P> {
    let levels = object("java/util/TreeMap", "()V", &[]);
    set(handler, "levels", "Ljava/util/Map;", levels);
    let mut selected = vec![];
    for line in include_str!("../src/species.txt").lines() {
        let v: Vec<_> = line.split_whitespace().collect();
        let i = v[0].parse::<usize>().unwrap();
        let key = object("java/lang/Integer", "(I)V", &[i]);
        let list = object("java/util/ArrayList", "()V", &[]);
        for level in v[6].split(',') {
            let p = object("@pokemon/MoveLearnt", "()V", &[]);
            set(p, "level", "I", level.parse().unwrap());
            add(list, p);
            if i == target {
                selected.push(p);
            }
        }
        method(
            levels,
            "put",
            "(Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;",
            &[key, list],
        );
    }
    let array = call!(172,P,i32=>355,P=>class("@pokemon/Move"),P=>0);
    check();
    for row in include_str!("../src/moves.txt").lines() {
        let v: Vec<_> = row.split_whitespace().collect();
        let id = v[0].parse::<usize>().unwrap();
        let o = object("@pokemon/Move", "()V", &[]);
        call!(174,(),P=>array,i32=>id as i32,P=>o);
        check();
        set(o, "number", "I", id);
        set(o, "power", "I", v[3].parse().unwrap());
        if v[2] != "MYSTERY" {
            set(
                o,
                "type",
                "L@pokemon/Type;",
                constant("@pokemon/Type", v[2]),
            );
        }
        let ht = match v[1] {
            "BARRAGE" | "BONE_RUSH" | "COMET_PUNCH" | "ARM_THRUST" | "BULLET_SEED"
            | "DOUBLE_SLAP" | "FURY_ATTACK" | "FURY_SWIPES" | "ICICLE_SPEAR" | "PIN_MISSILE"
            | "ROCK_BLAST" | "SPIKE_CANNON" => 3.,
            "BONEMERANG" | "DOUBLE_KICK" | "TWINEEDLE" => 2.,
            "TRIPLE_KICK" => 2.71,
            _ => 1.,
        };
        let cat = if v[3] == "0" {
            "STATUS"
        } else if matches!(
            v[2],
            "GRASS" | "FIRE" | "WATER" | "ICE" | "PSYCHIC" | "DARK" | "DRAGON" | "ELECTRIC"
        ) {
            "SPECIAL"
        } else {
            "PHYSICAL"
        };
        set(
            o,
            "category",
            "L@pokemon/MoveCategory;",
            constant("@pokemon/MoveCategory", cat),
        );
        for (n, d) in [("hitratio", v[4].parse::<f64>().unwrap()), ("hitCount", ht)] {
            let f = key(cls(o), 94, n, "D");
            call!(112,(),P=>o,P=>f,f64=>d);
            check();
        }
    }
    set(handler, "moves", "[L@pokemon/Move;", array);
    set(handler, "perfectAccuracy", "I", 0);
    selected
}
