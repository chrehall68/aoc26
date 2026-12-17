mod day1;
mod day2;
mod day3;
fn main() {
    println!("Hello, world!");
    // let inp = day1::parse_input();
    // day1::part1(inp.clone());
    // day1::part2(inp.clone());
    // let inp = day2::parse_input();
    // day2::part1(inp.clone());
    // day2::part2(inp);
    let inp = day3::parse_input();
    let x = day3::part1(&inp);
    println!("{x}");
    day3::part2(&inp);
}
