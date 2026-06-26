use std::path::Path;
use crate::utils::constants::TODO;

pub fn process_line(path: impl AsRef<Path>, lineno: usize, line: &str) -> usize {
    if let Some(col) = line.find(TODO) {
        let (_, msg) = line.split_at(col + TODO.len());
        println!("::notice file={}, line={}, col={}, title={TODO}::{}",
                 path.as_ref().to_string_lossy(),
                 lineno + 1,
                 col + 1,
                 msg.trim()
        );
        return 1;
    }
    0
}
