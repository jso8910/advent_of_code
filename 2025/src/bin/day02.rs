fn part1(input: &str) -> u64 {
    let ranges: Vec<(u64, u64)> = input
        .trim()
        .split(',')
        .map(|s| {
            let (lower, upper) = s
                .split_once('-')
                .expect("expected a range like 123-456");

            (
                lower.parse().expect("invalid lower bound"),
                upper.parse().expect("invalid upper bound"),
            )
        })
        .collect();

    let mut invalid: Vec<u64> = vec![];
    for (lower, upper) in ranges {
        for i in lower..=upper {
            let digits = i.ilog10() + 1;
            // If there are an odd number of digits, the number cannot be two numbers repeated
            if digits % 2 != 0 { continue; }
            let half_digits = digits / 2;
            let divisor = 10u64.pow(half_digits);
            let lower_half = i % divisor;
            // Strictly, this is i / 10.pow(digits - half_digits), but since half_digits % 2 = 0,
            // digits - half_digits = half_digits
            let upper_half = i / divisor;
            if lower_half == upper_half {
                invalid.push(i);
            }
        }
    }
    invalid.iter().sum()
}

fn part2(input: &str) -> u64 {
    let ranges: Vec<(u64, u64)> = input
        .trim()
        .split(',')
        .map(|s| {
            let (lower, upper) = s
                .split_once('-')
                .expect("expected a range like 123-456");

            (
                lower.parse().expect("invalid lower bound"),
                upper.parse().expect("invalid upper bound"),
            )
        })
        .collect();

    let mut invalid: Vec<u64> = vec![];
    for (lower, upper) in ranges {
        for i in lower..=upper {
            let digits = i.ilog10() + 1;
            let half_digits = digits / 2;
            for num_digits in 1..=half_digits {
                // the number of digits cannot evenly fit into the number
                if digits % num_digits != 0 { continue; }
                // Attempt to reconstruct the number by repeating the lowest N digits digits/N times
                let divisor = 10u64.pow(num_digits);
                let lower_digits = i % divisor;
                let new_number = (0..(digits/num_digits))
                    .fold(0, |acc, x| acc + lower_digits * divisor.pow(x));
                if new_number == i {
                    invalid.push(i);
                    break;
                }
            }
        }
    }
    invalid.iter().sum()
}

pub(crate) fn main() -> Result<(), Box<dyn std::error::Error>> {
    aoc2025::run(2, part1, part2)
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
