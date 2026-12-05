use super::*;

#[test]
fn test_file_tree_node_transitions() {
    let path = SafePhysicalPath::new("src/main.ts".to_string()).unwrap();
    let ext = FileExtension::new("ts".to_string()).unwrap();
    
    let node = FileTreeNode::new(path)
        .discover(ext, 1024);
        
    assert_eq!(node.state.file_extension.into_value(), "ts");
    assert_eq!(node.state.size_bytes, 1024);
}
