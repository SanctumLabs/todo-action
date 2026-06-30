use std::io::{BufWriter, Write};

/// Writes a summary of the number of TODOs found to the given file.
pub fn write_summary(file: impl Write, count: usize) -> anyhow::Result<()> {
    let mut out = BufWriter::new(file);
    write!(&mut out, "Number of TODOs: {}", count)?;
    Ok(())
}

/// Writes a summary of the number of TODOs found to the given file.
pub fn write_output(file: impl Write, count: usize) -> anyhow::Result<()> {
    let mut out = BufWriter::new(file);
    writeln!(&mut out, "count{count}")?;
    Ok(())
}
