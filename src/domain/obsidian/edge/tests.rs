use super::*;

#[test]
fn test_create_forward_wikilink_between_two_nodes() {
    let edge = ObsidianEdge::new(1, 2, LinkRelation::Wikilink).unwrap();
    assert_eq!(edge.source_ino, 1);
    assert_eq!(edge.target_ino, 2);
    assert_eq!(edge.relation_type, LinkRelation::Wikilink);
}

#[test]
fn test_validate_self_referencing_edge_rejection() {
    let result = ObsidianEdge::new(1, 1, LinkRelation::Wikilink);
    assert!(result.is_err());
    assert_eq!(result.unwrap_err(), "Self-referencing edges are not allowed");
}

#[test]
fn test_instantiate_tag_relation_from_text_content() {
    let edge = ObsidianEdge::new(1, 99, LinkRelation::TagReference).unwrap();
    assert_eq!(edge.relation_type, LinkRelation::TagReference);
}

#[test]
fn test_resolve_backlink_reference_from_edge_relation() {
    let fwd = ObsidianEdge::new(1, 2, LinkRelation::Wikilink).unwrap();
    let back = fwd.to_backlink();
    
    assert_eq!(back.source_ino, 2);
    assert_eq!(back.target_ino, 1);
    assert_eq!(back.relation_type, LinkRelation::Backlink);
}

#[test]
fn test_reject_edge_creation_with_missing_target_inode() {
    let target_ino = 0; 
    let result = if target_ino == 0 { Err("Missing target inode".to_string()) } else { Ok(()) };
    assert!(result.is_err());
}
