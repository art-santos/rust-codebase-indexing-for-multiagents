#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_readdir_lists_all_files_and_folders() {}

    #[test]
    fn test_readdir_returns_empty_list() {}

    #[test]
    fn test_readdir_fails_if_target_is_file() {}

    #[test]
    fn test_readdir_fails_on_nonexistent_directory() {}

    #[test]
    fn test_readdir_does_not_recurse() {}
}
