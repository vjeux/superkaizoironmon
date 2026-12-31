use super::*;
#[test]
fn inputs() {
    let d = Data::load();
    assert_eq!(d.dex.iter().map(|p| p.evolutions.len()).sum::<usize>(), 184);
    assert_eq!(d.dex.iter().filter(|p| p.guaranteed).count(), 10);
    assert_eq!(d.abilities.len(), 78);
    assert_eq!(d.moves.info.len(), 355);
    for s in &d.dex[1..] {
        assert!(s.levels.is_sorted());
        assert_eq!(&s.levels[..4], &[1; 4]);
        assert!(s.evolutions.len() <= 5);
    }
}
// Captured with the independent v4.6.0 Java source harness in validation/.
#[test]
fn oracle() {
    let d = Data::load();
    for (seed, pc, held, picks, stats, abilities, calls, set) in [
        (
            0,
            70,
            45,
            [336, 133, 56],
            [44, 57, 62, 49, 33, 59],
            [20, 0],
            [2, 879, 1448, 3775, 4896, 4899],
            vec![186, 91, 327, 305, 25, 4, 304, 82, 174, 334, 75, 43, 331],
        ),
        (
            83462,
            199,
            294,
            [70, 248, 130],
            [108, 18, 90, 156, 73, 94],
            [77, 0],
            [2, 880, 1449, 3770, 4895, 4898],
            vec![110, 281, 323, 94, 263, 158, 132, 150, 256, 274, 320, 111],
        ),
        (
            266107,
            75,
            36,
            [244, 29, 6],
            [127, 19, 85, 123, 59, 122],
            [14, 0],
            [5, 914, 1483, 3798, 4909, 4912],
            vec![
                200, 345, 87, 281, 126, 36, 130, 282, 331, 103, 173, 283, 134, 108,
            ],
        ),
        (
            625680,
            43,
            218,
            [85, 227, 134],
            [96, 11, 79, 129, 78, 133],
            [46, 0],
            [5, 916, 1485, 3800, 4894, 4897],
            vec![77, 323, 282, 8, 29, 264, 10, 213, 157, 66, 261, 185],
        ),
        (
            911585,
            8,
            184,
            [66, 289, 125],
            [126, 17, 55, 119, 53, 119],
            [7, 2],
            [2, 955, 1524, 3857, 4981, 4984],
            vec![85, 93, 221, 185, 304, 197, 248, 253, 111, 107],
        ),
    ] {
        let roll = Roll::generate(&d, seed).unwrap();
        assert_eq!((roll.pc, roll.held), (pc, held));
        assert_eq!(roll.picks, picks);
        assert_eq!(roll.middle(), picks[2]);
        assert_eq!(roll.stats[roll.middle()], stats);
        assert_eq!(roll.abilities[roll.middle()], abilities);
        assert_eq!(roll.checkpoints, calls);
        assert_eq!(roll.learnset(&d), set);
        if seed == 266107 {
            assert_eq!(roll.l5(&d, &set), [345, 87, 281, 126]);
        }
    }
}
#[test]
fn search_range_and_ranking() {
    let d = Data::load();
    let (rows, failed) = search(&d, 266100, 266110, 2);
    assert_eq!(failed, 0);
    assert_eq!(rows[0], (-1163, 266107));
    assert!(rows.is_sorted());
    assert!(rows.len() <= 2);
    assert!(rows.iter().all(|(_, seed)| (266100..266110).contains(seed)));
}
