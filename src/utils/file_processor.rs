use std::fs::File;
use std::io::{BufRead, BufReader};
use std::path::Path;
use crate::utils::line_processor::process_line;

pub fn process_file(base: impl AsRef<Path>, file_path: impl AsRef<Path>) -> anyhow::Result<usize> {
    let base_dir = base.as_ref();
    let path = file_path.as_ref();
    let file = File::open(base_dir.join(path))?;
    
    let mut count = 0;
    let buffered_reader = BufReader::new(file);
    for (lineno, line) in buffered_reader
        .lines()
        .enumerate()
        .filter_map(|(lineno, line)| line.ok().map(|line| (lineno, line))) {
        count += process_line(path, lineno, &line);
    }

    Ok(count)
}
