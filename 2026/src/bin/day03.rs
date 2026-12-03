use std::collections::HashSet;

use itertools::Itertools;

fn part1(input: &str) -> u64 {
    let rows = input.lines().count();

    // One hashset of tree locations per row
    let tree_locations: Vec<HashSet<usize>> = input.lines()
        .map(|line| {
            line.chars()
                .enumerate()
                .filter_map(|(char_idx, ch)| if ch == '#' { Some(char_idx) } else { None })
                .collect()
        })
        .collect();

    // For each pair of tree columns a, b in the same row n, check row n + b - a to see if there are
    // also trees in those locations
    let mut squares = 0;
    for (idx, row) in tree_locations.iter().enumerate() {
        let pairs: Vec<[&usize; 2]> = row
                .iter()
                .sorted()
                .array_combinations()
                .collect();
        
        for [a, b] in pairs {
            let bottom_square = idx + b - a;
            if bottom_square >= rows {
                continue;
            }
            if tree_locations[bottom_square].contains(a) && tree_locations[bottom_square].contains(b) {
                squares += 1;
            }
        }
    }

    squares
}

fn part2(input: &str) -> u64 {
    let rows = input.lines().count();
    let cols = input.lines().next().unwrap_or("").chars().count();

    let tree_locations: HashSet<(usize, usize)> = input.lines().enumerate()
        .flat_map(|(line_idx, line)| {
            line.chars()
                .enumerate()
                .filter_map(move |(char_idx, ch)| if ch == '#' { Some((char_idx, line_idx)) } else { None })
        })
        .collect();

    let grid: Vec<bool> = (0..cols)
        .flat_map(|col| {
            let trees = &tree_locations;
            (0..rows)
                .map(move |row| trees.contains(&(col, row)))
        })
        .collect();
    // Select two tree locations: a, b. This forms a line which we will define as the top of the
    // square, rotated by some angle clockwise about a (i.e. it is the top-right edge). b will be dx
    // units away from a in the x direction, dy in the y direction. Thus, the two other points, a'
    // and b', must be a' = (ax - dy, ay + dx), b' = (bx - dy, by + dx) where positive y direction is
    // down, positive x direction is right.
    let mut squares = 0;
    let pairs= tree_locations
        .iter()
        .sorted()   // By .0 then .1
        .array_combinations::<2>()
        .filter(|[a, b]| b.1 > a.1); // make sure no rows where a.1 >= b.1 (ie a directly above or to the right of b)
    for [a, b] in pairs {
        let dx = b.0 - a.0;
        let dy = b.1 - a.1;
        // First check that all points are in the grid
        // b.0 - dy < 0 implies a.0 - dy < 0, making that condition sufficient
        // a.1 + dx >= rows implies b.1 + dx >= rows, making that condition sufficient.
        if a.0 < dy || b.1 + dx >= rows {
            continue;
        }
        let bottom_left = (a.0 - dy, a.1 + dx);
        let bottom_right = (b.0 - dy, b.1 + dx);
        if grid[bottom_left.0 * rows + bottom_left.1] && grid[bottom_right.0 * rows + bottom_right.1] {
            squares += 1;
        }
    }

    squares
}

pub(crate) fn main() -> Result<(), Box<dyn std::error::Error>> {
    aoc2026::run(3, part1, part2)
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = include_str!("../../inputs/day03-example.txt");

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
