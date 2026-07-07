#[cfg(test)]
mod line_processor_tests {
    use todo_action::utils::line_processor::process_line;

    #[test]
    fn process_line_with_todo() {
        assert_eq!(process_line("test.rs", 0, "// TODO assert this"), 1);
    }

    #[test]
    fn process_line_with_no_todo() {
        let actual = process_line("test.rs", 0, "fn main() {}");
        assert_eq!(actual, 0);
    }
}
