#!/usr/bin/env bash
set -euo pipefail

usage() {
    echo "Usage: $0 YEAR"
    echo "Create a Rust Advent of Code project next to this script. Existing files are kept."
}

if [[ $# -eq 1 && ( $1 == --help || $1 == -h ) ]]; then
    usage
    exit 0
fi
if [[ $# -ne 1 || ! $1 =~ ^[0-9]{4}$ ]] || (( 10#$1 < 2015 )); then
    usage >&2
    exit 1
fi

base_dir=$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")" && pwd)
year=$1
year_dir="$base_dir/$year"
day_template="$base_dir/templates/new-day.sh"
if [[ ! -f $day_template ]]; then
    echo "Missing day script template: $day_template" >&2
    exit 1
fi
mkdir -p -- "$year_dir/src/bin" "$year_dir/inputs"

# Consume the heredoc even when keeping an existing file.
write_file() {
    local path=$1
    if [[ -e $path || -L $path ]]; then
        cat > /dev/null
        echo "Kept $path"
    else
        cat > "$path"
        echo "Created $path"
    fi
}

write_file "$year_dir/Cargo.toml" <<EOF
[package]
name = "aoc$year"
version = "0.1.0"
edition = "2024"

[dependencies]
EOF

write_file "$year_dir/.gitignore" <<'EOF'
/target/
/inputs/*.txt
/.env
EOF

write_file "$year_dir/src/lib.rs" <<'EOF'
use std::{env, error::Error, fmt::Display, io, path::PathBuf, time::Instant};

/// Load input and run either or both puzzle parts, measuring solution time.
pub fn run<A: Display, B: Display>(
    day: u8,
    part1: impl FnOnce(&str) -> A,
    part2: impl FnOnce(&str) -> B,
) -> Result<(), Box<dyn Error>> {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let mut path = root.join(format!("inputs/day{day:02}.txt"));
    let mut part = String::from("both");
    let mut args = env::args().skip(1);

    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--example" => path = root.join(format!("inputs/day{day:02}-example.txt")),
            "--input" => path = args.next().ok_or("--input requires a file path")?.into(),
            "--part" => {
                part = args.next().ok_or("--part requires 1, 2, or both")?;
                if !matches!(part.as_str(), "1" | "2" | "both") {
                    return Err("--part requires 1, 2, or both".into());
                }
            }
            "--help" | "-h" => {
                println!("Usage: day{day:02} [--example | --input PATH] [--part 1|2|both]");
                return Ok(());
            }
            _ => return Err(format!("Unknown argument: {arg}. Use --help for usage.").into()),
        }
    }

    let input = std::fs::read_to_string(&path)
        .map_err(|error| io::Error::new(error.kind(), format!("{}: {error}", path.display())))?;

    if part != "2" {
        let start = Instant::now();
        let answer = part1(&input);
        let elapsed = start.elapsed();
        println!("Part 1: {answer} ({elapsed:?})");
    }
    if part != "1" {
        let start = Instant::now();
        let answer = part2(&input);
        let elapsed = start.elapsed();
        println!("Part 2: {answer} ({elapsed:?})");
    }
    Ok(())
}
EOF

if [[ -e "$year_dir/new-day.sh" || -L "$year_dir/new-day.sh" ]]; then
    echo "Kept $year_dir/new-day.sh"
else
    cp -- "$day_template" "$year_dir/new-day.sh"
    chmod +x -- "$year_dir/new-day.sh"
    echo "Created $year_dir/new-day.sh"
fi

write_file "$year_dir/README.md" <<'EOF'
# Advent of Code

Create a day, then add your puzzle input and implement the two functions:

```sh
./new-day.sh 1
cargo run --bin day01 -- --part 1
cargo run --bin day01 -- --example --part 1
cargo run --release --bin day01
cargo run --bin day01 -- --input /path/to/input.txt --part 2
```

Puzzle input goes in `inputs/day01.txt`; examples go in
`inputs/day01-example.txt`. Both are ignored by Git. Input whitespace is
preserved. Default input paths work regardless of your current directory;
explicit relative `--input` paths are relative to your current directory.

Each new day contains two `todo!()` functions. Use `--part 1` while part two
is unfinished. Adjust the return types to suit the puzzle. The shared runner
accepts any return type implementing `Display` and prints execution time
separately for each part, excluding input loading.

Example tests start ignored. Fill in the expected answers and example input,
then remove the corresponding `#[ignore]` attributes:

```sh
cargo test --bin day01
cargo test
cargo fmt
```

Shared utilities can go in `src/lib.rs`. Dependencies go in `Cargo.toml`.
Commit `Cargo.lock` for reproducible builds. Running the setup scripts again
preserves existing files. The day script supports days 1 through 25; create
only the days offered by your year's event.
EOF

printf '\nReady. Next:\n  cd %q\n  ./new-day.sh 1\n' "$year_dir"
