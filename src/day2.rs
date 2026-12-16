use std::{collections::HashMap, io::stdin};

use itertools::Itertools;

type Input = String;
pub fn parse_input() -> Input {
    let mut buf = String::new();
    let _ = stdin().read_line(&mut buf).expect("Failed to read");
    buf.trim().to_owned()
}
const POSITIONS: &str = "roygbv";
pub fn part1(inp: Input) {
    let char_to_pos = POSITIONS
        .chars()
        .enumerate()
        .map(|(idx, c)| (c, idx))
        .collect::<HashMap<_, _>>();
    let mut cur_pos = 0;
    let mut traveled = 0;
    for c in inp.chars() {
        let next_pos = *char_to_pos.get(&c).unwrap();
        let dif = if cur_pos < next_pos {
            next_pos - cur_pos
        } else {
            next_pos + POSITIONS.len() - cur_pos
        };
        cur_pos = next_pos;
        traveled += dif;
    }
    println!("{traveled}");
}
pub fn part2(inp: Input) {
    let cnts = inp.chars().counts();
    // assume that there is a red there to start off
    let mut total = *cnts.get(&'r').unwrap() * POSITIONS.len();
    // then go through each one
    let mut skipped = 0;
    for c in POSITIONS[1..].chars().rev() {
        if let Some(&cnt) = cnts.get(&c) {
            // first gets only this much
            total += POSITIONS.len() - 1 - skipped;
            skipped = 0;
            // then rest all get full |POSITIONS| contribution
            total += (cnt - 1) * POSITIONS.len();
        } else {
            skipped += 1;
        }
    }
    println!("{total}");
}
