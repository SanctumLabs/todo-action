#[cfg(test)]
mod file_processor_tests {
    use std::fs::{File};
    use std::io::{BufWriter, Write as _};
    use std::path::Path;
    use tempfile::tempdir;
    use todo_action::utils::file_processor::process_file;

    fn mock_file(path: impl AsRef<Path>, text: &str) -> anyhow::Result<()> {
        let file = File::create(path)?;
        let mut out = BufWriter::new(file);
        writeln!(&mut out, "{text}")?;
        Ok(())
    }

    #[test]
    fn process_file_with_todos() {
        let root = tempdir().expect("failed to create tempdir");
        mock_file(
            root.path().join("test_file.rs"),
            r#"fn main() {{
   // TODO implement body
   // TODO to do something useful
}}"#,
        )
            .expect("failed to create test file");
        assert_eq!(process_file(root, "test_file.rs").ok(), Some(2));
    }

    #[test]
    fn process_file_with_no_todos() {
        let root = tempdir().expect("failed to create tempdir");
        mock_file(
            root.path().join("test_file.rs"),
            r#"fn main() {{
   // this body is intentionally left empty
}}"#,
        )
            .expect("failed to create test file");
        assert_eq!(process_file(root,"test_file.rs").ok(), Some(0));
    }
}