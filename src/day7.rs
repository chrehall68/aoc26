use std::{
    collections::{HashMap, HashSet},
    io::stdin,
};

use fraction::{Fraction, One, Zero};

pub struct Input {
    /// (name, x, y)
    fixed_positions: Vec<(String, i32, i32)>,
    /// name, relative_to, relative x, relative y)
    relative_positions: Vec<(String, String, i32, i32)>,
    /// name, between1, between2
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
            let (rx, ry) = parts[2].split_once(',').unwrap();
            let rx: i32 = rx.parse().unwrap();
            let ry: i32 = ry.parse().unwrap();
            // relative works both ways, so insert two entries
            relative_positions.push((name.clone(), parts[4].to_owned(), rx, ry));
            relative_positions.push((parts[4].to_owned(), name, -rx, -ry));
            names.insert(parts[4].to_owned());
        } else {
            // between 2 things
            assert_eq!(parts[2], "between");
            let pair = (parts[3].to_owned(), parts[5].to_owned());
            between_positions.push((name.clone(), pair.0.clone(), pair.1.clone()));
            names.insert(pair.0.clone());
            names.insert(pair.1.clone());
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

#[derive(Debug, Clone, Copy, Hash, PartialEq, Eq)]
enum Which {
    X,
    Y,
}
use Which::*;
type Variable = (String, Which);
// returns (equations, list of variable descriptors)
// rhs is the last element in the fraction
fn generate_equations(inp: &Input) -> (Vec<Vec<Fraction>>, Vec<Variable>) {
    // set up variables
    let mut variables = Vec::new();
    let mut var_to_idx = HashMap::new();
    for variable_name in &inp.names {
        let vx = (variable_name.clone(), X);
        var_to_idx.insert(vx.clone(), variables.len());
        variables.push(vx);
        let vy = (variable_name.clone(), Y);
        var_to_idx.insert(vy.clone(), variables.len());
        variables.push(vy);
    }

    // set up equations
    let mut equations = Vec::new();
    for fixed in &inp.fixed_positions {
        let mut row_x = vec![Fraction::zero(); variables.len() + 1];
        let vx = (fixed.0.clone(), X);
        row_x[*var_to_idx.get(&vx).unwrap()] = Fraction::one();
        row_x[variables.len()] = fixed.1.into(); // add rhs
        equations.push(row_x);
        // repeat for y
        let mut row_y = vec![Fraction::zero(); variables.len() + 1];
        let vy = (fixed.0.clone(), Y);
        row_y[*var_to_idx.get(&vy).unwrap()] = Fraction::one();
        row_y[variables.len()] = fixed.2.into(); // add rhs
        equations.push(row_y);
    }
    // then add relative equations
    // a is rx,ry from b means
    // b.0+rx = a.0
    // b.1+ry = a.1
    // meaning
    // b.0-a.0 = -rx
    // b.1-a.1 = -ry
    for relative in &inp.relative_positions {
        let mut row_x = vec![Fraction::zero(); variables.len() + 1];
        row_x[*var_to_idx.get(&(relative.0.clone(), X)).unwrap()] = -Fraction::one();
        row_x[*var_to_idx.get(&(relative.1.clone(), X)).unwrap()] = Fraction::one();
        row_x[variables.len()] = (-relative.2).into();
        equations.push(row_x);
        let mut row_y = vec![Fraction::zero(); variables.len() + 1];
        row_y[*var_to_idx.get(&(relative.0.clone(), Y)).unwrap()] = -Fraction::one();
        row_y[*var_to_idx.get(&(relative.1.clone(), Y)).unwrap()] = Fraction::one();
        row_y[variables.len()] = (-relative.3).into();
        equations.push(row_y);
    }
    // finally add between equations
    // a is between b and c means
    // (b.0 + c.0)/2 = a.0
    // (b.1 + c.1)/2 = a.1
    // meaning
    // b.0 + c.0 - 2*a.0 = 0
    // b.1 + c.1 - 2*a.1 = 0
    for between in &inp.between_positions {
        let mut row_x = vec![Fraction::zero(); variables.len() + 1];
        row_x[*var_to_idx.get(&(between.0.clone(), X)).unwrap()] = (-2).into();
        row_x[*var_to_idx.get(&(between.1.clone(), X)).unwrap()] = Fraction::one();
        row_x[*var_to_idx.get(&(between.2.clone(), X)).unwrap()] = Fraction::one();
        equations.push(row_x);
        let mut row_y = vec![Fraction::zero(); variables.len() + 1];
        row_y[*var_to_idx.get(&(between.0.clone(), Y)).unwrap()] = (-2).into();
        row_y[*var_to_idx.get(&(between.1.clone(), Y)).unwrap()] = Fraction::one();
        row_y[*var_to_idx.get(&(between.2.clone(), Y)).unwrap()] = Fraction::one();
        equations.push(row_y);
    }

    (equations, variables)
}
/// edits equations in place
/// and returns the assignments
fn row_reduce(
    equations: &mut Vec<Vec<Fraction>>,
    variables: &Vec<Variable>,
) -> HashMap<Variable, Fraction> {
    let num_vars = equations[0].len() - 1;
    let mut row_used_by = vec![None; equations.len()];
    for var_idx in 0..num_vars {
        // find something with this as first
        if let Some(pivot_idx) = (0..equations.len())
            .find(|&row| row_used_by[row].is_none() && equations[row][var_idx] != Fraction::zero())
        {
            // pivot off of this row
            // first normalize this row
            row_used_by[pivot_idx] = Some(var_idx);
            let divisor = equations[pivot_idx][var_idx];
            for idx in 0..equations[pivot_idx].len() {
                equations[pivot_idx][idx] /= divisor;
            }
            // then edit all other rows
            for other_row in 0..equations.len() {
                if other_row != pivot_idx {
                    let mult = equations[other_row][var_idx];
                    for idx in 0..equations[other_row].len() {
                        let subtracter = equations[pivot_idx][idx] * mult;
                        equations[other_row][idx] -= subtracter;
                    }
                }
            }
        }
    }
    // now we should have some rows that are ready for assignment
    let mut assignments = HashMap::new();
    for row_idx in 0..equations.len() {
        if let Some(pivot_var) = row_used_by[row_idx] {
            // everything else should be zeros except rhs and pivot var
            let all_zeros = equations[row_idx]
                .iter()
                .enumerate()
                .all(|(i, v)| i == pivot_var || i == num_vars || *v == Fraction::zero());
            if all_zeros {
                assert_eq!(equations[row_idx][pivot_var], Fraction::one());
                assignments.insert(variables[pivot_var].clone(), equations[row_idx][num_vars]);
            }
        }
    }
    assignments
}

pub fn part12(inp: &Input) {
    let (mut equations, variables) = generate_equations(inp);
    let assignments = row_reduce(&mut equations, &variables);
    let shovel_x = assignments.get(&("SHOVEL".to_owned(), X)).unwrap();
    let shovel_y = assignments.get(&("SHOVEL".to_owned(), Y)).unwrap();
    println!("{shovel_x},{shovel_y}");

    let x_x = assignments.get(&("X".to_owned(), X)).unwrap();
    let x_y = assignments.get(&("X".to_owned(), Y)).unwrap();
    println!("{x_x},{x_y}");
}
