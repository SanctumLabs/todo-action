use std::fs::{read_dir, File};
use std::{env};
use std::io::{BufRead, BufReader};
use std::path::Path;


fn main() -> anyhow::Result<()> {
    let workspace = env::var("GITHUB_WORKSPACE")?;
    let count = process_dir(workspace)?;
    print!("Number of TODOs: {count}");
    Ok(())
}

fn process_dir(dir_path: impl AsRef<Path>) ->anyhow::Result<usize> {
    let path = dir_path.as_ref();
    let entries = read_dir(path)?;

    let mut count = 0;
    for entry in entries.filter_map(Result::ok) {
        let Ok(ft) = entry.file_type() else { continue };

        if ft.is_dir() {
            count += process_dir(path.join(entry.file_name()))?;
        } else if ft.is_file() {
            count += process_file(path.join(entry.file_name()))?;
        }
    }

    Ok(count)
}

fn process_file(file_path: impl AsRef<Path>) -> anyhow::Result<usize> {
    let file = File::open(file_path)?;
    let buffered_reader = BufReader::new(file);
    let mut count = 0;
    for line in buffered_reader.lines().filter_map(Result::ok) {
        count += process_line(&line);
    }

    Ok(count)
}

fn process_line(line: &str) -> usize {
    if line.contains("TODO") {
        1
    } else {
        0
    }
}
