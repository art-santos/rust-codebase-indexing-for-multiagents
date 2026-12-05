use std::path::Path;
use crate::core::{Buffer, Context, ContextValue};
use crate::storage::{SqliteStorage, Storage};
use crate::embedding::Embedder;
use crate::chunking::{create_chunker, ChunkerMetadata};
use crate::search::{SearchConfig, SearchResult, embed_buffer_chunks, hybrid_search};
use crate::ast_explorer::walker::walk_and_extract;
use crate::Result;

// =========================================================================
// 1. THE FACADE: AGENT SEARCH SDK
// =========================================================================
// * Highlight: This facade serves as the single, public visible entry point 
//   of the agent-search package, encapsulating all internal details.
// * Professor's Note: By storing the database state in a trait object `Box<dyn Storage>` 
//   and the embedder in a trait object `Box<dyn Embedder>`, we enforce clean dependency 
//   injection and abstract away concrete storage implementations.
//   Learn more about Trait Objects: https://doc.rust-lang.org/book/ch17-02-trait-objects.html

/// The unified, public AgentSearchSDK Facade.
/// Exposes high-level operations for workspace indexing, vector embeddings, and hybrid search.
pub struct AgentSearchSDK {
    /// Internal SQL storage connection.
    pub(crate) storage: SqliteStorage,
    /// Boxed embedding generator.
    pub(crate) embedder: Box<dyn Embedder>,
}

impl AgentSearchSDK {
    /// Initializes a new AgentSearchSDK in memory. Excellent for ephemeral session operations and BDD testing.
    pub async fn in_memory(embedder: Box<dyn Embedder>) -> Result<Self> {
        let mut storage = SqliteStorage::in_memory().await?;
        storage.init().await?;
        Ok(Self { storage, embedder })
    }

    /// Initializes a new AgentSearchSDK backed by a persistent SQLite database.
    pub async fn open(db_path: &Path, embedder: Box<dyn Embedder>) -> Result<Self> {
        let mut storage = SqliteStorage::open(db_path).await?;
        storage.init().await?;
        Ok(Self { storage, embedder })
    }

    /// Appends a new file buffer to the indexed workspace database.
    pub async fn add_buffer(&mut self, name: &str, content: &str) -> Result<i64> {
        let buffer = Buffer::from_named(name.to_string(), content.to_string());
        let buffer_id = self.storage.add_buffer(&buffer).await?;
        
        // Update context
        if let Some(mut context) = self.storage.load_context().await? {
            context.add_buffer(buffer_id);
            self.storage.save_context(&context).await?;
        }
        
        Ok(buffer_id)
    }

    /// Segments a buffer into logical chunks using the specified chunking strategy.
    pub async fn chunk_buffer(&mut self, buffer_id: i64, strategy: &str) -> Result<()> {
        let buffer = self.storage.get_buffer(buffer_id).await?
            .ok_or_else(|| crate::error::StorageError::ChunkNotFound { id: buffer_id })?;
        
        let chunker = create_chunker(strategy)?;
        let meta = ChunkerMetadata::new();
        let chunks = chunker.chunk(buffer_id, &buffer.content, Some(&meta))?;
        
        self.storage.add_chunks(buffer_id, &chunks).await?;
        Ok(())
    }

    /// Generates vector embeddings for all chunks in the specified buffer.
    pub async fn embed_buffer(&mut self, buffer_id: i64) -> Result<()> {
        embed_buffer_chunks(&mut self.storage, self.embedder.as_ref(), buffer_id).await?;
        Ok(())
    }

    /// Executes a hybrid (vector + full-text) search query across all indexed buffers.
    pub async fn hybrid_search(&self, query: &str, limit: usize) -> Result<Vec<SearchResult>> {
        let mut config = SearchConfig::default();
        config.top_k = limit;
        hybrid_search(&self.storage, self.embedder.as_ref(), query, &config).await
    }

    /// Sets a session-specific context variable.
    pub async fn set_variable(&mut self, key: &str, value: &str) -> Result<()> {
        let mut context = self.storage.load_context().await?.unwrap_or_else(Context::new);
        context.set_variable(key.to_string(), ContextValue::String(value.to_string()));
        self.storage.save_context(&context).await?;
        Ok(())
    }

    /// Retrieves a session-specific context variable.
    pub async fn get_variable(&self, key: &str) -> Result<Option<String>> {
        let context = self.storage.load_context().await?.unwrap_or_else(Context::new);
        if let Some(ContextValue::String(val)) = context.get_variable(key) {
            Ok(Some(val.clone()))
        } else {
            Ok(None)
        }
    }

    /// Recursively explores a set of files to extract AST signatures and resolve imports up to a certain depth.
    ///
    /// # Arguments
    /// * `files` - List of file paths or directories to start exploration from.
    /// * `depth` - Maximum import resolution depth (e.g., 1 for direct imports only).
    /// * `raw` - Whether to return full raw contents instead of AST signatures.
    /// * `repo_root` - The root directory of the repository for path resolution.
    ///
    /// # Returns
    /// A vector of XML-formatted strings containing the extracted type signatures.
    pub fn explore_context(&self, files: &[String], depth: usize, raw: bool, repo_root: &Path) -> Result<Vec<String>> {
        Ok(walk_and_extract(files, depth, raw, false, &std::collections::HashMap::new(), repo_root))
    }

    /// Indexes an entire workspace directory, automatically detecting and applying the correct
    /// chunking strategy (e.g., `oxc_ts` for JS/TS, `semantic` for everything else) and generating embeddings.
    ///
    /// # Arguments
    /// * `dir` - Root directory to index.
    /// * `ignore_list` - Comma-separated list of directories to ignore (e.g., "node_modules,dist").
    /// * `extensions_list` - Comma-separated list of extensions to include (e.g., "rs,ts,tsx,md").
    /// * `embed` - Whether to generate vector embeddings for the indexed chunks.
    pub async fn index_workspace(
        &mut self,
        dir: &Path,
        ignore_list: &str,
        extensions_list: &str,
        embed: bool,
    ) -> Result<(usize, usize, usize)> {
        let dirs = vec![dir.to_path_buf()];
        let stats = crate::core::indexer::index_directory(
            &mut self.storage,
            if embed { Some(self.embedder.as_ref()) } else { None },
            &dirs,
            ignore_list,
            extensions_list,
            embed,
            false // force_rebuild = false
        ).await?;
        
        // Return files processed (added + updated), total chunks (estimated), and total chunks embedded
        Ok((stats.files_added + stats.files_updated, stats.files_added + stats.files_updated + stats.files_skipped, stats.total_chunks_embedded))
    }
}
