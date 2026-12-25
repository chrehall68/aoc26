mod day1;
mod day10;
mod day11;
mod day2;
mod day3;
mod day4;
mod day5;
mod day6;
mod day7;
mod day8;
mod day9;

fn main() {
    let args: Vec<_> = std::env::args().collect();
    let default = 11;
    let chosen_day = if args.len() >= 2
        && let Ok(day) = args[1].parse()
    {
        day
    } else {
        default
    };

    println!("Hello, world!");
    if chosen_day == 1 {
        let inp = day1::parse_input();
        day1::part1(inp.clone());
        day1::part2(inp.clone());
    } else if chosen_day == 2 {
        let inp = day2::parse_input();
        day2::part1(inp.clone());
        day2::part2(inp);
    } else if chosen_day == 3 {
        let inp = day3::parse_input();
        let x = day3::part1(&inp);
        println!("{x}");
        day3::part2(&inp);
    } else if chosen_day == 4 {
        let inp = day4::parse_input();
        day4::part1(&inp);
        day4::part2(&inp);
    } else if chosen_day == 5 {
        let inp = day5::parse_input();
        day5::part1(&inp);
        day5::part2(&inp);
    } else if chosen_day == 6 {
        let inp = day6::parse_input();
        day6::part1(&inp);
        day6::part2(&inp);
    } else if chosen_day == 7 {
        let inp = day7::parse_input();
        day7::part12(&inp);
    } else if chosen_day == 8 {
        let inp = day8::parse_input();
        day8::part1(&inp);
        day8::part2(&inp);
    } else if chosen_day == 9 {
        let inp = day9::parse_input();
        day9::part1(&inp);
        day9::part2(&inp);
    } else if chosen_day == 10 {
        let inp = day10::parse_input();
        day10::part1(&inp);
    } else if chosen_day == 11 {
        let inp = day11::parse_input();
        day11::part1(&inp);
        day11::part2(&inp);
    } else {
        panic!("bad day")
    }
}
