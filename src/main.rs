mod utils;

use std::{env};
use std::path::PathBuf;

fn main() -> anyhow::Result<()> {
    let workspace = env::var("GITHUB_WORKSPACE")?;
    let count = utils::dir_processor::process_dir(workspace, PathBuf::new())?;
    print!("::notice title=TODO::Count: {count}");
    Ok(())
}
