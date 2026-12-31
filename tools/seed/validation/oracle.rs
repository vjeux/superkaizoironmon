//! Standalone development-only JNI comparison. See validation/README.md.
//! JNI calls use the standard JNIEnv table indices (Java 11 JNI specification).
//! The harness uses one thread, one VM and little-endian 64-bit jvalue slots.
//! Only use with trusted, locally compiled v4.6.0 classes in a scratch directory.
#![allow(non_snake_case)]
#[cfg(not(all(target_pointer_width = "64", target_endian = "little")))]
compile_error!("Oracle requires a 64-bit little-endian host");
use std::ffi::{c_char, CString};
type P = usize;
#[repr(C)]
struct OptionJ {
    string: *const c_char,
    extra: P,
}
#[repr(C)]
struct Args {
    version: i32,
    n: i32,
    opts: *mut OptionJ,
    ignore: u8,
}
extern "C" {
    fn JNI_CreateJavaVM(vm: *mut P, env: *mut P, init: *mut Args) -> i32;
}
static mut E: P = 0;
macro_rules! call { ($num:expr,$r:ty $(,$t:ty=>$a:expr)*)=>{{unsafe{let f:extern "C" fn(P,$($t),*)->$r=std::mem::transmute(*(*(E as *const *const usize)).add($num));f(E,$($a),*)}}} }
fn check() {
    if call!(15, P) != 0 {
        call!(16, ());
        panic!();
    }
}
fn c(s: &str) -> CString {
    CString::new(s.replace("@", "com/dabomstew/pkrandom/")).unwrap()
}
fn class(s: &str) -> P {
    let k = call!(6,P,*const c_char=>c(s).as_ptr());
    check();
    k
}
fn cls(o: P) -> P {
    call!(31,P,P=>o)
}
fn key(k: P, i: usize, n: &str, s: &str) -> P {
    let m = call!(i,P,P=>k,*const c_char=>c(n).as_ptr(),*const c_char=>c(s).as_ptr());
    check();
    m
}
fn object(k: &str, s: &str, a: &[P]) -> P {
    let k = class(k);
    let m = key(k, 33, "<init>", s);
    let o = call!(30,P,P=>k,P=>m,*const P=>a.as_ptr());
    check();
    o
}
fn method(o: P, n: &str, s: &str, a: &[P]) -> P {
    let m = key(cls(o), 33, n, s);
    let v = match s.chars().last().unwrap() {
        'V' => {
            call!(63,(),P=>o,P=>m,*const P=>a.as_ptr());
            0
        }
        'Z' => call!(39,u8,P=>o,P=>m,*const P=>a.as_ptr()) as usize,
        'I' => call!(51,i32,P=>o,P=>m,*const P=>a.as_ptr()) as usize,
        _ => call!(36,P,P=>o,P=>m,*const P=>a.as_ptr()),
    };
    check();
    v
}
fn static_m(k: &str, n: &str, s: &str, a: &[P]) -> P {
    let k = class(k);
    let m = key(k, 113, n, s);
    let v = match s.chars().last().unwrap() {
        'V' => {
            call!(143,(),P=>k,P=>m,*const P=>a.as_ptr());
            0
        }
        'I' => call!(131,i32,P=>k,P=>m,*const P=>a.as_ptr()) as usize,
        _ => call!(116,P,P=>k,P=>m,*const P=>a.as_ptr()),
    };
    check();
    v
}
fn set(o: P, n: &str, s: &str, v: P) {
    let f = key(cls(o), 94, n, s);
    if s == "I" {
        call!(109,(),P=>o,P=>f,i32=>v as i32)
    } else {
        call!(104,(),P=>o,P=>f,P=>v)
    };
    check();
}
fn field(o: P, n: &str, s: &str) -> P {
    let f = key(cls(o), 94, n, s);
    if s == "I" {
        call!(100,i32,P=>o,P=>f) as usize
    } else {
        call!(95,P,P=>o,P=>f)
    }
}
fn constant(k: &str, n: &str) -> P {
    let f = key(class(k), 144, n, &format!("L{k};"));
    call!(145,P,P=>class(k),P=>f)
}
fn add(l: P, v: P) {
    method(l, "add", "(Ljava/lang/Object;)Z", &[v]);
}
fn calls() -> P {
    static_m("@RandomSource", "callsSinceSeed", "()I", &[])
}
include!("adapter.rs");
fn main() {
    adapter();
    let mut vm = 0;
    let option = c("-Djava.class.path=.");
    let mut opt = OptionJ {
        string: option.as_ptr(),
        extra: 0,
    };
    let mut args = Args {
        version: 0x10008,
        n: 1,
        opts: &mut opt,
        ignore: 0,
    };
    assert_eq!(
        unsafe { JNI_CreateJavaVM(&mut vm, &raw mut E, &mut args) },
        0
    );
    let setting = call!(167,P,*const c_char=>c("WRIEEjIBAAQABwCRAAKeBhsECQEAFAACCQAuEgAAAAAABRi45ATkAYoICTIGBAIyHwUYEEZpcmUgUmVkIChVKSAxLjHjmp2iXnUrtQ==").as_ptr());
    let settings = static_m(
        "@Settings",
        "fromString",
        "(Ljava/lang/String;)L@Settings;",
        &[setting],
    );
    let normalized = method(settings, "toString", "()Ljava/lang/String;", &[]);
    let ptr = call!(169,*const c_char,P=>normalized,P=>0);
    check();
    println!(
        "Normalized: 321{}",
        unsafe { std::ffi::CStr::from_ptr(ptr) }.to_str().unwrap()
    );
    call!(170,(),P=>normalized,*const c_char=>ptr);
    for arg in std::env::args().skip(1) {
        let seed = arg.parse::<usize>().unwrap();
        let random = static_m("@RandomSource", "instance", "()Ljava/util/Random;", &[]);
        let handler = object("Facts", "(Ljava/util/Random;)V", &[random]);
        let items = static_m(
            "@constants/Gen3Constants",
            "getNonBadItems",
            "(I)L@pokemon/ItemList;",
            &[3],
        );
        let one = call!(179,P,i32=>1);
        let egg = [197i32];
        call!(211,(),P=>one,i32=>0,i32=>1,*const i32=>egg.as_ptr());
        method(items, "banSingles", "([I)V", &[one]);
        set(handler, "nonBadItems", "L@pokemon/ItemList;", items);
        let l = object("java/util/ArrayList", "()V", &[]);
        add(l, 0);
        let mut pk = vec![0];
        let mut evos = vec![];
        for row in include_str!("../src/species.txt").lines() {
            let v: Vec<_> = row.split_whitespace().collect();
            let p = object("@pokemon/Pokemon", "()V", &[]);
            let id = pk.len();
            pk.push(p);
            add(l, p);
            set(p, "number", "I", id);
            set(p, "hp", "I", 1);
            set(p, "attack", "I", v[2].parse::<usize>().unwrap() - 1);
            set(p, "guaranteedHeldItem", "I", v[4].parse().unwrap());
            set(p, "darkGrassHeldItem", "I", usize::MAX);
            if id == 292 {
                set(p, "ability1", "I", 25);
            }
            let (a, b) = v[3].split_once('/').unwrap();
            set(
                p,
                "primaryType",
                "L@pokemon/Type;",
                constant("@pokemon/Type", a),
            );
            if a != b {
                set(
                    p,
                    "secondaryType",
                    "L@pokemon/Type;",
                    constant("@pokemon/Type", b),
                );
            }
            if v[5] != "-" {
                for dst in v[5].split(',') {
                    evos.push((id, dst.parse::<usize>().unwrap()));
                }
            }
        }
        for (a, b) in evos {
            let e = object(
                "@pokemon/Evolution",
                "(L@pokemon/Pokemon;L@pokemon/Pokemon;ZL@pokemon/EvolutionType;I)V",
                &[
                    pk[a],
                    pk[b],
                    1,
                    constant("@pokemon/EvolutionType", "LEVEL"),
                    0,
                ],
            );
            add(field(pk[a], "evolutionsFrom", "Ljava/util/List;"), e);
            add(field(pk[b], "evolutionsTo", "Ljava/util/List;"), e);
        }
        set(handler, "pokemonList", "Ljava/util/List;", l);
        static_m("@RandomSource", "seed", "(J)V", &[seed]);
        let step = |s: &str| {
            method(handler, s, "(L@Settings;)V", &[settings]);
        };
        step("setPokemonPool");
        let pc = method(items, "randomNonTM", "(Ljava/util/Random;)I", &[random]);
        method(random, "nextInt", "(I)I", &[221]);
        print!("{seed} PC={pc} draws: {}", calls());
        for s in [
            "standardizeEXPCurves",
            "randomizeWildHeldItems",
            "randomizeEvolutions",
            "randomizePokemonStats",
            "randomizeAbilities",
        ] {
            step(s);
            print!(" {}", calls());
        }
        let mut picks = Vec::new();
        while picks.len() < 3 {
            let p = method(handler, "randomPokemon", "()L@pokemon/Pokemon;", &[]);
            let i = field(p, "number", "I");
            if !picks.contains(&i) {
                picks.push(i);
            }
        }
        let p = pk[picks[2]];
        let vals = [
            "hp", "attack", "defense", "spatk", "spdef", "speed", "ability1", "ability2",
        ]
        .map(|n| field(p, n, "I"));
        println!(
            " {} {picks:?} {vals:?} held={}",
            calls(),
            method(items, "randomItem", "(Ljava/util/Random;)I", &[random])
        );
        let set = feed(handler, picks[2]);
        step("randomizeMovesLearnt");
        println!(
            "Moves: {:?}",
            set.iter()
                .map(|&o| field(o, "move", "I"))
                .collect::<Vec<_>>()
        );
    }
}
