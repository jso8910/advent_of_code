fn works_for_length(barcode: &str, length: usize) -> bool {
    // For each i 0..length, check barcode[k] where k % length == i
    // If there are more than two non wildcards, we have an issue
    let bytes = barcode.as_bytes();
    for i in 0..length {
        let mut first_color = None;
        for k in (i..barcode.len()).step_by(length) {
            let color = bytes[k];
            if color != b'?' && first_color == None {
                first_color = Some(color);
            } else if color != b'?' && first_color != Some(color) {
                return false;
            }
        }
    }
    return true;
}

fn part1(input: &str) -> u64 {
    let barcodes: Vec<_> = input.lines().collect();
    let mut min_insts = 0;
    for barcode in barcodes.iter() {
        for len in 1..=barcode.len() {
            if works_for_length(barcode, len) {
                min_insts += len as u64;
                break;
            }
        }
    }

    min_insts
}

fn part2(input: &str) -> u64 {
    let barcode = input.replace(['\r', '\n'], "");
    for len in 1..=barcode.len() {
        if works_for_length(&barcode, len) {
            return len as u64;
        }
    }
    // This is unreachable but i guess i need it
    return barcode.len() as u64;
}

pub(crate) fn main() -> Result<(), Box<dyn std::error::Error>> {
    aoc2026::run(4, part1, part2)
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = include_str!("../../inputs/day04-example.txt");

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
