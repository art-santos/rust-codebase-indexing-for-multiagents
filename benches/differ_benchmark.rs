use criterion::{black_box, criterion_group, criterion_main, Criterion};
use context_explorer::differ::compute_diff;

fn bench_myers_diff(c: &mut Criterion) {
    // Simulate a 5,000 line file
    let old_content = "line\n".repeat(5000);
    
    // Simulate an agent making a targeted 3-line edit in the middle of the file
    let mut new_content_lines: Vec<&str> = vec!["line"; 5000];
    new_content_lines[2500] = "modified line 1";
    new_content_lines[2501] = "modified line 2";
    new_content_lines[2502] = "modified line 3";
    let new_content = new_content_lines.join("\n");

    c.bench_function("myers_diff_5000_lines", |b| {
        b.iter(|| {
            // black_box prevents the compiler from optimizing away the diff execution
            compute_diff(
                black_box(&old_content), 
                black_box(&new_content), 
                black_box("src/test.ts")
            )
        })
    });
}

criterion_group!(benches, bench_myers_diff);
criterion_main!(benches);
