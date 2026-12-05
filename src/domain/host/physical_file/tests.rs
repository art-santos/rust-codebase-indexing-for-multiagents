use super::*;

#[test]
fn test_physical_file_fsm_lifecycle() {
    let path = SafePhysicalPath::new("src/main.ts".to_string()).unwrap();
    let file = PhysicalFile::new(path)
        .write_from_sandbox("hash-v1".to_string());
        
    assert_eq!(file.state.host_hash, "hash-v1");
    
    let edited = file.detect_human_edit("hash-v2".to_string());
    assert_eq!(edited.state.drifted_host_hash, "hash-v2");
}
