mod utils;

use std::{env};


fn main() -> anyhow::Result<()> {
    let workspace = env::var("GITHUB_WORKSPACE")?;
    let count = utils::processor::process_dir(workspace)?;
    print!("Number of TODOs: {count}");
    Ok(())
}
