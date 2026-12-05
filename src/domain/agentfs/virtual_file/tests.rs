use super::*;
use refined_type::And;

#[test]
fn test_virtual_file_fsm_happy_path() {
    let raw_path = "/codebase/src/main.ts".to_string();
    let safe_path = SafeVirtualPath::new(raw_path).unwrap();
    
    let file = VirtualFile::new(safe_path)
        .create()
        .write(b"console.log('hello');")
        .commit(42, 100000);
        
    assert_eq!(file.state.content, b"console.log('hello');");
    assert_eq!(file.state.inode, 42);
    assert_eq!(file.state.mtime, 100000);
}

#[test]
fn test_invalid_path_rejected_by_refined_type() {
    // Should fail because it does not start with "/"
    let bad_path = "src/main.ts".to_string();
    assert!(SafeVirtualPath::new(bad_path).is_err());
}
