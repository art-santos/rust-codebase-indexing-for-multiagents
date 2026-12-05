use super::*;

#[test]
fn test_chunk_fsm_refinement_flow() {
    let start = ValidByteStart::new(100).unwrap();
    let chunk = Chunk::new(start, 250, "fn main() {}".to_string())
        .tokenize(5)
        .generate_vector(vec![0.1, 0.2, 0.3]);
        
    assert_eq!(chunk.state.token_count, 5);
    assert_eq!(chunk.state.vector, vec![0.1, 0.2, 0.3]);
}
