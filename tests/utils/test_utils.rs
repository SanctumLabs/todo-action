use std::io::Write;
use std::fs::File;
use std::io::BufWriter;
use std::path::Path;

pub (crate) fn mock_file(path: impl AsRef<Path>, text: &str) -> anyhow::Result<()> {
    let file = File::create(path)?;
    let mut out = BufWriter::new(file);
    writeln!(&mut out, "{text}")?;
    Ok(())
}
