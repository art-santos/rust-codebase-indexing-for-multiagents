use crate::search::SearchResult;
use std::collections::HashMap;
use serde_json::json;

pub fn format_context_snippets(results: &[SearchResult]) -> String {
    let mut grouped_contexts: HashMap<String, Vec<String>> = HashMap::new();
    for res in results {
        if let Some(ref path) = res.file_path {
            if let Some(ref preview) = res.content_preview {
                grouped_contexts.entry(path.clone()).or_default().push(preview.clone());
            }
        }
    }

    let mut context_str = String::new();
    let mut paths: Vec<_> = grouped_contexts.keys().collect();
    paths.sort();

    for path in paths {
        let previews = grouped_contexts.get(path).unwrap();
        context_str.push_str(&format!("--- File: {} ---\n", path));
        for (i, preview) in previews.iter().enumerate() {
            context_str.push_str(&format!("### Code Snippet {}\n```\n{}\n```\n", i + 1, preview.trim()));
        }
        context_str.push('\n');
    }
    context_str
}

pub fn build_gemini_payload(
    query: &str,
    context_str: &str,
    model: &str,
    system_prompt: Option<&str>,
    prefix: Option<&str>,
    suffix: Option<&str>,
    temperature: Option<f32>,
    top_p: Option<f32>,
    top_k_model: Option<u32>,
    thinking: bool,
) -> serde_json::Value {
    let sys_prompt = system_prompt.unwrap_or(
        "You are a senior software architect and engineer. Answer the user's question precisely using ONLY the provided code snippets. Highlight actual code structures, patterns, and files in your answer using markdown formatting. If the context does not contain enough information to answer, state this clearly."
    );

    let pfx = prefix.unwrap_or_default();
    let sfx = suffix.unwrap_or_default();

    let full_prompt = format!(
        "{}\n\nCode context from the repository:\n\n{}\n\n{}\n\nUser Question: {}",
        pfx, context_str, sfx, query
    );

    let mut generation_config = json!({});
    if let Some(t) = temperature { generation_config["temperature"] = json!(t); }
    if let Some(p) = top_p { generation_config["topP"] = json!(p); }
    if let Some(k) = top_k_model { generation_config["topK"] = json!(k); }
    if thinking {
        generation_config["thinkingConfig"] = json!({ "thinkingBudgetTokens": 1024 });
    }
    
    // Some models don't support system instructions (like basic versions), but gemini-1.5+ does.
    json!({
        "contents": [{
            "parts": [{ "text": full_prompt }]
        }],
        "systemInstruction": {
            "parts": [{ "text": sys_prompt }]
        },
        "generationConfig": generation_config
    })
}
