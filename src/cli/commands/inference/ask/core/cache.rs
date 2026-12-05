use std::collections::HashMap;
use crate::embedding::cosine_similarity;

pub fn validate_cache_dependencies(
    deps: &HashMap<String, Option<String>>,
    current_hashes: &HashMap<String, Option<String>>,
) -> bool {
    for (path, cached_hash) in deps {
        if let Some(Some(current_hash)) = current_hashes.get(path) {
            if current_hash != cached_hash.as_ref().unwrap_or(&"".to_string()) {
                return false;
            }
        } else {
            return false;
        }
    }
    true
}

#[allow(clippy::type_complexity)]
pub fn evaluate_semantic_hit<'a>(
    query_embedding: &[f32],
    cached_queries: &'a [(String, String, Vec<f32>, String, String, i64, i64, i64, HashMap<String, Option<String>>)],
    params_hash: &str,
    threshold: f32,
) -> Option<(f32, &'a (String, String, Vec<f32>, String, String, i64, i64, i64, HashMap<String, Option<String>>))> {
    let mut best_hit = None;
    let mut best_score = threshold;

    for record in cached_queries {
        let (_, _, cached_emb, cached_params, _, _, _, _, _) = record;
        if cached_params != params_hash {
            continue;
        }
        let sim = cosine_similarity(query_embedding, cached_emb);
        if sim >= best_score {
            best_score = sim;
            best_hit = Some((sim, record));
        }
    }
    best_hit
}
