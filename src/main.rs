use std::env;

fn main() -> anyhow::Result<()> {
    let workspace = env::var("GITHUB_WORKSPACE")?;
    Ok(())
}