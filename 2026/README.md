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
