mod day1;
mod day2;
fn main() {
    println!("Hello, world!");
    // let inp = day1::parse_input();
    // day1::part1(inp.clone());
    // day1::part2(inp.clone());
    let inp = day2::parse_input();
    day2::part1(inp.clone());
    day2::part2(inp);
}
