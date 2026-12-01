use std::{env, error::Error, fs, path::PathBuf};

fn main() -> Result<(), Box<dyn Error>> {
    // Watching the directory also detects days being added or removed.
    println!("cargo::rerun-if-changed=src/bin");
    let root = PathBuf::from(env::var("CARGO_MANIFEST_DIR")?);
    let mut days = Vec::new();

    for entry in fs::read_dir(root.join("src/bin"))? {
        let path = entry?.path();
        let name = if path.is_dir() {
            path.file_name()
        } else if path.extension().is_some_and(|extension| extension == "rs") {
            path.file_stem()
        } else {
            continue;
        };
        let Some(name) = name.and_then(|name| name.to_str()) else {
            continue;
        };
        if name.len() != 5
            || !name.starts_with("day")
            || !name.as_bytes()[3..].iter().all(u8::is_ascii_digit)
        {
            continue;
        }
        let source = if path.is_dir() {
            path.join("main.rs")
        } else {
            path.clone()
        };
        if source.is_file() {
            days.push((name.to_owned(), source));
        }
    }
    days.sort_by(|a, b| a.0.cmp(&b.0));

    let mut generated = String::new();
    for (name, path) in &days {
        generated.push_str(&format!(
            "mod {name} {{\n\
             include!({path:?});\n\
             pub(super) fn run() -> Result<(), Box<dyn std::error::Error>> {{ main() }}\n\
             }}\n"
        ));
    }
    generated.push_str("const DAYS: &[Day] = &[\n");
    for (name, _) in &days {
        generated.push_str(&format!("({name:?}, {name}::run),\n"));
    }
    generated.push_str("];\n");
    fs::write(
        PathBuf::from(env::var("OUT_DIR")?).join("all_days.rs"),
        generated,
    )?;
    Ok(())
}
