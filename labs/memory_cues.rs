fn recall(history: &[(u8, u8)], cue: u8, episodic: bool) -> Option<(usize, u8)> {
    history.iter().enumerate().rev().find_map(|(i, &(tags, value))| {
        if tags & cue == cue {
            Some((if episodic { i + 1 } else { 0 }, value))
        } else {
            None
        }
    })
}

fn oracle(history: &[(u8, u8)], cue: u8, episodic: bool) -> Option<(usize, u8)> {
    let mut best = None;
    for (i, &(tags, value)) in history.iter().enumerate() {
        let required: Vec<_> = (0..2).filter(|b| (cue >> b) % 2 == 1).collect();
        let present: Vec<_> = (0..2).filter(|b| (tags >> b) % 2 == 1).collect();
        if required.iter().all(|b| present.contains(b)) {
            best = Some((if episodic { i + 1 } else { 0 }, value));
        }
    }
    best
}

fn main() {
    if std::env::args().skip(1).collect::<Vec<_>>() == ["--test"] {
        let mut n = 0;
        for mask in 0..64 {
            let history: Vec<_> = (0..3)
                .map(|i| (((mask >> (2 * i)) & 3) as u8, (i % 2) as u8))
                .collect();
            for cue in 0..4 {
                for mode in [false, true] {
                    assert_eq!(recall(&history, cue, mode), oracle(&history, cue, mode));
                    n += 1;
                }
            }
        }
        println!("{n} recall comparisons passed");
    } else {
        let history = [(3, 5), (1, 7), (3, 9)];
        for (title, mode) in [("semantic view", false), ("episodic view", true)] {
            let (tick, value) = recall(&history, 3, mode).unwrap();
            println!("{title}: tick={tick} value={value}");
        }
    }
}
