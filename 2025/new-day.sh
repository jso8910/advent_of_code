#!/usr/bin/env bash
set -euo pipefail

usage() {
    echo "Usage: $0 DAY"
    echo "Create a Rust solution and input files for day 1 through 25. Existing files are kept."
}

if [[ $# -eq 1 && ( $1 == --help || $1 == -h ) ]]; then
    usage
    exit 0
fi
if [[ $# -ne 1 || ! $1 =~ ^[0-9]{1,2}$ ]]; then
    usage >&2
    exit 1
fi
day=$((10#$1))
if (( day < 1 || day > 25 )); then
    usage >&2
    exit 1
fi
printf -v padded_day '%02d' "$day"

project_dir=$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")" && pwd)
if [[ ! -f "$project_dir/Cargo.toml" ]]; then
    echo "Run the copy of this script in a year created by new-year.sh." >&2
    exit 1
fi
crate_name=$(sed -n 's/^name = "\(aoc[0-9][0-9][0-9][0-9]\)"$/\1/p' "$project_dir/Cargo.toml")
if [[ ! $crate_name =~ ^aoc[0-9]{4}$ ]]; then
    echo "Expected a package named aocYEAR in $project_dir/Cargo.toml." >&2
    exit 1
fi
mkdir -p -- "$project_dir/src/bin" "$project_dir/inputs"
source_file="$project_dir/src/bin/day$padded_day.rs"
if [[ -e $source_file || -L $source_file ]]; then
    echo "Kept $source_file"
else
    cat > "$source_file" <<EOF
fn part1(_input: &str) -> u64 {
    todo!()
}

fn part2(_input: &str) -> u64 {
    todo!()
}

pub(crate) fn main() -> Result<(), Box<dyn std::error::Error>> {
    $crate_name::run($day, part1, part2)
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = include_str!("../../inputs/day$padded_day-example.txt");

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
EOF
    echo "Created $source_file"
fi

for input_file in \
    "$project_dir/inputs/day$padded_day.txt" \
    "$project_dir/inputs/day$padded_day-example.txt"; do
    if [[ -e $input_file || -L $input_file ]]; then
        echo "Kept $input_file"
    else
        : > "$input_file"
        echo "Created $input_file"
    fi
done

printf '\nReady. From %s:\n' "$project_dir"
printf '  cargo test --bin day%s\n' "$padded_day"
printf '  cargo run --bin day%s -- --example --part 1\n' "$padded_day"
