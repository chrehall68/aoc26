use std::io::stdin;

#[derive(Clone, Copy)]
enum Conditional {
    LT(i64),
    GT(i64),
}
#[derive(Clone, Copy)]
enum Op {
    ADD,
    SUB,
}
pub struct Instruction {
    conditional: Option<Conditional>,
    op: Op,
    x: i64,
}
use Conditional::*;
use Op::*;

use crate::day11::Op::ADD;
type Input = Vec<Instruction>;
pub fn parse_input() -> Input {
    let mut buf = String::new();
    let mut instructions = Vec::new();
    while let Ok(amt) = stdin().read_line(&mut buf)
        && amt > 0
    {
        let parts: Vec<_> = buf.trim().split_whitespace().collect();
        // acc = x +/- y [if acc </> z]
        let cond = if parts.len() > 5 {
            let amt = parts[8].parse().unwrap();
            if parts[7] == "<" {
                Some(LT(amt))
            } else {
                Some(GT(amt))
            }
        } else {
            None
        };

        let (op, x) = if parts[3] == "+" {
            (ADD, parts[4].parse().unwrap())
        } else {
            (SUB, parts[2].parse().unwrap())
        };

        instructions.push(Instruction {
            conditional: cond,
            op,
            x,
        });
        buf.clear();
    }
    instructions
}
pub fn part1(inp: &Input) {
    let mut acc = 2026;
    for instruction in inp {
        if instruction.conditional.is_none()
            || (match instruction.conditional.unwrap() {
                LT(amt) => acc < amt,
                GT(amt) => acc > amt,
            })
        {
            match instruction.op {
                ADD => acc += instruction.x,
                SUB => acc = instruction.x - acc,
            };
        }
    }
    println!("Finished with {acc}");
}
