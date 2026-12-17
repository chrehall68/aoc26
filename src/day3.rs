use std::io::stdin;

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

pub fn part1(inp: &Input) -> i32 {
    let rows = inp.len();
    let cols = inp[0].len();
    let mut total = 0;
    for r in 0..rows {
        for c in 0..cols {
            // try all possible squares
            if inp[r][c] == '#' {
                for width in 1..(cols - c).min(rows - r) {
                    if inp[r + width][c + width] == '#'
                        && inp[r][c + width] == '#'
                        && inp[r + width][c] == '#'
                    {
                        total += 1;
                    }
                }
            }
        }
    }
    total
}

pub fn part2(inp: &Input) {
    let rows = inp.len();
    let cols = inp[0].len();
    let mut total = 0;
    for r in 0..rows {
        for c in 0..cols {
            if inp[r][c] == '#' {
                for height in 1..rows {
                    for width in 1..cols {
                        if r + height < rows
                            && c + width < cols
                            && inp[r + height][c + width] == '#'
                            && r + height + width < rows
                            && c + width >= height
                            && inp[r + height + width][c + width - height] == '#'
                            && r + width < rows
                            && c >= height
                            && inp[r + width][c - height] == '#'
                        {
                            total += 1;
                        }
                    }
                }
            }
        }
    }
    total += part1(inp);
    println!("{total}");
}
