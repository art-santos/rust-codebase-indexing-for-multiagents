//! Code-aware chunking strategy powered by Oxc AST parsing for TypeScript/JavaScript.
//!
//! Exclusively handles `.ts`, `.tsx`, `.js`, and `.jsx` files using exact byte ranges
//! from the Abstract Syntax Tree.

use crate::chunking::traits::{ChunkMetadata, Chunker};
use crate::core::Chunk;
use crate::error::Result;
use oxc_allocator::Allocator;
use oxc_parser::Parser;
use oxc_span::SourceType;

/// AST-aware chunker for TS/JS files using `oxc`.
pub struct OxcChunker {
    target_size: usize,
    overlap: usize,
}

impl Default for OxcChunker {
    fn default() -> Self {
        Self::new()
    }
}

impl OxcChunker {
    /// Creates a new `OxcChunker`.
    #[must_use]
    pub const fn new() -> Self {
        Self {
            target_size: crate::chunking::DEFAULT_CHUNK_SIZE,
            overlap: crate::chunking::DEFAULT_OVERLAP,
        }
    }
}

impl Chunker for OxcChunker {
    fn chunk(
        &self,
        buffer_id: i64,
        text: &str,
        metadata: Option<&ChunkMetadata>,
    ) -> Result<Vec<Chunk>> {
        let (target_size, overlap) = metadata.map_or((self.target_size, self.overlap), |meta| {
            (meta.chunk_size, meta.overlap)
        });

        // =========================================================================
        // 1. AST-DRIVEN BOUNDARY DETECTION
        // =========================================================================
        // * Highlight: We utilize `oxc` to produce exact AST byte ranges.
        let allocator = Allocator::default();
        let source_type = SourceType::default()
            .with_typescript(true)
            .with_jsx(true)
            .with_module(true);

        let parser_return = Parser::new(&allocator, text, source_type).parse();

        // Extract program top-level statements as primary boundaries
        let mut boundaries = vec![0];
        let mut definition_boundaries = std::collections::HashSet::new();
        
        for stmt in &parser_return.program.body {
            use oxc_span::GetSpan;
            let span = stmt.span();
            let start_bound = span.start as usize;
            let end_bound = span.end as usize;
            
            boundaries.push(start_bound);
            boundaries.push(end_bound);

            // * Professor's Note: Flag definitions for the Hit@1 ranking heuristic.
            // If the statement is an Export Named Declaration containing an Interface, Class, or Function,
            // or if it's a direct Declaration (Class/Function/TSInterface), mark it as a definition.
            match stmt {
                oxc_ast::ast::Statement::ExportNamedDeclaration(_) => {
                    definition_boundaries.insert(start_bound);
                }
                oxc_ast::ast::Statement::VariableDeclaration(_) => {
                    definition_boundaries.insert(start_bound);
                }
                oxc_ast::ast::Statement::ExportDefaultDeclaration(_) => {
                    definition_boundaries.insert(start_bound);
                }
                oxc_ast::ast::Statement::TSInterfaceDeclaration(_) |
                oxc_ast::ast::Statement::TSTypeAliasDeclaration(_) |
                oxc_ast::ast::Statement::FunctionDeclaration(_) |
                oxc_ast::ast::Statement::ClassDeclaration(_) => {
                    definition_boundaries.insert(start_bound);
                }
                _ => {}
            }
        }
        boundaries.push(text.len());
        
        // Sort and deduplicate to get valid safe split points
        boundaries.sort_unstable();
        boundaries.dedup();

        // Standard chunk-building loop utilizing the extracted AST boundaries
        let mut chunks = Vec::new();
        let mut start = 0;
        let mut index = 0;

        while start < text.len() {
            let ideal_end = (start + target_size).min(text.len());
            
            // Find the closest AST boundary that is <= ideal_end, but > start
            let mut end = text.len();
            for &b in boundaries.iter().rev() {
                if b <= ideal_end && b > start {
                    end = b;
                    break;
                }
            }

            // Fallback: If no boundary was found within the window, force progress
            if end <= start {
                end = ideal_end; 
                // Align to valid char boundary
                end = crate::io::find_char_boundary(text, end);
            }

            let content = text[start..end].to_string();
            let mut chunk = Chunk::with_strategy(buffer_id, content, start..end, index, self.name());
            
            // Apply Definition Heuristic: Check if this chunk contains any known definition start boundary
            let mut is_def = false;
            for &b in &definition_boundaries {
                if b >= start && b < end {
                    is_def = true;
                    break;
                }
            }
            if is_def {
                chunk.metadata.is_definition = true;
            }

            // Also check if the content contains "export const", "export interface", etc. to catch any missed bounds
            if chunk.content.contains("export ") || chunk.content.contains("interface ") || chunk.content.contains("type ") {
                chunk.metadata.is_definition = true;
            }

            if index > 0 && overlap > 0 {
                chunk.set_has_overlap(true);
            }
            chunk.set_token_count(chunk.estimate_tokens());
            chunks.push(chunk);

            if end >= text.len() {
                break;
            }

            // Calculate next start using overlap
            let mut next_start = end;
            if overlap > 0 {
                let overlap_target = end.saturating_sub(overlap);
                for &b in boundaries.iter().rev() {
                    if b <= overlap_target {
                        next_start = b;
                        break;
                    }
                }
            }
            start = if next_start <= start { end } else { next_start };
            index += 1;
        }

        Ok(chunks)
    }

    fn name(&self) -> &'static str {
        "oxc_ts"
    }

    fn description(&self) -> &'static str {
        "AST-aware chunker for TS/JS powered by oxc"
    }
}
