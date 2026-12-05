use super::*;

#[test]
fn test_kv_record_fsm_transitions() {
    let key = KvKey::new("my-key".to_string()).unwrap();
    let record = KvRecord::new(key)
        .set("my-value".to_string(), 1000);
        
    assert_eq!(record.state.value, "my-value");
    assert_eq!(record.state.updated_at, 1000);
    
    let updated = record.update("new-value".to_string(), 2000);
    assert_eq!(updated.state.value, "new-value");
    
    let deleted = updated.delete();
    // Verify it is back in empty state
    let _new_record = deleted.set(42, 3000);
}
