#[derive(Copy, Clone, Eq, PartialEq, Debug)]
enum Dir {
    L,
    R,
}
#[derive(Copy, Clone, Eq, PartialEq, Debug)]
struct Move {
    dir: Dir,
    times: i16,
}

fn parse(lines: &str) -> Vec<Move> {
    lines
        .lines()
        .filter(|l| !l.is_empty())
        .filter_map(|l| {
            let dir = match l.chars().next() {
                Some('L') => Some(Dir::L),
                Some('R') => Some(Dir::R),
                _ => None,
            }?;
            let times = l[1..].parse().ok()?;
            Some(Move { dir, times })
        })
        .collect()
}

fn part1(input: &str) -> u64 {
    let mut count = 0;
    let mut position = 50;
    for mov in parse(input) {
        let sign = if matches!(mov.dir, Dir::L) { -1 } else { 1 };
        position = (position + sign * mov.times).rem_euclid(100);
        count += (position == 0) as u64;
    }
    count
}

fn part2(input: &str) -> u64 {
    let mut count = 0;
    let mut position = 50;
    for mov in parse(input) {
        let sign = if matches!(mov.dir, Dir::L) { -1 } else { 1 };
        let pos_old = position;
        let mov_rem = mov.times % 100;
        let naive_pos = position + sign * mov_rem;
        let rem = naive_pos.rem_euclid(100);
        let div = mov.times.div_euclid(100);
        position = rem;
        // We get `div` moves from complete rotations plus potentially one extra zero
        let extra = match mov.dir {
            Dir::R => pos_old + mov_rem >= 100,
            // Dir::L => pos_old != 0 && mov_rem >= pos_old,
             Dir::L => pos_old != 0 && 0 >= pos_old - mov_rem,
        };
        count += div as u64 + if extra { 1 } else { 0 };
    }
    count
}

pub(crate) fn main() -> Result<(), Box<dyn std::error::Error>> {
    aoc2025::run(1, part1, part2)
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
