use std::{collections::HashSet, io::stdin};

pub struct Input {
    numbers: Vec<i32>,
    multipliers: Vec<i32>,
    dividers: Vec<i32>,
    changers: Vec<(i32, i32)>,
    has_oct: bool,
    has_backspace: bool,
}
pub fn parse_input() -> Input {
    let mut result = Input {
        numbers: vec![],
        multipliers: vec![],
        dividers: vec![],
        changers: vec![],
        has_oct: false,
        has_backspace: false,
    };
    let mut buf = String::new();
    let _ = stdin().read_line(&mut buf).expect("Need a line");
    let parts = buf.trim().split_whitespace();
    for part in parts {
        let inner = part.strip_prefix("[").unwrap().strip_suffix("]").unwrap();
        if let Ok(num) = inner.parse() {
            result.numbers.push(num);
        } else if inner.starts_with('*') {
            result.multipliers.push(inner[1..].parse().unwrap());
        } else if inner.starts_with('/') {
            result.dividers.push(inner[1..].parse().unwrap());
        } else if inner == "oct" {
            result.has_oct = true;
        } else if inner == "bksp" {
            result.has_backspace = true;
        } else {
            // transform a -> b
            let (a, b) = inner.split_once("->").unwrap();
            result
                .changers
                .push((a.parse().unwrap(), b.parse().unwrap()));
        }
    }

    result
}

fn to_octal(mut num: i32) -> i32 {
    if num == 0 {
        return 0;
    }
    let mut digs = vec![];
    while num > 0 {
        digs.push(num % 8);
        num /= 8;
    }
    let mut total = 0;
    for dig in digs.iter().rev() {
        total *= 10;
        total += dig;
    }
    total
}
fn replace(mut num: i32, from: i32, to: i32) -> i32 {
    let mut digs = vec![];
    if num == 0 {
        digs.push(0);
    } else {
        while num > 0 {
            digs.push(num % 10);
            num /= 10;
        }
    }
    for i in 0..digs.len() {
        if digs[i] == from {
            digs[i] = to;
        }
    }
    // reconstruct
    let mut total = 0;
    for dig in digs.iter().rev() {
        total *= 10;
        total += dig;
    }
    total
}

fn extract_nexts(moves: &Input, cur: i32) -> HashSet<i32> {
    let mut to_check = HashSet::new();
    for number in &moves.numbers {
        to_check.insert(if cur == 0 { *number } else { cur * 10 + number });
    }
    for multiplier in &moves.multipliers {
        to_check.insert(cur * multiplier);
    }
    for divider in &moves.dividers {
        to_check.insert(cur / divider);
    }
    for &(from, to) in &moves.changers {
        to_check.insert(replace(cur, from, to));
    }
    if moves.has_backspace {
        to_check.insert(cur / 10);
    }
    if moves.has_oct {
        to_check.insert(to_octal(cur));
    }

    // filter to <= 4 digits (meaning < 10000)
    to_check.into_iter().filter(|x| *x < 10000).collect()
}

fn bfs(max_depth: usize, moves: &Input) -> HashSet<i32> {
    let mut used = HashSet::new();
    let mut cur_level = HashSet::new();
    cur_level.insert(0);
    used.extend(&cur_level);
    for _ in 0..max_depth {
        let mut next_level = HashSet::new();
        for num in cur_level {
            let nexts = extract_nexts(moves, num)
                .into_iter()
                .filter(|x| !used.contains(x));
            next_level.extend(nexts);
        }
        cur_level = next_level;
        used.extend(&cur_level);

        if cur_level.is_empty() {
            break;
        }
    }

    used
}
pub fn part1(inp: &Input) {
    let mut explored = bfs(3, inp);
    let total = explored.drain().sum::<i32>();
    println!("{total}");
}
pub fn part2(inp: &Input) {
    let mut explored = bfs(1000000, inp);
    let total = explored.drain().sum::<i32>();
    println!("{total}");
}
