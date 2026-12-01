use criterion::Criterion;
use std::{
    collections::hash_map::DefaultHasher,
    env,
    error::Error,
    fmt::Display,
    hash::{Hash, Hasher},
    hint::black_box,
    io::{self, Write},
    path::{Path, PathBuf},
    time::{Duration, Instant},
};

/// Run selected parts once, or benchmark them with Criterion using `--bench`.
pub fn run<A: Display, B: Display>(
    day: u8,
    part1: impl Fn(&str) -> A,
    part2: impl Fn(&str) -> B,
) -> Result<(), Box<dyn Error>> {
    run_with_args(
        day,
        Path::new(env!("CARGO_MANIFEST_DIR")),
        part1,
        part2,
        env::args().skip(1),
    )
}

#[derive(Debug)]
struct Options {
    path: PathBuf,
    part: String,
    benchmark: bool,
    measurement_ms: u64,
}

fn parse_options(
    day: u8,
    root: &Path,
    mut args: impl Iterator<Item = String>,
) -> Result<Option<Options>, Box<dyn Error>> {
    let mut options = Options {
        path: root.join(format!("inputs/day{day:02}.txt")),
        part: String::from("both"),
        benchmark: false,
        measurement_ms: 1000,
    };
    let mut explicit_measurement = false;

    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--example" => options.path = root.join(format!("inputs/day{day:02}-example.txt")),
            "--input" => options.path = args.next().ok_or("--input requires a file path")?.into(),
            "--part" => {
                options.part = args.next().ok_or("--part requires 1, 2, or both")?;
                if !matches!(options.part.as_str(), "1" | "2" | "both") {
                    return Err("--part requires 1, 2, or both".into());
                }
            }
            "--bench" => options.benchmark = true,
            "--bench-ms" => {
                options.measurement_ms = args
                    .next()
                    .ok_or("--bench-ms requires a positive integer")?
                    .parse()
                    .map_err(|_| "--bench-ms requires a positive integer")?;
                if options.measurement_ms == 0 {
                    return Err("--bench-ms requires a positive integer".into());
                }
                explicit_measurement = true;
            }
            "--help" | "-h" => return Ok(None),
            _ => return Err(format!("Unknown argument: {arg}. Use --help for usage.").into()),
        }
    }
    if explicit_measurement && !options.benchmark {
        return Err("--bench-ms requires --bench".into());
    }
    Ok(Some(options))
}

fn run_with_args<A: Display, B: Display>(
    day: u8,
    root: &Path,
    part1: impl Fn(&str) -> A,
    part2: impl Fn(&str) -> B,
    args: impl Iterator<Item = String>,
) -> Result<(), Box<dyn Error>> {
    let Some(options) = parse_options(day, root, args)? else {
        println!(
            "Usage: day{day:02} [--example | --input PATH] [--part 1|2|both] \
             [--bench [--bench-ms N]]"
        );
        println!(
            "--bench: Criterion benchmark; --bench-ms: measurement target per part (default 1000)."
        );
        return Ok(());
    };
    let input = std::fs::read_to_string(&options.path).map_err(|error| {
        io::Error::new(error.kind(), format!("{}: {error}", options.path.display()))
    })?;

    let mut output = PathBuf::new();
    let mut criterion = options.benchmark.then(|| {
        // Input-specific directories keep real, example, and custom baselines separate.
        let mut hash = DefaultHasher::new();
        input.hash(&mut hash);
        output = root
            .join("target/criterion")
            .join(format!("{:016x}", hash.finish()));
        // Configure programmatically: Criterion must not parse the runner's CLI flags.
        Criterion::default()
            .without_plots()
            .sample_size(30)
            .warm_up_time(Duration::from_millis(100))
            .measurement_time(Duration::from_millis(options.measurement_ms))
            .output_directory(&output)
    });

    let mut total_mean_ns = 0.0;
    if options.part != "2" {
        total_mean_ns += run_part(day, 1, &input, part1, &mut criterion, &output)?.unwrap_or(0.0);
    }
    if options.part != "1" {
        total_mean_ns += run_part(day, 2, &input, part2, &mut criterion, &output)?.unwrap_or(0.0);
    }
    if let Some(criterion) = criterion {
        criterion.final_summary();
        if env::var_os("AOC_ALL_CHILD_DAY").is_none() {
            println!(
                "Total benchmark mean: {:.3?}",
                Duration::from_secs_f64(total_mean_ns / 1e9)
            );
        }
    }
    Ok(())
}

fn run_part<T: Display>(
    day: u8,
    number: u8,
    input: &str,
    part: impl Fn(&str) -> T,
    criterion: &mut Option<Criterion>,
    output: &Path,
) -> Result<Option<f64>, Box<dyn Error>> {
    let start = Instant::now();
    let answer = part(input);
    let elapsed = start.elapsed();
    println!("Part {number}: {answer} ({elapsed:?})");
    // The initial answer and its formatting are outside Criterion's timed loop.
    drop(answer);
    if let Some(criterion) = criterion {
        let estimates = output.join(format!("day{day:02}_part{number}/new/estimates.json"));
        // Never reuse an earlier run's estimate if Criterion fails to save this one.
        match std::fs::remove_file(&estimates) {
            Ok(()) => {}
            Err(error) if error.kind() == io::ErrorKind::NotFound => {}
            Err(error) => return Err(error.into()),
        }
        criterion.bench_function(&format!("day{day:02}/part{number}"), |bencher| {
            bencher.iter(|| black_box(part(black_box(input))));
        });
        let value: serde_json::Value = serde_json::from_reader(std::fs::File::open(estimates)?)?;
        let mean_ns = value
            .pointer("/mean/point_estimate")
            .and_then(serde_json::Value::as_f64)
            .filter(|mean| mean.is_finite() && *mean >= 0.0)
            .ok_or("Criterion did not produce a valid mean estimate")?;
        if env::var_os("AOC_ALL_CHILD_DAY").is_some() {
            // Consumed by the all-days parent without displaying the private record.
            println!("__AOC_BENCH_MEAN_NS__={mean_ns}");
            io::stdout().flush()?;
        }
        return Ok(Some(mean_ns));
    }
    Ok(None)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{
        cell::Cell,
        fmt, fs,
        sync::atomic::{AtomicU64, Ordering},
    };

    static NEXT_DIRECTORY: AtomicU64 = AtomicU64::new(0);

    struct Project(PathBuf);

    impl Project {
        fn new() -> Self {
            let path = env::temp_dir().join(format!(
                "aoc-runner-{}-{}",
                std::process::id(),
                NEXT_DIRECTORY.fetch_add(1, Ordering::Relaxed)
            ));
            fs::create_dir_all(path.join("inputs")).unwrap();
            Self(path)
        }
    }

    impl Drop for Project {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    fn args(values: &[&str]) -> impl Iterator<Item = String> {
        values.iter().map(|value| value.to_string())
    }

    #[test]
    fn ordinary_run_preserves_input_and_calls_each_part_once() {
        let project = Project::new();
        fs::write(project.0.join("inputs/day01.txt"), "  input\n\n").unwrap();
        let calls1 = Cell::new(0);
        let calls2 = Cell::new(0);
        run_with_args(
            1,
            &project.0,
            |input| {
                assert_eq!(input, "  input\n\n");
                calls1.set(calls1.get() + 1);
                42
            },
            |_| {
                calls2.set(calls2.get() + 1);
                "a different return type"
            },
            args(&[]),
        )
        .unwrap();
        assert_eq!((calls1.get(), calls2.get()), (1, 1));
    }

    #[test]
    fn selected_part_uses_example_input_and_skips_unfinished_part() {
        let project = Project::new();
        fs::write(project.0.join("inputs/day02-example.txt"), "example").unwrap();
        run_with_args(
            2,
            &project.0,
            |_| -> u64 { panic!("part one should not run") },
            |input| {
                assert_eq!(input, "example");
                123
            },
            args(&["--example", "--part", "2"]),
        )
        .unwrap();
    }

    #[test]
    fn invalid_benchmark_options_fail_before_loading_input() {
        for values in [
            vec!["--bench", "--bench-ms"],
            vec!["--bench", "--bench-ms", "0"],
            vec!["--bench", "--bench-ms", "-1"],
            vec!["--bench", "--bench-ms", "not-a-number"],
            vec!["--bench-ms", "20"],
        ] {
            let error = parse_options(1, Path::new("missing"), args(&values)).unwrap_err();
            assert!(error.to_string().contains("--bench-ms"), "{error}");
        }
    }

    #[test]
    fn help_needs_no_input_or_solver_calls() {
        run_with_args(
            1,
            Path::new("missing"),
            |_| -> u64 { panic!("part one should not run") },
            |_| -> u64 { panic!("part two should not run") },
            args(&["--help"]),
        )
        .unwrap();
    }

    #[test]
    fn benchmark_repeats_solver_without_rereading_or_reformatting() {
        struct Answer<'a>(&'a Cell<u64>);
        impl Display for Answer<'_> {
            fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                self.0.set(self.0.get() + 1);
                write!(f, "42")
            }
        }

        let project = Project::new();
        let input_path = project.0.join("custom input.txt");
        fs::write(&input_path, "custom input").unwrap();
        let calls = Cell::new(0_u64);
        let formats = Cell::new(0_u64);
        run_with_args(
            1,
            &project.0,
            |input| {
                assert_eq!(input, "custom input");
                if calls.get() == 0 {
                    fs::remove_file(&input_path).unwrap();
                }
                calls.set(calls.get() + 1);
                Answer(&formats)
            },
            |_| -> u64 { panic!("unselected part should not run") },
            args(&[
                "--input",
                input_path.to_str().unwrap(),
                "--part",
                "1",
                "--bench",
                "--bench-ms",
                "1",
            ]),
        )
        .unwrap();
        assert!(
            calls.get() > 1,
            "Criterion should invoke the solver repeatedly"
        );
        assert_eq!(formats.get(), 1, "answers should only be formatted once");
        assert!(project.0.join("target/criterion").is_dir());
    }
}
