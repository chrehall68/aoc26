use std::io::stdin;

pub struct Input {
    seed: String,
    password_start: usize, // 1-indexed
    password_length: usize,
}
pub fn parse_input() -> Input {
    let mut buf = String::new();
    stdin().read_line(&mut buf).expect("Failed to read seed");
    let seed = buf.split_once(":").unwrap().1.trim().to_owned();
    buf.clear();
    stdin().read_line(&mut buf).expect("Failed to read start");
    let password_start = buf.split_once(":").unwrap().1.trim().parse().unwrap();
    buf.clear();
    stdin().read_line(&mut buf).expect("Failed to read length");
    let password_length = buf.split_once(":").unwrap().1.trim().parse().unwrap();
    buf.clear();
    Input {
        seed,
        password_start,
        password_length,
    }
}
// i is the 1-indexed character
fn ith_character(inp: &Input, i: usize) -> char {
    // do something with how the string is generated
    // on step 1, add 1
    // on step 2, add 2
    // on step 3, add 3
    // on step i, add i characters
    // thus after the i'th step, have initial + sum(1..=i)
    // = initial + i*(i+1)//2
    // then need that (our number of characters) to be >= i
    assert!(i > 0);
    if i <= inp.seed.len() {
        return inp.seed.as_bytes()[i - 1] as char;
    }
    let needed_extra_chars = i - inp.seed.len();
    let mut step = needed_extra_chars.isqrt();
    while step * (step + 1) / 2 < needed_extra_chars {
        step += 1;
    }
    // so now step is the first step that works
    // meaning that the i'th character comes
    // from the things added in this operation
    let length_before_step = inp.seed.len() + step * (step + 1) / 2 - step;
    assert!(i > length_before_step);
    let pos_in_step = i - length_before_step;
    ith_character(inp, step + (step - pos_in_step))
}

pub fn part1(inp: &Input) {
    let password: String = (inp.password_start..inp.password_start + inp.password_length)
        .map(|i| ith_character(inp, i))
        .collect();
    println!("{password}");
}
pub fn part2(inp: &Input) {
    const EXTRA: usize = 100_000_000_000_000;
    let password: String = (inp.password_start..inp.password_start + inp.password_length)
        .map(|i| ith_character(inp, i + EXTRA))
        .collect();
    println!("{password}");
}
