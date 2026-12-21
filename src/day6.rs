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

#[derive(Debug, Copy, Clone)]
enum Side {
    LEFT,
    TOP,
    RIGHT,
    BOTTOM,
}
// bottom left gets 0,0
fn extract_first_layer(inp: &Input) -> HashMap<usize, (i32, i32, Side)> {
    use Side::*;
    assert!(inp.len() > 1); // TODO: technically, 1x1 exists

    // build degree counts since we know that
    // the outer layer has degree 3 or 2
    let mut degrees = HashMap::new();
    let mut cur_layer = HashSet::new();
    for (&a, b) in inp {
        degrees.insert(a, b.len());
        if b.len() < 4 {
            cur_layer.insert(a);
        }
    }

    // build first layer
    // pick an arbitrary node to be bottom left
    // and pick an arbitrary node to be "up" from there
    let dirs_and_sides = vec![(0, 1, LEFT), (1, 0, TOP), (0, -1, RIGHT), (-1, 0, BOTTOM)];

    let bottom_left = *degrees.iter().find(|&(_, v)| *v == 2).unwrap().0;
    let mut positions = HashMap::new();
    let mut cur_pos = (0, 0, LEFT);
    let mut dir_idx = 0;
    let mut next = Some(&bottom_left);
    while let Some(&cur_node) = next {
        // store position
        positions.insert(cur_node, cur_pos);
        cur_layer.insert(cur_node);
        next = inp
            .get(&cur_node)
            .unwrap()
            .iter()
            .find(|&conn| !positions.contains_key(conn) && cur_layer.contains(conn));

        // update position
        if cur_node != bottom_left && *degrees.get(&cur_node).unwrap() == 2 {
            dir_idx += 1;
        }
        let (xi, yi, side) = dirs_and_sides[dir_idx];
        cur_pos.0 += xi;
        cur_pos.1 += yi;
        cur_pos.2 = side;
    }
    positions
}

type Coord = (i32, i32);
struct Square {
    positions: HashMap<usize, Coord>,
    nodes: HashMap<Coord, usize>,
}
impl Square {
    fn from(positions: HashMap<usize, Coord>) -> Self {
        let nodes = positions.iter().map(|(&node, &pos)| (pos, node)).collect();
        Self { positions, nodes }
    }
}
fn extract_square(inp: &Input) -> Square {
    use Side::*;
    let mut positions = extract_first_layer(inp);
    let mut cur_layer: HashSet<usize> = positions.keys().map(|&k| k).collect();
    // we know all nodes that aren't corners have exactly one non-cur-layer connection
    // and that non-cur-layer connection shares either same x or same y
    while positions.len() != inp.len() {
        // remove connections from current layer
        let mut next_layer = HashSet::new();
        for node in &cur_layer {
            let &(x, y, side) = positions.get(node).unwrap();
            for conn in inp.get(node).unwrap() {
                if !cur_layer.contains(conn) && !positions.contains_key(conn) {
                    next_layer.insert(*conn);
                    // and set the new position
                    match side {
                        LEFT => {
                            positions.insert(*conn, (x + 1, y, side));
                        }
                        TOP => {
                            positions.insert(*conn, (x, y - 1, side));
                        }
                        RIGHT => {
                            positions.insert(*conn, (x - 1, y, side));
                        }
                        BOTTOM => {
                            positions.insert(*conn, (x, y + 1, side));
                        }
                    };
                }
            }
        }
        cur_layer = next_layer;
    }

    Square::from(
        // strip side info
        positions
            .into_iter()
            .map(|(k, v)| (k, (v.0, v.1)))
            .collect(),
    )
}
pub fn part1(inp: &Input) {
    let square = extract_square(inp);
    let side_len = inp.len().isqrt() as i32;
    let middle = square.nodes.get(&(side_len / 2, side_len / 2)).unwrap();

    println!("Middle is {middle}");
}

fn translate(position: Coord, translation: Coord) -> Coord {
    (position.0 + translation.0, position.1 + translation.1)
}
fn untranslate(position: Coord, translation: Coord) -> Coord {
    (position.0 - translation.0, position.1 - translation.1)
}
fn rotate_clockwise(mut position: Coord, times: usize) -> Coord {
    for _ in 0..times {
        position = (position.1, -position.0);
    }
    position
}
fn move_to_desired_with_rotation(
    original_position: Coord,
    translation_to_zero: Coord,
    translation_to_desired: Coord,
    rotation_times: usize,
) -> Coord {
    let zero_based_pos = translate(original_position, translation_to_zero);
    let rotated_zero_based_pos = rotate_clockwise(zero_based_pos, rotation_times);
    let rotated_original_pos = untranslate(rotated_zero_based_pos, translation_to_zero);
    let rotated_final_pos = translate(rotated_original_pos, translation_to_desired);
    rotated_final_pos
}

pub fn part2(inp: &Input) {
    const DESIRED_ONE_POS: (i32, i32) = (47, 30);
    const DESIRED_TWO_POS: (i32, i32) = (29, 59);
    const DESIRED_THREE_POS: (i32, i32) = (56, 35);
    // const DESIRED_ONE_POS: (i32, i32) = (11, 20);
    // const DESIRED_TWO_POS: (i32, i32) = (10, 22);
    // const DESIRED_THREE_POS: (i32, i32) = (12, 20);

    let square = extract_square(inp);

    // get original positions
    let one_pos = *square.positions.get(&1).unwrap();
    let two_pos = *square.positions.get(&2).unwrap();
    let three_pos = *square.positions.get(&3).unwrap();
    let goal_pos = *square.positions.get(&2026).unwrap();
    // because we pick up arbitrarily, the square may be mirrored
    // so we may need to unmirror
    for mirror_x in vec![1, -1] {
        for mirror_y in vec![1, -1] {
            let one_pos = (one_pos.0 * mirror_x, one_pos.1 * mirror_y);
            let two_pos = (two_pos.0 * mirror_x, two_pos.1 * mirror_y);
            let three_pos = (three_pos.0 * mirror_x, three_pos.1 * mirror_y);
            let goal_pos = (goal_pos.0 * mirror_x, goal_pos.1 * mirror_y);

            let translation_to_desired =
                (DESIRED_ONE_POS.0 - one_pos.0, DESIRED_ONE_POS.1 - one_pos.1);
            let translation_to_zero = (-one_pos.0, -one_pos.1);

            // think of 1 as being in position (0,0)
            // as such, simply rotate around it and then translate to desired afterwards
            for rotation_times in 0..4 {
                let final_two_pos = move_to_desired_with_rotation(
                    two_pos,
                    translation_to_zero,
                    translation_to_desired,
                    rotation_times,
                );

                if final_two_pos == DESIRED_TWO_POS {
                    let final_three_pos = move_to_desired_with_rotation(
                        three_pos,
                        translation_to_zero,
                        translation_to_desired,
                        rotation_times,
                    );
                    assert!(final_three_pos == DESIRED_THREE_POS);
                    let final_goal_pos = move_to_desired_with_rotation(
                        goal_pos,
                        translation_to_zero,
                        translation_to_desired,
                        rotation_times,
                    );
                    println!("{final_goal_pos:?}");
                    return;
                }
            }
        }
    }
    panic!("Failed to find a match!")
}
