use std::{
    collections::{HashMap, HashSet, VecDeque},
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
const DIR_TO_OPPOSITE: [(Dir, Dir); 4] = [(UP, DOWN), (DOWN, UP), (LEFT, RIGHT), (RIGHT, LEFT)];
// dir: direction to look in when looking for things that need this dir
const DIR_TO_INCREMENT: [(Dir, (i32, i32)); 4] = [
    (UP, (1, 0)),
    (DOWN, (-1, 0)),
    (LEFT, (0, 1)),
    (RIGHT, (0, -1)),
];
const CHAR_ASSIGNMENTS: [(char, Dir, Dir); 6] = [
    ('|', UP, DOWN),
    ('-', LEFT, RIGHT),
    ('J', RIGHT, DOWN),
    ('L', LEFT, DOWN),
    ('7', RIGHT, UP),
    ('F', LEFT, UP),
];
fn in_board(inp: &Input, r: i32, c: i32) -> bool {
    r >= 0 && (r as usize) < inp.len() && c >= 0 && (c as usize) < inp[0].len()
}
fn cant_be_class(inp: &Input, r: i32, c: i32, char_class: &str) -> bool {
    !in_board(inp, r, c) || {
        let c = inp[r as usize][c as usize];
        c == '#' || (REGULAR.contains(c) && !char_class.contains(c))
    }
}
fn is_class(inp: &Input, r: i32, c: i32, char_class: &str) -> bool {
    in_board(inp, r, c) && char_class.contains(inp[r as usize][c as usize])
}
fn increment_by(inp: &Input, r: usize, c: usize, dir: Dir) -> Option<(usize, usize)> {
    let dir_to_increment: HashMap<_, _> = DIR_TO_INCREMENT.into();
    let (ri, ci) = *dir_to_increment.get(&dir).unwrap();
    let (rp, cp) = (r as i32 + ri, c as i32 + ci);
    if in_board(inp, rp, cp) {
        Some((rp as usize, cp as usize))
    } else {
        None
    }
}

fn place_char(inp: &Input, r: usize, c: usize) -> Option<char> {
    let mut to_place = None;
    let (r, c) = (r as i32, c as i32);
    // just check conditions for all characters
    // | is vertical
    let dir_to_class: HashMap<Dir, &str> = DIR_TO_CLASS.into_iter().collect();
    let dir_to_increment: HashMap<Dir, (i32, i32)> = DIR_TO_INCREMENT.into_iter().collect();
    for (ch, class1, class2) in CHAR_ASSIGNMENTS {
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

/// mutates `inp` in place
fn propagate_constraints(inp: &mut Input, initials: Option<VecDeque<(usize, usize)>>) {
    let mut q = if let Some(initial) = initials {
        initial
    } else {
        let mut initials = VecDeque::new();
        // find initials
        for r in 0..inp.len() {
            for c in 0..inp[r].len() {
                if inp[r][c] == '.' {
                    if let Some(_) = place_char(&inp, r, c) {
                        initials.push_back((r, c));
                    }
                }
            }
        }
        initials
    };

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
}

fn display_output(inp: &Input) {
    for row in inp {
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

pub fn part1(inp: &Input) {
    let mut inp = inp.clone();
    propagate_constraints(&mut inp, None);
    display_output(&inp);
}

// TODO: this could be made faster by storing extra information along with the board
// sort of similar to dsu
/// returns whether the board is good (contains no cycles smaller than the length
/// of the board)
fn follow_path(inp: &Input, start_row: usize, start_col: usize) -> bool {
    let mut used = HashSet::new();
    let mut q = VecDeque::new();
    q.push_back((start_row, start_col));
    used.insert((start_row, start_col));
    let mut num_frees = 0;
    while let Some((r, c)) = q.pop_front() {
        let needed_dirs = CHAR_ASSIGNMENTS
            .into_iter()
            .find(|&(ch, _, _)| ch == inp[r][c])
            .unwrap();
        let needed_dirs = [needed_dirs.1, needed_dirs.2];
        for dir in needed_dirs {
            let (rp, cp) = increment_by(inp, r, c, dir).unwrap();
            if inp[rp][cp] == '.' {
                num_frees += 1;
            } else if !used.contains(&(rp, cp)) {
                used.insert((rp, cp));
                q.push_back((rp, cp));
            }
        }
    }
    assert!(num_frees == 0 || num_frees == 2);
    num_frees == 2 || used.len() == inp[0].len() * inp.len()
}

pub fn part2(inp: &Input) {
    // for every unresolved square in part1 result
    // that's connected to a resolved square
    // look at what we could possibly place
    // if something that we place forms a cycle AND that cycle is not long enough
    // meaning doesn't contain full board
    // then we cannot place that piece
    let mut inp = inp.clone();
    propagate_constraints(&mut inp, None);
    let dir_to_opposite: HashMap<_, _> = DIR_TO_OPPOSITE.into_iter().collect();
    let mut changed = true;

    while changed {
        // not fully resolved
        changed = false;
        for r in 0..inp.len() {
            for c in 0..inp[0].len() {
                if REGULAR.contains(inp[r][c]) {
                    // see if it's connected to an unresolved '.'
                    // because if it is, it fixes one of the .'s directions
                    let source_dirs = CHAR_ASSIGNMENTS
                        .into_iter()
                        .find(|&(ch, _, _)| ch == inp[r][c])
                        .unwrap();
                    let source_dirs = [source_dirs.1, source_dirs.2];

                    for source_needed_dir in source_dirs {
                        let (dot_r, dot_c) = increment_by(&inp, r, c, source_needed_dir).unwrap();
                        let dot_needed_dir = *dir_to_opposite.get(&source_needed_dir).unwrap();
                        if inp[dot_r][dot_c] == '.' {
                            // so now try resolving the dot
                            let possibs: Vec<_> = CHAR_ASSIGNMENTS
                                .into_iter()
                                .filter(|&(_, d1, d2)| d1 == dot_needed_dir || d2 == dot_needed_dir)
                                .collect();
                            let mut valid_possibs = Vec::new();

                            for (possib, d1, d2) in possibs.clone() {
                                // placing this character may cause another . to become resolved
                                let other_dir =
                                    [d1, d2].into_iter().find(|&d| d != dot_needed_dir).unwrap();
                                if let Some((other_r, other_c)) =
                                    increment_by(&inp, dot_r, dot_c, other_dir)
                                    && inp[other_r][other_c] == '.'
                                {
                                    // see if this resolves it, and make sure that
                                    // it doesn't force an invalid cycle
                                    inp[dot_r][dot_c] = possib;
                                    if let Some(forced) = place_char(&inp, other_r, other_c) {
                                        inp[other_r][other_c] = forced;
                                        if follow_path(&inp, other_r, other_c) {
                                            valid_possibs.push((possib, other_r, other_c));
                                        }
                                        // then restore
                                        inp[other_r][other_c] = '.';
                                    } else {
                                        // doesn't force anything, so still a valid possibility
                                        valid_possibs.push((possib, other_r, other_c));
                                    }
                                    // undo changes
                                    inp[dot_r][dot_c] = '.';
                                }
                            }
                            if valid_possibs.len() == 1 {
                                changed = true;
                                inp[dot_r][dot_c] = valid_possibs[0].0;
                                let mut initial = VecDeque::new();
                                initial.push_back((valid_possibs[0].1, valid_possibs[0].2));
                                propagate_constraints(&mut inp, Some(initial));
                            }
                        }
                    }
                }
            }
        }
    }

    display_output(&inp);
}
