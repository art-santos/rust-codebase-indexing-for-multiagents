use crate::storage::SqliteStorage;
use crate::embedding::Embedder;
use crate::search::{hybrid_search, populate_previews, SearchConfig, SearchResult};
use crate::error::Result;

pub async fn fetch_context(
    storage: &SqliteStorage,
    embedder: &dyn Embedder,
    query: &str,
    top_k: usize,
    threshold: f32,
    mode: &str,
    rrf_k: u32,
    buffer_filter: Option<&str>,
) -> Result<Vec<SearchResult>> {
    let mut config = SearchConfig::new()
        .with_top_k(top_k)
        .with_threshold(threshold)
        .with_rrf_k(rrf_k);

    match mode {
        "semantic" => { config = config.with_semantic(true).with_bm25(false); }
        "bm25" => { config = config.with_semantic(false).with_bm25(true); }
        "hybrid" | _ => { config = config.with_semantic(true).with_bm25(true); }
    }

    let mut results = hybrid_search(storage, embedder, query, &config).await?;

    if let Some(buf_filter) = buffer_filter {
        let is_id = buf_filter.parse::<i64>().is_ok();
        let id_parsed = buf_filter.parse::<i64>().unwrap_or(-1);
        results.retain(|r| {
            if is_id {
                r.buffer_id == id_parsed
            } else {
                r.file_path.as_deref().unwrap_or("").contains(buf_filter)
            }
        });
    }

    if !results.is_empty() {
        populate_previews(storage, &mut results, 4000).await?;
    }

    Ok(results)
}
