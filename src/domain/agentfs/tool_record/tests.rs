use super::*;
use serde_json::json;

#[test]
fn test_tool_record_fsm_success_path() {
    let id = ToolId::new("call_1234567890".to_string()).unwrap();
    let name = ToolName::new("grep_tool".to_string()).unwrap();
    let input = json!({"pattern": "Search"});
    
    let record = ToolRecord::new(id, name, input)
        .start(100)
        .success(json!({"matches": 2}), 200);
        
    assert_eq!(record.state.started_at, 100);
    assert_eq!(record.state.ended_at, 200);
}

#[test]
fn test_tool_record_fsm_failure_path() {
    let id = ToolId::new("call_1234567890".to_string()).unwrap();
    let name = ToolName::new("grep_tool".to_string()).unwrap();
    let input = json!({"pattern": "Search"});
    
    let record = ToolRecord::new(id, name, input)
        .start(100)
        .fail("File not found".to_string(), 150);
        
    assert_eq!(record.state.started_at, 100);
    assert_eq!(record.state.error_message, "File not found");
}
