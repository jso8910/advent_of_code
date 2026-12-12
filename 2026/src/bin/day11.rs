#[derive(Debug)]
struct Stmt {
    op: Op,
    predicate: Option<Predicate>
}

#[derive(Debug)]
enum Op {
    Plus(i64),
    Minus(i64)
}

#[derive(Debug)]
enum Predicate {
    AccGreater(i64),
    AccLess(i64)
}

fn parse_predicate(words: &[&str]) -> Option<Predicate> {
    if words.is_empty() {
        return None;
    }

    match words {
        ["if", "acc", ">", num_str] => Some(Predicate::AccGreater(num_str.parse().expect("Invalid input"))),
        ["if", "acc", "<", num_str] => Some(Predicate::AccLess(num_str.parse().expect("Invalid input"))),
        _ => panic!("Invalid input: {words:?}")
    }
}

fn parse_input<'a>(lines: impl Iterator<Item = &'a str>) -> Vec<Stmt> {
    lines
        .map(|line| {
            match line.split_whitespace().collect::<Vec<_>>().as_slice() {
                ["acc", "=", "acc", "+", num_str, conditional @ ..] => Stmt {
                    op: Op::Plus(num_str.parse().expect("Invalid input: {num_str:?}")),
                    predicate: parse_predicate(conditional)
                },
                ["acc", "=", num_str, "-", "acc", conditional @ ..] => Stmt {
                    op: Op::Minus(num_str.parse().expect("Invalid input: {num_str:?}")),
                    predicate: parse_predicate(conditional)
                },
                _ => panic!("Invalid input: {line:?}")
            }
        })
        .collect()
}

fn part1(input: &str) -> i64 {
    let stmts = parse_input(input.lines());
    let mut acc = 2026;
    for stmt in stmts {
        if let Some(pred) = stmt.predicate {
            match pred {
                Predicate::AccLess(i) => if acc >= i { continue; },
                Predicate::AccGreater(i) => if acc <= i { continue; }
            }
        };
        match stmt.op {
            Op::Minus(i) => acc = i - acc,
            Op::Plus(i) => acc += i
        }
    }
    acc
}

// Finds all input `acc`s to the program which could've produced the `acc` at the current input state
// fn program_produces_values_backwards(acc: i64, program: &[Stmt], start_vals: &mut Vec<i64>) {
//     let Some((stmt_cur, program_new)) = program.split_last() else {
//         start_vals.push(acc);
//         return;
//     };

//     if let Some(pred) = &stmt_cur.predicate {
//         // If we have a predicate, we need to branch two cases:
//         //  1. The instruction was taken (handled by the "no predicate" case).
//         //  2. We got to the current value of acc by *not* taking the predicate.
//         // In the case of 2, that means the current acc* = acc, and thus we can do the predicate
//         // comparison with just the new value.
//         match pred {
//             Predicate::AccLess(i) => if acc >= *i { program_produces_values_backwards(acc, program_new, start_vals); },
//             Predicate::AccGreater(i) => if acc <= *i { program_produces_values_backwards(acc, program_new, start_vals); }
//         }
//     }

//     // Otherwise, we need to invert the operation
//     let prev_acc = match &stmt_cur.op {
//         // If acc* = i - acc, acc = i - acc*
//         Op::Minus(i) => i - acc,
//         // If acc* = acc + i, acc = acc* - i
//         Op::Plus(i) => acc - i
//     };

//     let stmt_taken = match &stmt_cur.predicate {
//         None => true,
//         Some(Predicate::AccLess(i)) => prev_acc < *i,
//         Some(Predicate::AccGreater(i)) => prev_acc > *i,
//     };

//     if stmt_taken {
//         program_produces_values_backwards(prev_acc, program_new, start_vals);
//     }
// }

// fn program_produces_values_backwards(acc: i64, program: &[Stmt], start_vals: &mut Vec<i64>) {
    // let mut intervals: Vec<(i64, i64)> = vec![(2026, 2026)];
// }

fn part2(input: &str) -> i64 {
    let stmts = parse_input(input.lines());
    let mut intervals: Vec<(i64, i64)> = vec![(2026, 2026)];
    for stmt in stmts.into_iter().rev() {
        // if let Some(pred) = stmt.predicate {
        // Split ranges into prev_taken and prev_not_taken cases for the region of the current
        // intervals where the predicate evaluates to true
        intervals = intervals.into_iter()
            .flat_map(|(low, high)| {
                // Find the value of the interval if the branch was taken, if applicable
                let (prev_low, prev_high) = match stmt.op {
                    Op::Minus(i) => (i - high, i - low),
                    Op::Plus(i) => (low - i, high - i)
                };

                let mut result = Vec::new();

                match stmt.predicate {
                    Some(Predicate::AccLess(i)) => {
                        // Taken: undo the operation, then require previous acc < i.
                        let taken_high = prev_high.min(i - 1);
                        if prev_low <= taken_high {
                            result.push((prev_low, taken_high));
                        }

                        // Skipped: unchanged value must satisfy acc >= i.
                        let skipped_low = low.max(i);
                        if skipped_low <= high {
                            result.push((skipped_low, high));
                        }
                    },
                    Some(Predicate::AccGreater(i)) => {
                        // Taken: undo the operation, then require previous acc > i.
                        let taken_low = prev_low.max(i + 1);
                        if taken_low <= prev_high {
                            result.push((taken_low, prev_high));
                        }

                        // Skipped: unchanged value must satisfy acc <= i.
                        let skipped_high = high.min(i);
                        if low <= skipped_high {
                            result.push((low, skipped_high));
                        }
                    },
                    None => result.push((prev_low, prev_high))
                }
                result
            })
            .collect();

        intervals.sort_unstable();

        let mut merged: Vec<(i64, i64)> = Vec::new();

        // For each interval, if its low is adjacent to the high of the previous interval, merge them.
        for (low, high) in intervals {
            if let Some((_, last_high)) = merged.last_mut() {
                if low <= last_high.saturating_add(1) {
                    *last_high = (*last_high).max(high);
                    continue;
                }
            }

            merged.push((low, high));
        }
        intervals = merged;
    }

    intervals.iter().map(|(low, high)| {
        high - low + 1
    }).sum()
}

pub(crate) fn main() -> Result<(), Box<dyn std::error::Error>> {
    aoc2026::run(11, part1, part2)
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = include_str!("../../inputs/day11-example.txt");

    #[test]
    #[ignore = "Add example input and expected answer, then remove this attribute"]
    fn example_part1() {
        assert_eq!(part1(EXAMPLE), 0); // Replace 0 with the expected answer.
    }

    #[test]
    #[ignore = "Add example input and expected answer, then remove this attribute"]
    fn example_part2() {
        assert_eq!(part2(EXAMPLE), 0); // Replace 0 with the expected answer.
    }
}
