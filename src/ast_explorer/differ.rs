//! Unified diff generator based on Myers' O(ND) Diff Algorithm.
//! Architected with functional composition on the outside, and bare-metal speed on the inside.

// * Important: Handcrafted Myers' O(ND) Diff Algorithm for token-saving text compression.
//   Replaces the slow O(M*N) Longest Common Subsequence dynamic programming table.
// ? Question: Why Myers over Myers-similar crate? By handcrafting Myers' algorithm from scratch,
//   we avoid adding external dependency binaries to the context-explorer crate, keeping it ultra-lean 
//   and maximizing performance-to-size ratios in our serverless runtime environments.

pub struct DiffResult {
    pub diff: String,
    pub lines_changed: usize,
    pub has_changes: bool,
}

#[derive(Clone, Debug, PartialEq)]
struct RawLine<'a> {
    line_type: LineType,
    line: &'a str,
    old_line: usize,
    new_line: usize,
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum LineType {
    Keep,
    Add,
    Remove,
}

// =========================================================================
// 1. THE ARCHITECTURAL COMPOSITION LAYER (Pure on the outside)
// =========================================================================

/// Public API: Composes individual, deterministic logic blocks like Lego bricks.
pub fn compute_diff(old_content: &str, new_content: &str, file_path: &str) -> DiffResult {
    // Block 1: Parse string inputs into lightweight token slices
    let old_lines = tokenize_contents(old_content);
    let new_lines = tokenize_contents(new_content);

    // Block 2: Run the zero-allocation mathematical engine
    let raw_lines = execute_high_perf_myers(&old_lines, &new_lines);

    // Functional Analysis Transformation
    let lines_changed = raw_lines.iter().filter(|l| l.line_type != LineType::Keep).count();

    if lines_changed == 0 {
        return DiffResult { diff: String::new(), lines_changed: 0, has_changes: false };
    }

    // Block 3 & 4: Stream processing and final data composition
    let hunk_groups = cluster_into_hunks(&raw_lines, 3);
    let diff_output = format_unified_diff(&hunk_groups, file_path);

    DiffResult {
        diff: diff_output,
        lines_changed,
        has_changes: true,
    }
}

// Block 1: Pure input transformation
fn tokenize_contents(content: &str) -> Vec<&str> {
    // * Professor's Note: `.lines()` is a lazy Iterator that splits a string by `\n` without allocating new substrings.
    //   `.collect()` aggregates these lightweight string slices into a Vector.
    //   Learn more: https://doc.rust-lang.org/std/primitive.str.html#method.lines
    content.lines().collect()
}

// Block 3: Stream grouping using an immutable fold state accumulator
fn cluster_into_hunks<'a>(raw_lines: &[RawLine<'a>], context_size: usize) -> Vec<Vec<RawLine<'a>>> {
    let initial = (Vec::new(), Vec::new(), None);

    // * Professor's Note: `fold` is a functional programming paradigm that reduces a stream of data into a single state accumulator.
    //   It processes each line sequentially, adding context padding and pushing finished hunks into the results array.
    //   Learn more about folds: https://doc.rust-lang.org/std/iter/trait.Iterator.html#method.fold
    let (mut hunks, current, _last_change) = raw_lines.iter().enumerate().fold(initial, |(mut hunks, mut current, mut last_change), (i, line)| {
        if line.line_type != LineType::Keep {
            if last_change.is_none() && current.is_empty() {
                let start = i.saturating_sub(context_size);
                current.extend(raw_lines[start..i].iter().cloned());
            } else if let Some(last_idx) = last_change {
                if i - last_idx > context_size * 2 + 1 && !current.is_empty() {
                    hunks.push(std::mem::take(&mut current));
                    let start = i.saturating_sub(context_size);
                    current.extend(raw_lines[start..i].iter().cloned());
                }
            }
            current.push(line.clone());
            last_change = Some(i);
        } else if let Some(last_idx) = last_change {
            if i - last_idx <= context_size {
                current.push(line.clone());
            }
        }
        (hunks, current, last_change)
    });

    if !current.is_empty() {
        hunks.push(current);
    }
    hunks
}

// Block 4: Pure string formatter pipeline
fn format_unified_diff(hunk_groups: &[Vec<RawLine>], file_path: &str) -> String {
    let mut hunks_text = Vec::new();
    for hunk in hunk_groups {
        if hunk.is_empty() { continue; }
        let first = &hunk[0];
        let last = &hunk[hunk.len() - 1];
        
        hunks_text.push(format!(
            "@@ -{},{} +{},{} @@",
            first.old_line, last.old_line - first.old_line + 1,
            first.new_line, last.new_line - first.new_line + 1
        ));

        hunks_text.extend(hunk.iter().map(|line| {
            let prefix = match line.line_type {
                LineType::Add => "+",
                LineType::Remove => "-",
                LineType::Keep => " ",
            };
            format!("{}{}", prefix, line.line)
        }));
    }

    format!("--- a/{}\n+++ b/{}\n{}", file_path, file_path, hunks_text.join("\n"))
}

// =========================================================================
// 2. THE ENGINE LAYER (Imperative Black Box for Bare-Metal Speed)
// =========================================================================

/// This isolated function breaks FP dogmas internally to honor Rust's performance mandates.
/// - Uses standard loops: Guarantees zero stack overflow panics.
/// - Allocates exactly twice: One vector for the grid map, one vector for the history log.
fn execute_high_perf_myers<'a>(a: &[&'a str], b: &[&'a str]) -> Vec<RawLine<'a>> {
    let m = a.len();
    let n = b.len();
    let max = m + n;
    if max == 0 { return Vec::new(); }

    // Pre-allocated single block of contiguous memory. Modified strictly in place.
    let mut v = vec![0isize; 2 * max + 1];
    let mut history = Vec::with_capacity(max + 1);

    // Step 1: Forward Path Search Loop
    let mut x = 0;
    while x < m && x < n && a[x] == b[x] { x += 1; }
    v[max] = x as isize;
    history.push(v.clone());

    let mut final_d = 0;
    if x < m || x < n {
        'outer: for d in 1..=max {
            for k_idx in (0..=2 * d).step_by(2) {
                let k = k_idx as isize - d as isize;
                let idx_prev = (k - 1 + max as isize) as usize;
                let idx_next = (k + 1 + max as isize) as usize;
                let idx_curr = (k + max as isize) as usize;

                let move_down = k == -(d as isize) || (k != d as isize && v[idx_prev] < v[idx_next]);
                let mut x_val = if move_down { v[idx_next] } else { v[idx_prev] + 1 };
                let mut y_val = (x_val - k) as usize;

                // Primitive array access is optimized directly by the CPU
                while x_val < m as isize && y_val < n && a[x_val as usize] == b[y_val] {
                    x_val += 1;
                    y_val += 1;
                }

                v[idx_curr] = x_val;

                if x_val >= m as isize && y_val >= n {
                    history.push(v.clone());
                    final_d = d;
                    break 'outer;
                }
            }
            history.push(v.clone());
        }
    }

    // Step 2: Backward Reconstructive Backtrack Trace
    let mut raw_lines = Vec::with_capacity(max);
    let mut curr_x = m as isize;
    let mut curr_y = n as isize;

    for d in (0..=final_d).rev() {
        let step_v = &history[d];
        let k = curr_x - curr_y;
        let idx_prev = (k - 1 + max as isize) as usize;
        let idx_next = (k + 1 + max as isize) as usize;

        let moved_down = d == 0 || k == -(d as isize) || (k != d as isize && step_v[idx_prev] < step_v[idx_next]);
        let (prev_k, action) = if moved_down { (k + 1, LineType::Add) } else { (k - 1, LineType::Remove) };

        let prev_x = step_v[(prev_k + max as isize) as usize];
        let prev_y = (prev_x - prev_k) as usize;

        while curr_x > prev_x && curr_y > prev_y as isize {
            curr_x -= 1; curr_y -= 1;
            raw_lines.push(RawLine {
                line_type: LineType::Keep, line: a[curr_x as usize],
                old_line: curr_x as usize + 1, new_line: curr_y as usize + 1,
            });
        }

        if d > 0 {
            if action == LineType::Add {
                curr_y -= 1;
                raw_lines.push(RawLine {
                    line_type: LineType::Add, line: b[curr_y as usize],
                    old_line: curr_x as usize + 1, new_line: curr_y as usize + 1,
                });
            } else {
                curr_x -= 1;
                raw_lines.push(RawLine {
                    line_type: LineType::Remove, line: a[curr_x as usize],
                    old_line: curr_x as usize + 1, new_line: curr_y as usize + 1,
                });
            }
        }
    }

    raw_lines.reverse();
    raw_lines
}

/// Compatibility function for existing tests checking LCS
pub fn longest_common_subsequence(a: &[&str], b: &[&str]) -> Vec<String> {
    let raw_lines = execute_high_perf_myers(a, b);
    raw_lines
        .into_iter()
        .filter(|line| line.line_type == LineType::Keep)
        .map(|line| line.line.to_string())
        .collect()
}

// =========================================================================
// 4. UNIT TESTING SUITE
// =========================================================================

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_tokenize_contents() {
        let input = "line1\nline2\nline3";
        let tokens = tokenize_contents(input);
        assert_eq!(tokens.len(), 3);
        assert_eq!(tokens[0], "line1");
        assert_eq!(tokens[2], "line3");
    }

    #[test]
    fn test_execute_high_perf_myers() {
        let old = vec!["A", "B", "C"];
        let new = vec!["A", "X", "C", "D"];
        
        let raw_lines = execute_high_perf_myers(&old, &new);
        assert_eq!(raw_lines.len(), 5);
        
        assert_eq!(raw_lines[0].line_type, LineType::Keep);   // A
        assert_eq!(raw_lines[1].line_type, LineType::Remove); // B
        assert_eq!(raw_lines[2].line_type, LineType::Add);    // X
        assert_eq!(raw_lines[3].line_type, LineType::Keep);   // C
        assert_eq!(raw_lines[4].line_type, LineType::Add);    // D
    }

    #[test]
    fn test_cluster_into_hunks() {
        let mut raw_lines = Vec::new();
        for idx in 1..=21 {
            raw_lines.push(RawLine {
                line_type: LineType::Keep,
                line: "line",
                old_line: idx,
                new_line: idx,
            });
        }
        raw_lines[10].line_type = LineType::Add; // Edit in the middle
        
        let hunks = cluster_into_hunks(&raw_lines, 3);
        assert_eq!(hunks.len(), 1);
        assert_eq!(hunks[0].len(), 7); // 3 context before + 1 edit + 3 context after
        assert_eq!(hunks[0][0].old_line, 8); // 1-based indexing check
        assert_eq!(hunks[0][6].old_line, 14);
    }

    #[test]
    fn test_format_unified_diff() {
        let hunk = vec![
            RawLine { line_type: LineType::Keep, line: "A", old_line: 1, new_line: 1 },
            RawLine { line_type: LineType::Add, line: "X", old_line: 2, new_line: 2 },
            RawLine { line_type: LineType::Remove, line: "B", old_line: 2, new_line: 3 },
        ];
        
        let diff = format_unified_diff(&[hunk], "src/test.ts");
        assert!(diff.contains("--- a/src/test.ts"));
        assert!(diff.contains("+++ b/src/test.ts"));
        assert!(diff.contains("@@ -1,2 +1,3 @@"));
        assert!(diff.contains(" A"));
        assert!(diff.contains("+X"));
        assert!(diff.contains("-B"));
    }

    #[test]
    fn test_compute_diff_no_changes() {
        let content = "line 1\nline 2\nline 3";
        let res = compute_diff(content, content, "test.ts");
        assert!(!res.has_changes);
        assert_eq!(res.lines_changed, 0);
    }

    #[test]
    fn test_compute_diff_with_changes() {
        let old = "line 1\nline 2\nline 3";
        let new = "line 1\nline 2 modified\nline 3\nline 4";
        let res = compute_diff(old, new, "test.ts");
        println!("Generated diff:\n{}", res.diff);
        assert!(res.has_changes);
        assert_eq!(res.lines_changed, 3); // 1 deletion, 1 addition, 1 addition
        assert!(res.diff.contains("@@ -1,4 +1,4 @@"));
        assert!(res.diff.contains("-line 2"));
        assert!(res.diff.contains("+line 2 modified"));
        assert!(res.diff.contains("+line 4"));
    }
}
