use criterion::{black_box, criterion_group, criterion_main, Criterion};
use opencode_search::core::Buffer;
use opencode_search::storage::{SqliteStorage, Storage};
use tempfile::TempDir;
use std::fs;

// Mock the problematic N+1 loop algorithm from `sdk.rs` for the benchmark
async fn legacy_n_plus_one_lookup(storage: &SqliteStorage, target_path: &std::path::Path) -> Option<i64> {
    let mut existing_id = None;
    if let Ok(buffers) = storage.list_buffers().await {
        for b in buffers {
            if let Some(ref source) = b.source {
                if source == target_path {
                    existing_id = b.id;
                    break;
                }
            }
        }
    }
    existing_id
}

// The optimized O(1) hashmap lookup algorithm
async fn optimized_hashmap_lookup(
    buffer_map: &std::collections::HashMap<std::path::PathBuf, i64>, 
    target_path: &std::path::Path
) -> Option<i64> {
    buffer_map.get(target_path).copied()
}

fn bench_indexer_lookups(c: &mut Criterion) {
    let rt = tokio::runtime::Runtime::new().unwrap();
    
    // Create an in-memory database and populate it with 500 mock files
    let storage = rt.block_on(async {
        let mut s = SqliteStorage::in_memory().await.unwrap();
        s.init().await.unwrap();
        
        for i in 0..500 {
            let path = std::path::PathBuf::from(format!("/fake/repo/file_{}.ts", i));
            let buffer = Buffer::from_file(path, "content".to_string());
            s.add_buffer(&buffer).await.unwrap();
        }
        s
    });

    let target_path = std::path::PathBuf::from("/fake/repo/file_250.ts");

    let mut group = c.benchmark_group("indexer_db_lookups");
    
    // Benchmark 1: The current N+1 loop over 500 DB records
    group.bench_function("legacy_n_plus_1_loop", |b| {
        b.to_async(&rt).iter(|| async {
            legacy_n_plus_one_lookup(black_box(&storage), black_box(&target_path)).await
        })
    });

    // Setup for optimized benchmark
    let buffer_map = rt.block_on(async {
        let buffers = storage.list_buffers().await.unwrap();
        buffers.into_iter()
            .filter_map(|b| b.source.clone().map(|s| (s, b.id.unwrap())))
            .collect::<std::collections::HashMap<_, _>>()
    });

    // Benchmark 2: The optimized O(1) memory lookup
    group.bench_function("optimized_o1_hashmap", |b| {
        b.to_async(&rt).iter(|| async {
            optimized_hashmap_lookup(black_box(&buffer_map), black_box(&target_path)).await
        })
    });

    group.finish();
}

criterion_group!(benches, bench_indexer_lookups);
criterion_main!(benches);
