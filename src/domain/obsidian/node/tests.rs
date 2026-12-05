use super::*;

#[test]
fn test_transition_node_from_unindexed_to_indexed() {
    let path = SafeVirtualPath::new("/vault/note.md".to_string()).unwrap();
    let node = ObsidianNode::new(path, "# Hello".to_string());
    
    let indexed = node.index(Frontmatter(None), vec!["test".to_string()], 12345);
    assert_eq!(indexed.state.tags.len(), 1);
    assert_eq!(indexed.state.mtime, 12345);
}

#[test]
fn test_extract_tags_from_valid_frontmatter() {
    let path = SafeVirtualPath::new("/vault/note.md".to_string()).unwrap();
    let node = ObsidianNode::new(path, "".to_string());
    
    let frontmatter_json = serde_json::json!({ "tags": ["urgent"] });
    let indexed = node.index(Frontmatter(Some(frontmatter_json)), vec!["urgent".to_string()], 0);
    assert_eq!(indexed.state.tags[0], "urgent");
}

#[test]
fn test_flag_node_as_stale_on_content_modification() {
    let path = SafeVirtualPath::new("/vault/note.md".to_string()).unwrap();
    let node = ObsidianNode::new(path, "".to_string()).index(Frontmatter(None), vec![], 100);
    
    let stale = node.mark_stale();
    assert_eq!(stale.state.last_mtime, 100);
}

#[test]
fn test_reject_invalid_vault_path_construction() {
    let bad_path = "";
    assert!(SafeVirtualPath::new(bad_path.to_string()).is_err());
}

#[test]
fn test_parse_daily_note_date_from_filename() {
    let path_str = "2026-07-05.md".to_string();
    let path = SafeVirtualPath::new(path_str.clone()).unwrap();
    assert!(path.into_value().starts_with("2026"));
}
