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
