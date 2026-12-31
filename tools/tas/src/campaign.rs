//! Battle windows, between actual opportunities to use a Center. The entries
//! are anticipated trainer IDs, NOT emulator inputs, delays, or future moves.
//! Replan after every send-out: trainer switch order and spotted NPCs vary.
pub const WINDOWS: &[&[usize]] = &[
    &[327],
    &[102, 103, 531, 532, 104],
    &[330],
    &[142, 414],
    &[105, 89, 116, 106, 90, 117, 107],
    &[108, 121, 91, 351, 170],
    &[333],
    &[110, 123, 92, 122, 144],
    &[356, 234, 150, 415],
    &[182, 93, 153, 183, 471, 95, 125, 355, 112, 152, 146],
    &[427],
    &[141, 220, 423, 416],
    &[154, 465, 115, 186],
    &[
        168, 166, 159, 165, 190, 192, 158, 189, 164, 476, 475, 474, 188,
    ],
    &[430],
    &[131, 171],
    &[132, 265, 160, 266, 402, 133, 267, 417],
    &[357, 363, 368, 366, 367, 348, 362, 358],
    &[441, 445, 446, 444, 447, 451, 453, 452, 369, 370, 371],
    &[225, 233, 468, 301, 313, 315],
    &[305, 306, 479, 274, 273, 198, 197],
    &[319, 321, 320, 318, 317],
    &[374, 337, 373, 378, 375, 433, 391, 349],
    &[282, 280, 281, 462, 283, 463, 464, 420],
    &[293, 292, 288, 295, 294, 289, 418],
    &[245, 246, 248, 247],
    &[335, 219],
    &[213, 177, 178, 214, 179, 215, 180, 419],
    &[322, 400, 296, 297, 323, 392, 401, 324, 350],
    &[436],
    &[406, 396, 325, 394, 403],
    &[410, 411, 412, 413, 439],
];
pub fn after(id: usize) -> &'static [usize] {
    for &w in WINDOWS {
        if let Some(i) = w.iter().position(|&x| x == id) {
            return &w[i + 1..];
        }
    }
    &[]
}
#[test]
fn boundaries() {
    let mut seen = std::collections::HashSet::new();
    for w in WINDOWS {
        for &id in *w {
            assert!(seen.insert(id))
        }
    }
    assert_eq!(after(356), &[234, 150, 415]);
    assert!(after(415).is_empty());
    assert_eq!(after(410), &[411, 412, 413, 439]);
}
