use std::io::stdin;

type Board = Vec<Vec<char>>;
type Input = Vec<Board>;
pub fn parse_input() -> Input {
    let mut buf = String::new();
    let mut boards = Vec::new();
    let mut cur_board = Vec::new();
    while let Ok(amt) = stdin().read_line(&mut buf)
        && amt > 0
    {
        if buf.trim().len() == 0 {
            boards.push(cur_board);
            cur_board = Vec::new();
        } else {
            cur_board.push(buf.trim().chars().collect());
        }
        buf.clear();
    }
    if !cur_board.is_empty() {
        boards.push(cur_board);
    }
    boards
}
const DIRS: [(i32, i32); 4] = [(-1, 0), (1, 0), (0, -1), (0, 1)];
fn in_board(rows: usize, cols: usize, r: i32, c: i32) -> bool {
    r >= 0 && (r as usize) < rows && c >= 0 && (c as usize) < cols
}
fn increment_by(
    rows: usize,
    cols: usize,
    r: usize,
    c: usize,
    dir: (i32, i32),
) -> Option<(usize, usize)> {
    let (rp, cp) = (r as i32 + dir.0, c as i32 + dir.1);
    if in_board(rows, cols, rp, cp) {
        Some((rp as usize, cp as usize))
    } else {
        None
    }
}

fn cost_for_board(board: &Board) -> i64 {
    // find sources and destinations
    let mut sources = Vec::new();
    let mut destinations = Vec::new();
    for r in 0..board.len() {
        for c in 0..board[0].len() {
            if board[r][c] == 'S' {
                sources.push((r, c));
            }
            if board[r][c] == '@' {
                destinations.push((r, c));
            }
        }
    }
    // then bfs from every source to its destination
    let mut distances = vec![vec![None; board[0].len()]; board.len()];
    for source in sources {
        let mut cur_level = vec![source];
        let mut dist = 1;
        assert!(distances[source.0][source.1].is_none());
        distances[source.0][source.1] = Some(0);

        while !cur_level.is_empty() {
            let mut next_level = Vec::new();
            for (r, c) in cur_level {
                for dir in DIRS {
                    if let Some((rp, cp)) = increment_by(board.len(), board[0].len(), r, c, dir)
                        && board[rp][cp] != '#'
                        && distances[rp][cp].is_none()
                    {
                        distances[rp][cp] = Some(dist);
                        next_level.push((rp, cp));
                    }
                }
            }
            cur_level = next_level;
            dist += 1;
        }
    }
    // then accumulate distances to targets
    destinations
        .into_iter()
        .map(|(r, c)| distances[r][c].expect("Destination unreachable"))
        .sum()
}

pub fn part1(inp: &Input) {
    let prod: i64 = inp.iter().map(|board| cost_for_board(board)).product();
    println!("Cost is {prod}");
}
