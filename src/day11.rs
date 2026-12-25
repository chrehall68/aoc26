use std::{collections::HashSet, io::stdin};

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
pub fn part2(inp: &Input) {
    // work backwards and store possibilities
    let mut possibs = HashSet::new();
    possibs.insert(2026);
    for instruction in inp.iter().rev() {
        let mut next_possibs = HashSet::new();

        for possib in possibs {
            // inverse the operation
            let from_value = match instruction.op {
                ADD => possib - instruction.x,
                SUB => instruction.x - possib,
            };

            if instruction.conditional.is_none() {
                // the from value is added unconditionally
                next_possibs.insert(from_value);
            } else {
                // we might not be able to use the conditional
                // so we need to check that the from value satisfies
                // the conditional in order to insert it
                if match instruction.conditional.unwrap() {
                    LT(x) => from_value < x,
                    GT(x) => from_value > x,
                } {
                    next_possibs.insert(from_value);
                }
                // and similarly, we need to check that the possib
                // doesn't satisfy the conditional in order to insert it
                if match instruction.conditional.unwrap() {
                    LT(x) => !(possib < x),
                    GT(x) => !(possib > x),
                } {
                    next_possibs.insert(possib);
                }
            }
        }
        possibs = next_possibs;
    }
    let num_possibs = possibs.len();
    println!("Finished with {num_possibs} possibilities");
}
