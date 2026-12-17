use std::io::stdin;

use itertools::Itertools;

type Input = Vec<Vec<char>>;
pub fn parse_input() -> Input {
    let mut buf = String::new();
    let mut res = vec![];
    while let Ok(amt) = stdin().read_line(&mut buf)
        && amt > 0
    {
        res.push(buf.trim().chars().collect());
        buf.clear();
    }
    res
}
fn check(line: &[char], period: usize) -> bool {
    let mut assignments = vec![None; period];
    let mut result = true;
    for (i, &c) in line.iter().enumerate() {
        if c != '?' {
            // need to assign
            if let Some(desired) = assignments[i % period] {
                result = result && desired == c;
            } else {
                assignments[i % period] = Some(c);
            }
        }
    }
    result
}
fn process_line(line: &[char]) -> usize {
    // find smallest period that works
    for period in 1..=line.len() {
        if check(line, period) {
            return period;
        }
    }
    panic!("unreachable");
}
pub fn part1(inp: &Input) {
    let total: usize = inp.iter().map(|l| process_line(l)).sum();
    println!("{total}");
}
pub fn part2(inp: &Input) {
    let joined = inp.iter().map(|v| v.iter().collect::<String>()).join("");
    let total = process_line(&joined.chars().collect_vec());
    println!("{total}");
}
