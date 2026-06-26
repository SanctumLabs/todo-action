use std::fs::{read_dir};
use std::path::Path;
use crate::utils::file_processor::process_file;

pub fn process_dir(base: impl AsRef<Path>, dir_path: impl AsRef<Path>) -> anyhow::Result<usize> {
    let base_dir = base.as_ref();
    let path = dir_path.as_ref();
    let entries = read_dir(base_dir.join(path))?;

    let mut count = 0;
    for entry in entries.filter_map(Result::ok) {
        let Ok(ft) = entry.file_type() else { continue };

        if ft.is_dir() {
            count += process_dir(base_dir, path.join(entry.file_name()))?;
        } else if ft.is_file() {
            count += process_file(base_dir, path.join(entry.file_name()))?;
        }
    }

    Ok(count)
}
