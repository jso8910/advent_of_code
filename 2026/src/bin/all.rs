use std::{
    env,
    error::Error,
    io::{BufRead, BufReader, Write},
    process::{Command, Stdio},
    time::Duration,
};

type Day = (&'static str, fn() -> Result<(), Box<dyn Error>>);
const CHILD_DAY: &str = "AOC_ALL_CHILD_DAY";

// The generated registry links day modules through their crate-visible mains.
include!(concat!(env!("OUT_DIR"), "/all_days.rs"));

fn main() -> Result<(), Box<dyn Error>> {
    if let Some(name) = env::var_os(CHILD_DAY) {
        let (_, run) = DAYS
            .iter()
            .find(|(day, _)| name == *day)
            .ok_or("Unknown day selected by the all-days runner")?;
        return run();
    }

    let args: Vec<_> = env::args_os().skip(1).collect();
    if args.iter().any(|arg| arg == "--help" || arg == "-h") {
        println!(
            "Usage: all [--example | --input PATH] [--part 1|2|both] \
             [--bench [--bench-ms N]]"
        );
        println!("Run every dayNN binary in order, forwarding options to each day.");
        println!("A failed day is reported; the remaining days still run.");
        return Ok(());
    }
    if DAYS.is_empty() {
        println!("No days found. Create one with ./new-day.sh DAY.");
        return Ok(());
    }

    let executable = env::current_exe()?;
    let mut failures = 0;
    let mut total_mean_ns = 0.0;
    let mut benchmarks = 0;
    for (name, _) in DAYS {
        println!("=== {name} ===");
        std::io::stdout().flush()?;
        // Reusing this executable avoids extra Cargo builds and isolates aborts.
        match Command::new(&executable)
            .args(&args)
            .env(CHILD_DAY, name)
            .stdout(Stdio::piped())
            .spawn()
        {
            Ok(mut child) => {
                let stdout = child.stdout.take().ok_or("Missing child output stream")?;
                for line in BufReader::new(stdout).lines() {
                    let line = line?;
                    if let Some(value) = line.strip_prefix("__AOC_BENCH_MEAN_NS__=") {
                        let mean: f64 = value.parse()?;
                        if !mean.is_finite() || mean < 0.0 {
                            return Err("Invalid child benchmark mean".into());
                        }
                        total_mean_ns += mean;
                        benchmarks += 1;
                    } else {
                        println!("{line}");
                        std::io::stdout().flush()?;
                    }
                }
                let status = child.wait()?;
                if !status.success() {
                    failures += 1;
                    eprintln!("{name} failed ({status})");
                }
            }
            Err(error) => {
                failures += 1;
                eprintln!("Could not run {name}: {error}");
            }
        }
        println!();
    }
    if benchmarks != 0 {
        println!(
            "Total benchmark mean: {:.3?}",
            Duration::from_secs_f64(total_mean_ns / 1e9)
        );
    }
    if failures != 0 {
        return Err(format!("{failures} of {} days failed", DAYS.len()).into());
    }
    Ok(())
}
