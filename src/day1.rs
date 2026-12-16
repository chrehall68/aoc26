use std::io::stdin;

use itertools::Itertools;

type Input = Vec<i64>;
pub fn parse_input() -> Input {
    let mut buf = String::new();
    let mut res = vec![];
    while let Ok(amt) = stdin().read_line(&mut buf)
        && amt > 0
    {
        res.push(buf.trim().parse().unwrap());
        buf.clear();
    }
    res
}

pub fn part1(inp: Input) {
    let x = inp
        .iter()
        .counts()
        .into_iter()
        .sorted_by(|a, b| a.1.cmp(&b.1))
        .rev()
        .take(3)
        .fold(1, |accum, el| accum * el.0);
    println!("{x}");
}

pub fn part2(inp: Input) {
    let x = inp
        .iter()
        .counts()
        .into_iter()
        .sorted_by(|a, b| a.1.cmp(&b.1))
        .take(3)
        .fold(1, |accum, el| accum * el.0);
    println!("{x}");
}
