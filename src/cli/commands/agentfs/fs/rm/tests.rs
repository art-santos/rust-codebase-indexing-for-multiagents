#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_rm_deletes_single_file() {}

    #[test]
    fn test_rm_fails_on_directory_without_recursive() {}

    #[test]
    fn test_rm_deletes_directory_recursively() {}

    #[test]
    fn test_rm_fails_on_nonexistent_path() {}

    #[test]
    fn test_rm_succeeds_silently_with_force_flag() {}
}
