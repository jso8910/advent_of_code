use std::collections::{HashMap, HashSet};

fn part1(_input: &str) -> u64 {
    let numbers: HashMap<u64, u64> = _input
        .lines()
        .filter_map(|line| line.trim().parse().ok())
        .fold(HashMap::new(), |mut acc, item| {
            *acc.entry(item).or_insert(0) += 1;
            acc
        });

    let mut largest_values: Vec<(u64, u64)> = numbers
        .into_iter()
        .collect();

    largest_values.sort_by(|a, b| b.1.cmp(&a.1));
    largest_values.truncate(3);


    largest_values.into_iter().fold(1, |acc, (num, _)| acc * num)
}

fn part2(_input: &str) -> u64 {
    let numbers: HashMap<u64, u64> = _input
        .lines()
        .filter_map(|line| line.trim().parse().ok())
        .fold(HashMap::new(), |mut acc, item| {
            *acc.entry(item).or_insert(0) += 1;
            acc
        });

    let mut largest_values: Vec<(u64, u64)> = numbers
        .into_iter()
        .collect();

    largest_values.sort_by(|a, b| a.1.cmp(&b.1));
    largest_values.truncate(3);


    largest_values.into_iter().fold(1, |acc, (num, _)| acc * num)
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    aoc2026::run(1, part1, part2)
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = include_str!("../../inputs/day01-example.txt");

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
