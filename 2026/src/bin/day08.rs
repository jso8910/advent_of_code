use itertools::Itertools;

#[derive(Default, Debug)]
struct PasswordGen {
    password: String,
    start: i64,
    len: i64,
    num_extensions: usize
}

impl PasswordGen {
    pub fn extend(&mut self) {
        let n = self.num_extensions;
        let chars = &self.password[(n-1)..(2*n-1)];
        self.num_extensions += 1;
        self.password.push_str(&chars.chars().rev().collect::<String>());
    }

    pub fn origin_index(&self, index: i64) -> i64 {
        let n = ((1f64 + 8.0*(index as f64 - self.password.len() as f64)).sqrt()/2.0).round() as i64;
        return -index + 2*n - 2 + n*(n-1)/2 + self.password.len() as i64
    }
}

fn part1(input: &str) -> String {
    let (seed, start, len) = input.lines()
        .map(|l| {
            match l.split_whitespace().collect::<Vec<_>>().as_slice() {
                ["Seed:", s] => *s,
                ["Password", "start:", s] => s,
                ["Password", "length:", s] => s,
                _ => panic!("Invalid input line!")
            }
        })
        .collect_tuple().expect("Input must be 3 lines!");

    let start = start.parse().expect("Start isn't int");
    let len = len.parse().expect("len isn't int");
    let mut pwgen = PasswordGen {
        password: seed.to_string(),
        start,
        len,
        num_extensions: 1
    };

    while pwgen.password.len() < (pwgen.start + pwgen.len) as usize {
        pwgen.extend();
    }
    pwgen.password[(pwgen.start as usize - 1)..(pwgen.start + pwgen.len - 1) as usize].to_string()
}

fn part2(input: &str) -> String {
    let (seed, start, len) = input.lines()
        .map(|l| {
            match l.split_whitespace().collect::<Vec<_>>().as_slice() {
                ["Seed:", s] => *s,
                ["Password", "start:", s] => s,
                ["Password", "length:", s] => s,
                _ => panic!("Invalid input line!")
            }
        })
        .collect_tuple().expect("Input must be 3 lines!");

    let start: i64 = start.parse().expect("Start isn't int");
    let len = len.parse().expect("len isn't int");
    let pwgen = PasswordGen {
        password: seed.to_string(),
        start: start + 100000000000000,
        len,
        ..Default::default()
    };

    ((pwgen.start - 1)..(pwgen.start + pwgen.len - 1))
        .map(|i| {
            let mut x = i;
            while x >= pwgen.password.len() as i64 {
                x = pwgen.origin_index(x);
            }
            return pwgen.password.chars().nth(x as usize).expect("x should be less than seed length!");
        })
        .collect()
}

pub(crate) fn main() -> Result<(), Box<dyn std::error::Error>> {
    aoc2026::run(8, part1, part2)
}

#[cfg(test)]
mod tests {
    // use super::*;

    // const EXAMPLE: &str = include_str!("../../inputs/day08-example.txt");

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
