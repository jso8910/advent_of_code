use std::collections::HashSet;

fn num(v: u64, a: u64) -> u64 {
    v * 10 + a
}

fn times(v: u64, a: u64) -> u64 {
    v * a
}

fn div(v: u64, a: u64) -> u64 {
    v / a
}

fn repl(mut v: u64, a: u64, b: u64) -> u64 {
    let mut v_temp = v;
    let mut pow = 1;
    if v == 0 && a == 0 {
        return b;
    }
    while v_temp != 0 {
        if v_temp % 10 == a {
            v = (v as i64 + pow * (b as i64 - a as i64)) as u64;
        }
        v_temp /= 10;
        pow *= 10;
    }
    v
}

fn oct(mut v: u64) -> u64 {
    let mut new = 0;
    let mut pow = 1;
    while v != 0 {
        new += pow * (v % 8);
        pow *= 10;
        v /= 8;
    }
    new
}

fn bksp(v: u64) -> u64 {
    v / 10
}

fn run_button(button: &str, v: u64) -> u64 {
    let btn_bytes = button.as_bytes();
    if btn_bytes[1] == b'*' {
        let amount = button[2..button.len() - 1].parse::<u64>().unwrap();
        return times(v, amount);
    } else if btn_bytes[1] == b'/' {
        let amount = button[2..button.len() - 1].parse::<u64>().unwrap();
        return div(v, amount);
    } else if button.get(2..=3) == Some("->") {
        let a = button[1..=1].parse::<u64>().unwrap();
        let b = button[4..=4].parse::<u64>().unwrap();
        return repl(v, a, b);
    } else if button == "[oct]" {
        return oct(v);
    } else if button == "[bksp]" {
        return bksp(v);
    } else {
        let amount = button[1..button.len() - 1].parse::<u64>().unwrap();
        return num(v, amount);
    }
}

fn part1(input: &str) -> u64 {
    let moves: Vec<_> = input.split(" ")
        .collect();

    let mut numbers: [HashSet<u64>; 4] = [HashSet::from([0]), HashSet::new(), HashSet::new(), HashSet::new()];
    for step in 1..=3 {
        let mut starting_nums = numbers[step-1].clone();
        while !starting_nums.is_empty() {
            let num = starting_nums.iter().next().unwrap().clone();
            starting_nums.remove(&num);
            for m in moves.iter() {
                numbers[step].insert(run_button(m, num));
            }
        }
    }
    return numbers.into_iter().flatten().collect::<HashSet<_>>().iter().sum();
}

fn run_button_part2(button: &str, v: u64) -> usize {
    let res = run_button(button, v);
    if res > 9999 {
        return v as usize;
    }
    return res as usize;
}

fn part2(input: &str) -> u64 {
    let moves: Vec<_> = input.split(" ")
        .collect();

    let mut numbers = [false; 10000];
    numbers[0] = true;
    let mut new_nums: Vec<_> = vec![0];

    while let Some(num) = new_nums.pop() {
        for m in moves.iter() {
            let next = run_button_part2(m, num as u64);
            if !numbers[next] {
                new_nums.push(next);
                numbers[next] = true;
            }
        }
    }
    return numbers.iter().enumerate().filter_map(|(idx, visited)| if *visited { Some(idx) } else { None }).sum::<usize>() as u64;
}

pub(crate) fn main() -> Result<(), Box<dyn std::error::Error>> {
    aoc2026::run(5, part1, part2)
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = include_str!("../../inputs/day05-example.txt");

    #[test]
    fn example_part1() {
        assert_eq!(oct(123), 173);
        assert_eq!(oct(oct(123)), 255);
        assert_eq!(repl(808, 8, 1), 101);
    }

    #[test]
    #[ignore = "Add example input and expected answer, then remove this attribute"]
    fn example_part2() {
        assert_eq!(part2(EXAMPLE), 0); // Replace 0 with the expected answer.
    }
}
