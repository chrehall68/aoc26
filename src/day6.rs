use std::{
    collections::{HashMap, HashSet},
    io::stdin,
};

type Input = HashMap<usize, Vec<usize>>; // adjacency list
pub fn parse_input() -> Input {
    let mut adj = HashMap::new();
    let mut buf = String::new();
    while let Ok(read_amt) = stdin().read_line(&mut buf)
        && read_amt > 0
    {
        let (from, rest) = buf.trim().split_once('-').unwrap();
        let from: usize = from.parse().unwrap();
        for to in rest.split(",").map(|num| num.parse::<usize>().unwrap()) {
            adj.entry(from).or_insert(HashSet::new()).insert(to);
            adj.entry(to).or_insert(HashSet::new()).insert(from);
        }

        buf.clear()
    }
    adj.into_iter()
        .map(|(k, v)| (k, v.into_iter().collect()))
        .collect()
}
pub fn part1(inp: &Input) {
    // corners have degree 2
    // outsides have degree 3
    // inners have degree 4
    // repeat till only one remains
    let mut remaining = HashSet::new();
    let mut degrees = HashMap::new();
    // collect corners and outsides
    let mut to_remove = HashSet::new();
    let mut used = HashSet::new();
    for (&a, b) in inp {
        degrees.insert(a, b.len());
        if b.len() <= 3 {
            to_remove.insert(a);
            used.insert(a);
        } else {
            remaining.insert(a);
        }
    }

    while remaining.len() > 1 {
        // pruhne to remove
        let mut next_corners = HashSet::new();
        for node in to_remove {
            for conn in inp.get(&node).unwrap() {
                *degrees.get_mut(conn).unwrap() -= 1;
                if *degrees.get(conn).unwrap() <= 3 && remaining.contains(conn) {
                    remaining.remove(conn);
                    next_corners.insert(*conn);
                }
            }
        }
        to_remove = next_corners;
    }
    println!("Remaining is {remaining:?}");
}
