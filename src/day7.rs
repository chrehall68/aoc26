use std::{
    collections::{HashMap, HashSet, VecDeque},
    io::stdin,
};

pub struct Input {
    /// (name, x, y)
    fixed_positions: Vec<(String, i32, i32)>,
    /// name, relative_to, relative x, relative y)
    relative_positions: Vec<(String, String, i32, i32)>,
    ///  name, sorted between1, sorted between2
    between_positions: Vec<(String, String, String)>,
    /// all names, since above aren't necessarily distinct
    names: HashSet<String>,
}
pub fn parse_input() -> Input {
    // so everything has some dependencies
    // either 0 1 or 2
    // we could theoretically resolve positions as a dag
    // so we can just have 1 and 2 dependency things
    let mut buf = String::new();
    let mut fixed_positions = Vec::new();
    let mut relative_positions = Vec::new();
    let mut between_positions = Vec::new();
    let mut names = HashSet::new();
    while let Ok(amt) = stdin().read_line(&mut buf)
        && amt > 0
    {
        let parts: Vec<&str> = buf.trim().split_whitespace().collect();
        let name = parts[0].to_owned();
        names.insert(name.clone());
        if parts[2] == "at" {
            // absolute
            let (x, y) = parts[3].split_once(',').unwrap();
            let x = x.parse().unwrap();
            let y = y.parse().unwrap();
            fixed_positions.push((name, x, y));
        } else if parts[3] == "from" {
            // relative
            let (x, y) = parts[2].split_once(',').unwrap();
            let x = x.parse().unwrap();
            let y = y.parse().unwrap();
            relative_positions.push((name, parts[4].to_owned(), x, y));
        } else {
            // between 2 things
            let mut pair = vec![parts[3].to_owned(), parts[5].to_owned()];
            pair.sort();
            between_positions.push((name, pair[0].to_owned(), pair[1].to_owned()));
        }

        buf.clear();
    }
    Input {
        fixed_positions,
        relative_positions,
        between_positions,
        names,
    }
}
fn extract_positions(inp: &Input) -> HashMap<String, (i32, i32)> {
    enum WhichVec {
        FIXED,
        RELATIVE,
        BETWEEN,
    }
    use WhichVec::*;

    // construct relaxation graphs
    let mut single_needed_by = HashMap::new();
    for (idx, (_, relative_to, _, _)) in inp.relative_positions.iter().enumerate() {
        single_needed_by
            .entry(relative_to)
            .or_insert(vec![])
            .push(idx);
    }
    let mut pair_neededs = HashMap::new();
    let mut in_pairs = HashMap::new();
    for (idx, (_, a, b)) in inp.between_positions.iter().enumerate() {
        pair_neededs.entry((a, b)).or_insert(vec![]).push(idx);
        in_pairs.entry(a).or_insert(Vec::new()).push((a, b));
        in_pairs.entry(b).or_insert(Vec::new()).push((a, b));
    }

    // construct initial to-relax
    let mut resolveable = VecDeque::new();
    for idx in 0..inp.fixed_positions.len() {
        resolveable.push_back((idx, FIXED));
    }

    // and then just bfs
    let mut positions = HashMap::new();
    while let Some((idx, which_vec)) = resolveable.pop_front() {
        // compute our position
        let (node, pos) = match which_vec {
            FIXED => {
                let (node, x, y) = &inp.fixed_positions[idx];
                (node.to_owned(), (*x, *y))
            }
            RELATIVE => {
                let (node, relative_to, rx, ry) = &inp.relative_positions[idx];
                let &(x, y) = positions.get(relative_to).unwrap();
                (node.to_owned(), (x + rx, y + ry))
            }
            BETWEEN => {
                let (node, a, b) = &inp.between_positions[idx];
                let &(x1, y1) = positions.get(a).unwrap();
                let &(x2, y2) = positions.get(b).unwrap();
                let dx = x2 - x1;
                let dy = y2 - y1;
                assert!(dx % 2 == 0 && dy % 2 == 0);
                (node.to_owned(), (x1 + dx / 2, y1 + dy / 2))
            }
        };
        if let Some(existing_pos) = positions.insert(node.clone(), pos) {
            assert_eq!(pos, existing_pos);
        } else {
            //  add neighbors since this our first time visiting it
            for needed_by_idx in single_needed_by.get(&node).unwrap_or(&vec![]) {
                resolveable.push_back((*needed_by_idx, RELATIVE));
            }
            for resolved_pair in in_pairs.get(&node).unwrap_or(&vec![]) {
                if positions.contains_key(resolved_pair.0)
                    && positions.contains_key(resolved_pair.1)
                {
                    for between_idx in pair_neededs.get(resolved_pair).unwrap() {
                        resolveable.push_back((*between_idx, BETWEEN));
                    }
                }
            }
        }
    }
    // assert_eq!(positions.len(), inp.names.len());
    positions
}
pub fn part1(inp: &Input) {
    let positions = extract_positions(inp);
    let shovel_pos = positions.get("SHOVEL").unwrap();
    println!("{shovel_pos:?}");
}
