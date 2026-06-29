mod utils;

use std::{env};
use std::path::PathBuf;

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
    let count = utils::dir_processor::process_dir(workspace, PathBuf::new())?;
    print!("::notice title=TODO::Count: {count}");
    Ok(())
}
