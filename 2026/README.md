# Advent of Code

Create a day, then add your puzzle input and implement the two functions:

```sh
./new-day.sh 1
cargo run --bin day01 -- --part 1
cargo run --bin day01 -- --example --part 1
cargo run --release --bin day01
cargo run --bin day01 -- --input /path/to/input.txt --part 2
```

Run all existing days with `cargo run --release` (the default binary), or
explicitly with `cargo run --release --bin all`. Options are forwarded to
each day, for example `cargo run --release -- --example --part 1`.
New `src/bin/dayNN.rs` files (or `src/bin/dayNN/main.rs`) are discovered at
build time without a registry to edit. Each day runs in a separate process;
a failure is reported and the remaining days still run. The command exits
unsuccessfully if any day fails. Keep the scaffold's `pub(crate) fn main` signature when
adding days. Use `--bin dayNN` to run an individual day.

Benchmark selected parts with Criterion, keeping the same daily functions:

```sh
cargo run --release --bin day01 -- --bench
cargo run --release --bin day01 -- --example --part 1 --bench --bench-ms 500
cargo run --release -- --bench
```

`--bench` prints each selected answer once, then measures repeated solver
calls. File loading, answer formatting, and process startup are excluded;
parsing inside a solver and dropping its returned value are included.
Solutions should produce the same result each time without side effects.
Criterion handles warmup, sampling, confidence intervals, and comparisons
with previous runs. The default is 100 ms warmup, 30 samples, and a 1000 ms
measurement target per part. `--bench-ms N` requires `--bench` and a positive
integer; it changes the measurement target. Slow solvers may take longer
to collect enough samples. Use release builds for useful comparisons.
Results are saved under `target/criterion/<input-hash>/`, so
benchmarks on different input contents have separate baselines. Plotting
and Criterion's optional default features are disabled to keep dependencies
smaller. These commands use `cargo run`; there is no separate benchmark
registration or `cargo bench` target to maintain.

A benchmark run prints `Total benchmark mean`: the sum of Criterion's mean
time per call for the parts completed in that invocation. The all-days
runner combines completed parts across days, even if a later part fails.
This total excludes warmup, repeated sampling, and process startup time.

Release builds use optimization level 3, fat LTO, one codegen unit, and
abort-on-panic. Panics terminate immediately without unwinding or running
stack destructors. `.cargo/config.toml` targets the build machine's CPU in
all profiles; rebuild on other machines rather than distributing binaries.
Run Cargo from this year directory so it loads that config. These settings
favor runtime speed over build time; benchmark individual solutions to
measure the benefit.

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
