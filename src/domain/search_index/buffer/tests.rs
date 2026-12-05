use super::*;

#[test]
fn test_buffer_fsm_parsing_and_invalidation() {
    let path = SafePhysicalPath::new("src/main.ts".to_string()).unwrap();
    let buffer = Buffer::new(path, "import { x } from './foo';".to_string())
        .parse_ast(vec!["foo.ts".to_string()], vec!["controller".to_string()]);
        
    assert_eq!(buffer.state.ast_dependencies, vec!["foo.ts"]);
    assert_eq!(buffer.state.ast_roles, vec!["controller"]);
    
    let outdated = buffer.detect_file_change();
    assert_eq!(outdated.state.stale_dependencies, vec!["foo.ts"]);
}
