use std::{collections::HashMap, u64};

const RED: u64 = 0;
const ORANGE: u64 = 1;
const YELLOW: u64 = 2;
const GREEN: u64 = 3;
const BLUE: u64 = 4;
const VIOLET: u64 = 5;


fn part1(input: &str) -> u64 {
    let mut dist = 0;
    let mut current_pos = RED;
    for char in input.chars() {
        let next_pos = match char {
            'r' => RED,
            'o' => ORANGE,
            'y' => YELLOW,
            'g' => GREEN,
            'b' => BLUE,
            'v' => VIOLET,
            _ => panic!("Invalid char")
        };
        // Move to red first if the next position is wrapped over
        if next_pos <= current_pos {
            dist += VIOLET + 1 - current_pos;
            current_pos = RED;
        }
        dist += next_pos - current_pos;
        current_pos = next_pos;
    }
    dist
}

fn part2(input: &str) -> u64 {
    // Create a hashmap of the number of times each color shows up
    let mut colors: HashMap<u64, u64> = HashMap::new();
    for char in input.chars() {
        let pos = match char {
            'r' => RED,
            'o' => ORANGE,
            'y' => YELLOW,
            'g' => GREEN,
            'b' => BLUE,
            'v' => VIOLET,
            _ => panic!("Invalid char")
        };
        *colors.entry(pos).or_insert(0) += 1;
    }

    let mut dist = 0;
    let mut current_pos = RED;
    while colors.values().sum::<u64>() != 0 {
        // Iterate through k, where k is the number of moves below a full "rotation".
        // Eg from Red to Violet, k = 1. From Red to Orange, k = 5
        // This will add (Violet + 1) * (n - 1) + (Violet + 1 - k) to distance.
        for k in 0..=5 {
            // Wrapping subtraction
            let next_color = if current_pos < k {
                VIOLET + 1 - k
            } else {
                current_pos - k
            };
            let color_insts_remaining = colors.entry(next_color).or_insert(0);
            if *color_insts_remaining != 0 {
                current_pos = next_color;
                dist += (*color_insts_remaining - 1) * (VIOLET + 1) + VIOLET + 1 - k;
                *color_insts_remaining = 0;
                break
            }
        }
    }
    dist
}

pub(crate) fn main() -> Result<(), Box<dyn std::error::Error>> {
    aoc2026::run(2, part1, part2)
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = include_str!("../../inputs/day02-example.txt");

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
