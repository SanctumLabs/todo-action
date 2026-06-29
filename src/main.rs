mod utils;

use std::{env};
use std::fs::File;
use std::path::PathBuf;
use todo_action::utils::summary_util::write_summary;
use todo_action::utils::dir_processor::process_dir;

fn main() -> anyhow::Result<()> {
    let workspace = env::var("GITHUB_WORKSPACE")?;

    let mut dir = PathBuf::new();
    let mut summary = false;
    // Parse arguments and skip the first element. The first element is the path to the executable.
    for arg in std::env::args().skip(1) {
        match arg.split_once("=") {
            Some(("--dir", value)) => dir = value.into(),
            Some(("--summary", value)) => summary = value == "true",
            _ => {
                println!("::debug title=TODO::Invalid argument: {}; ignoring...", arg);
            },
        }
    }
    let count = process_dir(workspace, dir)?;
    print!("::notice title=TODO::Count: {count}");

    if summary {
        let step_summary = env::var("GITHUB_STEP_SUMMARY")?;
        let file = File::options()
            .create(true)
            .append(true)
            .open(step_summary)?;

        write_summary(file, count)?;
    }

    Ok(())
}
