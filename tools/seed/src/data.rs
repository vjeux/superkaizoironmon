//! Reduced factual inputs. All identifiers are National Dex or Gen III IDs.
use crate::{evolution::Pools, moves::MovePool};
pub const N: usize = 386;
pub const SHEDINJA: usize = 292;
// Iteration order of ZX's sorted type map, not the game's type numbers.
pub const TYPES: [&str; 17] = [
    "NORMAL", "FIGHTING", "FLYING", "GRASS", "WATER", "FIRE", "ROCK", "GROUND", "PSYCHIC", "BUG",
    "DRAGON", "ELECTRIC", "GHOST", "POISON", "ICE", "STEEL", "DARK",
];
pub fn type_id(name: &str) -> usize {
    TYPES.iter().position(|&x| x == name).unwrap()
}
pub fn legendary(id: usize) -> bool {
    matches!(id,144..=146|150|151|243..=245|249..=251|377..=386)
}
#[derive(Default)]
pub struct Species {
    pub name: &'static str,
    pub bst: u16,
    pub types: [usize; 2],
    pub guaranteed: bool,
    pub evolutions: Vec<usize>,
    pub levels: Vec<u8>,
}
pub struct Data {
    pub dex: Vec<Species>,
    pub pools: Pools,
    pub moves: MovePool,
    pub abilities: Vec<&'static str>,
}
impl Data {
    pub fn load() -> Self {
        let mut dex = vec![Species::default()];
        for row in include_str!("species.txt").lines() {
            let [num, name, bst, types, guaranteed, evolutions, levels]: [&str; 7] = row
                .split_whitespace()
                .collect::<Vec<_>>()
                .try_into()
                .unwrap();
            assert_eq!(num.parse::<usize>().unwrap(), dex.len());
            let (a, b) = types.split_once('/').unwrap();
            dex.push(Species {
                name,
                bst: bst.parse().unwrap(),
                types: [type_id(a), type_id(b)],
                guaranteed: guaranteed == "1",
                evolutions: if evolutions == "-" {
                    Vec::new()
                } else {
                    evolutions.split(',').map(|s| s.parse().unwrap()).collect()
                },
                levels: levels.split(',').map(|s| s.parse().unwrap()).collect(),
            });
        }
        assert_eq!(dex.len(), N + 1);
        Self {
            pools: Pools::new(&dex),
            dex,
            moves: MovePool::load(),
            abilities: include_str!("abilities.txt").lines().collect(),
        }
    }
}
