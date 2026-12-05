use std::hash::{Hash, Hasher};
use std::collections::hash_map::DefaultHasher;

pub fn generate_params_hash(
    model: &str,
    system_prompt: Option<&str>,
    prefix: Option<&str>,
    suffix: Option<&str>,
    temperature: Option<f32>,
    top_p: Option<f32>,
    top_k: Option<u32>,
    thinking: bool,
) -> String {
    let mut hasher = DefaultHasher::new();
    model.hash(&mut hasher);
    system_prompt.unwrap_or_default().hash(&mut hasher);
    prefix.unwrap_or_default().hash(&mut hasher);
    suffix.unwrap_or_default().hash(&mut hasher);
    if let Some(t) = temperature { t.to_bits().hash(&mut hasher); }
    if let Some(p) = top_p { p.to_bits().hash(&mut hasher); }
    if let Some(k) = top_k { k.hash(&mut hasher); }
    thinking.hash(&mut hasher);
    format!("{:016x}", hasher.finish())
}

pub fn generate_exact_cache_key(query: &str, params_hash: &str) -> String {
    let mut hasher = DefaultHasher::new();
    query.hash(&mut hasher);
    params_hash.hash(&mut hasher);
    format!("{:016x}", hasher.finish())
}
