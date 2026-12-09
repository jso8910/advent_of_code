use std::collections::{HashMap, HashSet};

#[derive(Debug, Copy, Clone)]
enum Loc<'a> {
    Between(&'a str, &'a str),
    At(i64, i64),
    From(i64, i64, &'a str),
    // If A is the midpoint of B and X, each endpoint is the reflection
    // of the other across A: X = 2*A - B, and B = 2*A - X.
}

fn parse_coord(coord: &str) -> Option<(i64, i64)> {
    let (x_s, y_s) = coord.split_once(",")?;
    let (x, y) = (x_s.parse().ok()?, y_s.parse().ok()?);
    Some((x, y))
}

fn halfway<'a>(a: &Loc<'a>, b: &Loc<'a>) -> Loc<'a> {
    let Loc::At(ax, ay) = a else {
        panic!("Invalid a");
    };
    let Loc::At(bx, by) = b else {
        panic!("Invalid b");
    };

    return Loc::At((ax + bx)/2, (ay + by)/2);
}

// Converts any Loc to Loc::At
fn lower_loc<'a>(desired_loc: &Loc<'a>, all_locs: &HashMap<&str, Loc<'a>>) -> Loc<'a> {
    match desired_loc {
        Loc::At(_, _) => *desired_loc,
        Loc::Between(a, b) => {
            let a_loc = all_locs.get(a).expect("Invalid loc ref!");
            let b_loc = all_locs.get(b).expect("Invalid loc ref!");
            halfway(&lower_loc(a_loc, all_locs), &lower_loc(b_loc, all_locs))
        },
        Loc::From(x, y, a) => {
            let a_loc = all_locs.get(a).expect("Invalid loc ref!");
            let Loc::At(alocx, alocy) = lower_loc(a_loc, all_locs) else { panic!() };
            Loc::At(alocx + x, alocy + y)
        },
    }
}

fn find_location(input: &str, wanted: &str) -> String {
    // Construct HashMap of all Locs
    let locs: HashMap<_, _> = input.lines()
        .filter_map(|line| {
            let (name, description) = line.split_once(" is ")?;
            let loc = if let Some(coords) = description.strip_prefix("at ") {
                let (x, y) = parse_coord(coords)?;
                Loc::At(x, y)
            } else if let Some(rest) = description.strip_prefix("between ") {
                let (a, b) = rest.split_once(" and ")?;
                Loc::Between(a, b)
            } else if let Some((coords, reference)) = description.split_once(" from ") {
                let (x, y) = parse_coord(coords)?;
                Loc::From(x, y, reference)
            } else {
                return None
            };
            Some((name, loc))
        })
        .collect();

    let loc = lower_loc(locs.get(wanted).expect("`wanted` doesn't exist"), &locs);
    if let Loc::At(x, y) = loc {
        return format!("{x},{y}");
    } else {
        panic!();
    }
}

fn part1(input: &str) -> String {
    find_location(input, "SHOVEL")
}

#[derive(Debug, Clone)]
struct Equation {
    coefficients: HashMap<usize, f64>,
    rhs: [f64; 2],
}

fn part2(input: &str) -> String {
    // Construct HashMap of all Locs
    let rules: Vec<_> = input.lines()
        .filter_map(|line| {
            let (name, description) = line.split_once(" is ")?;
            let loc = if let Some(coords) = description.strip_prefix("at ") {
                let (x, y) = parse_coord(coords)?;
                Loc::At(x, y)
            } else if let Some(rest) = description.strip_prefix("between ") {
                let (a, b) = rest.split_once(" and ")?;
                Loc::Between(a, b)
            } else if let Some((coords, reference)) = description.split_once(" from ") {
                let (x, y) = parse_coord(coords)?;
                Loc::From(x, y, reference)
            } else {
                return None
            };
            Some((name, loc))
        })
        .collect();

    let objects: HashSet<_> = rules.iter()
        .flat_map(|&(name, loc)| match loc {
            Loc::At(_, _) => vec![name],
            Loc::From(_, _, a) => vec![name, a],
            Loc::Between(a, b) => vec![name, a, b],
        })
        .collect();

    let object_count = objects.len();

    let indices: HashMap<_, _> = objects.into_iter()
        .enumerate()
        .map(|(index, name)| (name, index))
        .collect();
    // let mut a = DMatrix::<f64>::zeros(rules.len(), object_count);
    // let mut b = DMatrix::<f64>::zeros(rules.len(), 2);

    let mut equations = vec![];

    for (name, rule) in rules.iter() {
        let col = indices[name];
        match rule {
            Loc::At(x, y) => {
                // name = (x,y)
                let mut coefficients = HashMap::new();
                *coefficients.entry(col).or_default() += 1.0;
                let rhs = [*x as f64, *y as f64];
                equations.push(Equation {
                    coefficients,
                    rhs
                });
            },
            Loc::From(x, y, reference) => {
                // name - reference = (x, y)
                let ref_col = indices[reference];
                let mut coefficients = HashMap::new();
                *coefficients.entry(col).or_default() += 1.0;
                *coefficients.entry(ref_col).or_default() -= 1.0;
                let rhs = [*x as f64, *y as f64];
                equations.push(Equation {
                    coefficients,
                    rhs
                });
            },
            Loc::Between(ref_a, ref_b) => {
                // (a + b)/2 = name => 2*name - a - b = 0
                let a_col = indices[ref_a];
                let b_col = indices[ref_b];
                let mut coefficients = HashMap::new();
                *coefficients.entry(col).or_default() += 2.0;
                *coefficients.entry(a_col).or_default() -= 1.0;
                *coefficients.entry(b_col).or_default() -= 1.0;
                let rhs = [0.0, 0.0];
                equations.push(Equation {
                    coefficients,
                    rhs
                });
            }
        }
    }

    // Sparse gaussian elimination
    // Create table of pivot equations, indexed by which column has the non-zero coefficient
    let mut pivot_table: Vec<Option<Equation>> = vec![None; object_count];
    // Forward elimination
    const EPS: f64 = 1e-10;
    for eq_idx in 0..equations.len() {
        let equation = &mut equations[eq_idx];
        loop {
            equation.coefficients.retain(|_, c| c.abs() > EPS);
            if equation.coefficients.is_empty() {
                break;
            }
            // Copy these values so the immutable borrow of coefficients ends
            // before the map is updated below.

            // Select the smallest column. Either make this equation the pivot equation for that
            // column if there isn't already a pivot equation, or otherwise eliminate this variable
            // from the equation.
            let (smallest_column, col_factor) = equation.coefficients.iter()
                .min_by_key(|entry| entry.0)
                .map(|(&column, &factor)| (column, factor))
                .unwrap();
            if let Some(pivot_eq) = &pivot_table[smallest_column] {
                // If the pivot column exists, eliminate the column from the equation
                // equation -= factor * pivot_eq
                for (col, f) in pivot_eq.coefficients.iter() {
                    *equation.coefficients.entry(*col).or_default() -= *f * col_factor;
                }
                equation.rhs[0] -= pivot_eq.rhs[0] * col_factor;
                equation.rhs[1] -= pivot_eq.rhs[1] * col_factor;
            } else {
                // No pivot column exists
                // equation /= factor
                for (_, val) in equation.coefficients.iter_mut() {
                    *val /= col_factor;
                }
                equation.rhs[0] /= col_factor;
                equation.rhs[1] /= col_factor;
                pivot_table[smallest_column] = Some(equation.clone());
                break;
            }
        }

        // If this equation now has no non-zero coefficients, assert that rhs = 0
        assert!(equation.coefficients.iter().any(|(_, c)| *c != 0.0) || equation.rhs.iter().all(|v| *v == 0.0));
    }

    // Back substitution
    // Process pivots in descending column order, as each equation is now of the form:
    // xn + xj1 + xj2 + ... = rhs, where j1, j2, ... > n. So for the largest n, there are no j,
    // just a direct solution!
    let mut positions = vec![[0.0; 2]; object_count];
    for pivot_idx in (0..object_count).rev() {
        if let Some(pivot_eq) = &pivot_table[pivot_idx] {
            // We have a pivot equation for this variable
            let mut value = pivot_eq.rhs;
            for (var_idx, coef) in pivot_eq.coefficients.iter() {
                if *var_idx != pivot_idx {
                    value[0] -= coef * positions[*var_idx][0];
                    value[1] -= coef * positions[*var_idx][1];
                }
            }
            positions[pivot_idx] = value;
        } else {
            // Otherwise, it is a free variable. Leave the value as (0,0).
            continue;
        }
    }
    let pos_x = positions[indices["X"]];
    return format!("{},{}", pos_x[0].round(), pos_x[1].round());
}

pub(crate) fn main() -> Result<(), Box<dyn std::error::Error>> {
    aoc2026::run(7, part1, part2)
}

#[cfg(test)]
mod tests {
    // use super::*;

    // const EXAMPLE: &str = include_str!("../../inputs/day07-example.txt");

    // #[test]
    // #[ignore = "Add example input and expected answer, then remove this attribute"]
    // fn example_part1() {
    //     assert_eq!(part1(EXAMPLE), 0); // Replace 0 with the expected answer.
    // }

    // #[test]
    // #[ignore = "Add example input and expected answer, then remove this attribute"]
    // fn example_part2() {
    //     assert_eq!(part2(EXAMPLE), 0); // Replace 0 with the expected answer.
    // }
}
