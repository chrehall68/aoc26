use std::{
    collections::{HashMap, VecDeque},
    io::stdin,
};

type Input = Vec<Vec<char>>;
pub fn parse_input() -> Input {
    let mut buf = String::new();
    let mut lines = Vec::new();
    while let Ok(amt) = stdin().read_line(&mut buf)
        && amt > 0
    {
        lines.push(buf.trim().chars().collect());
        buf.clear();
    }
    lines
}

const REGULAR: &str = "|-FLJ7";
const DOWNS: &str = "|F7";
const UPS: &str = "|JL";
const RIGHTS: &str = "-LF";
const LEFTS: &str = "-J7";
#[derive(PartialEq, Eq, Hash, Clone, Copy)]
enum Dir {
    UP,
    DOWN,
    LEFT,
    RIGHT,
}
use Dir::*;
const DIRS: [Dir; 4] = [UP, DOWN, LEFT, RIGHT];
const DIR_TO_CLASS: [(Dir, &str); 4] = [(UP, UPS), (DOWN, DOWNS), (LEFT, LEFTS), (RIGHT, RIGHTS)];
// dir: direction to look in when looking for things that need this dir
const DIR_TO_INCREMENT: [(Dir, (i32, i32)); 4] = [
    (UP, (1, 0)),
    (DOWN, (-1, 0)),
    (LEFT, (0, 1)),
    (RIGHT, (0, -1)),
];
fn cant_be_class(inp: &Input, r: i32, c: i32, char_class: &str) -> bool {
    r < 0 || r as usize >= inp.len() || c < 0 || c as usize >= inp[0].len() || {
        let c = inp[r as usize][c as usize];
        c == '#' || (REGULAR.contains(c) && !char_class.contains(c))
    }
}
fn is_class(inp: &Input, r: i32, c: i32, char_class: &str) -> bool {
    r >= 0
        && (r as usize) < inp.len()
        && c >= 0
        && (c as usize) < inp[0].len()
        && char_class.contains(inp[r as usize][c as usize])
}
fn place_char(inp: &Input, r: usize, c: usize) -> Option<char> {
    let mut to_place = None;
    let (r, c) = (r as i32, c as i32);
    // just check conditions for all characters
    // | is vertical
    let dir_to_class: HashMap<Dir, &str> = DIR_TO_CLASS.into_iter().collect();
    let dir_to_increment: HashMap<Dir, (i32, i32)> = DIR_TO_INCREMENT.into_iter().collect();
    let char_assignments = vec![
        ('|', UP, DOWN),
        ('-', LEFT, RIGHT),
        ('J', RIGHT, DOWN),
        ('L', LEFT, DOWN),
        ('7', RIGHT, UP),
        ('F', LEFT, UP),
    ];
    for (ch, class1, class2) in char_assignments {
        let missing_classes: Vec<_> = DIRS
            .into_iter()
            .filter(|&dir| dir != class1 && dir != class2)
            .collect();
        let have_classes = vec![class1, class2];

        if have_classes.iter().all(|dir| {
            let &(ri, ci) = dir_to_increment.get(dir).unwrap();
            let &char_class = dir_to_class.get(dir).unwrap();
            is_class(inp, r + ri, c + ci, char_class)
        }) || missing_classes.iter().all(|missing_dir| {
            let &(ri, ci) = dir_to_increment.get(missing_dir).unwrap();
            let &char_class = dir_to_class.get(missing_dir).unwrap();
            cant_be_class(inp, r + ri, c + ci, char_class)
        }) {
            assert!(to_place.is_none());
            to_place = Some(ch);
        }
    }
    to_place
}
pub fn part1(inp: &Input) {
    let mut inp = inp.clone();
    let mut q = VecDeque::new();
    // "downs" contains characters that connect to the cell below
    // find initials
    for r in 0..inp.len() {
        for c in 0..inp[r].len() {
            if inp[r][c] == '.' {
                if let Some(_) = place_char(&inp, r, c) {
                    q.push_back((r, c));
                }
            }
        }
    }
    while let Some((r, c)) = q.pop_front() {
        if inp[r][c] == '.'
            && let Some(to_place) = place_char(&inp, r, c)
        {
            inp[r][c] = to_place;
            for (_, (ri, ci)) in DIR_TO_INCREMENT {
                let (rp, cp) = (r as i32 + ri, c as i32 + ci);
                if 0 <= rp && (rp as usize) < inp.len() && 0 <= cp && (cp as usize) < inp[0].len() {
                    let (rp, cp) = (rp as usize, cp as usize);
                    if inp[rp][cp] == '.' {
                        q.push_back((rp, cp));
                    }
                }
            }
        }
    }

    // output
    for row in &inp {
        let s: String = row.clone().into_iter().collect();
        println!("{s}");
    }
    let microseconds: HashMap<_, _> =
        vec![('|', 2), ('-', 3), ('F', 5), ('7', 7), ('L', 11), ('J', 13)]
            .into_iter()
            .collect();
    let mut total = 0;
    for r in 0..inp.len() {
        for c in 0..inp[0].len() {
            if REGULAR.contains(inp[r][c]) {
                let normal_cost = *microseconds.get(&inp[r][c]).unwrap();
                let multiplier = 1 + c * 1_000 + r;
                let cost = normal_cost * multiplier;
                total += cost;
            }
        }
    }
    println!("Total cost is {total}");
}
