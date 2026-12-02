use std::collections::HashSet;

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

    // First, we want to collect the set of number of digits.
    // We can do this by looking at ranges.
    let mut digits: HashSet<u8> = HashSet::new();
    for (lower, upper) in &ranges {
        let lower_digits = (lower.ilog10() + 1) as u8;
        let upper_digits = (upper.ilog10() + 1) as u8;
        digits.extend(lower_digits..=upper_digits);
    }

    // Now, we want to explore all possible numbers of lengths N / 2 where N is an even number in
    // digits, and see if that number repeated twice is included in some range
    let mut invalid: Vec<u64> = vec![];
    for n in digits.into_iter() {
        if n % 2 != 0 {
            continue;
        }
        // Bounds on numbers of length n/2
        let lower_bound = 10u64.pow((n/2-1) as u32);
        let upper_bound = 10u64.pow((n/2) as u32);
        for i in lower_bound..upper_bound {
            // We can also use the upper bound to concatenate two numbers 
            let num = i + i * upper_bound;
            for (range_lower, range_upper) in &ranges {
                if (*range_lower..=*range_upper).contains(&num) {
                    invalid.push(num);
                    break;
                }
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

    // First, we want to collect the set of number of digits.
    // We can do this by looking at ranges.
    let mut digits: HashSet<u8> = HashSet::new();
    for (lower, upper) in &ranges {
        let lower_digits = (lower.ilog10() + 1) as u8;
        let upper_digits = (upper.ilog10() + 1) as u8;
        digits.extend(lower_digits..=upper_digits);
    }

    // Now, we want to explore all possible numbers of length K between 1 and max(N) / 2 (where N are
    // numbers of digits). For each of those, we will repeat it N / K times for all N where N % K ==
    // 0 and see if it lies in some range.
    let mut invalid: HashSet<u64> = HashSet::new();
    for k in 1..=(digits.iter().max().expect("must have at least one range") / 2) {
        let lower_bound = 10u64.pow((k-1) as u32);
        let upper_bound = 10u64.pow(k as u32);
        for i in lower_bound..upper_bound {
            // Now iterate over the number of total digits we are targeting
            for n in digits.iter() {
                if n % k != 0 || *n == k {
                    continue;
                }
                // Get a number of length n by repeating i n/k times
                // The number is the sum of a geometric series
                // a1 = i
                // r = upper_bound
                // Sn = a1 (r^n - 1) / (r - 1)
                // n = n/k
                let num = i * (upper_bound.pow((n / k) as u32) - 1) / (upper_bound - 1);
                // Check all ranges to see if num is in one of them
                for (range_lower, range_upper) in &ranges {
                    if (*range_lower..=*range_upper).contains(&num) {
                        invalid.insert(num);
                        break;
                    }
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
