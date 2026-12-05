//! Storage trait definition.

use crate::core::{Buffer, Chunk, Context};
use crate::error::Result;
use serde::Serialize;

/// Trait for persistent storage backends.
///
/// Implementations handle storage of RLM state including contexts,
/// buffers, and chunks. All operations should be atomic where appropriate.
#[async_trait::async_trait]
pub trait Storage: Send + Sync {
    /// Initializes storage (creates schema, runs migrations).
    ///
    /// Should be idempotent - safe to call multiple times.
    ///
    /// #[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]Errors
    ///
    /// Returns an error if schema creation or migration fails.
    async fn init(&mut self) -> Result<()>;

    /// Checks if storage is initialized.
    ///
    /// #[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]Errors
    ///
    /// Returns an error if the check cannot be performed.
    async fn is_initialized(&self) -> Result<bool>;

    /// Resets all stored state.
    ///
    /// Deletes all data but preserves the schema.
    ///
    /// #[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]Errors
    ///
    /// Returns an error if deletion fails.
    async fn reset(&mut self) -> Result<()>;

    // ==================== Context Operations ====================

    /// Saves the current context state.
    ///
    /// Creates or updates the context in storage.
    ///
    /// #[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]Errors
    ///
    /// Returns an error if serialization or database write fails.
    async fn save_context(&mut self, context: &Context) -> Result<()>;

    /// Loads the context state.
    ///
    /// Returns `None` if no context exists.
    ///
    /// #[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]Errors
    ///
    /// Returns an error if database read or deserialization fails.
    async fn load_context(&self) -> Result<Option<Context>>;

    /// Deletes the current context.
    ///
    /// #[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]Errors
    ///
    /// Returns an error if deletion fails.
    async fn delete_context(&mut self) -> Result<()>;

    // ==================== Buffer Operations ====================

    /// Adds a buffer to storage.
    ///
    /// Returns the assigned buffer ID.
    ///
    /// #[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]Errors
    ///
    /// Returns an error if the buffer cannot be inserted.
    async fn add_buffer(&mut self, buffer: &Buffer) -> Result<i64>;

    /// Retrieves a buffer by ID.
    ///
    /// #[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]Errors
    ///
    /// Returns an error if the query fails.
    async fn get_buffer(&self, id: i64) -> Result<Option<Buffer>>;

    /// Retrieves a buffer by name.
    ///
    /// #[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]Errors
    ///
    /// Returns an error if the query fails.
    async fn get_buffer_by_name(&self, name: &str) -> Result<Option<Buffer>>;

    /// Lists all buffers.
    ///
    /// #[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]Errors
    ///
    /// Returns an error if the query fails.
    async fn list_buffers(&self) -> Result<Vec<Buffer>>;

    /// Updates an existing buffer.
    ///
    /// #[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]Errors
    ///
    /// Returns an error if the buffer does not exist or update fails.
    async fn update_buffer(&mut self, buffer: &Buffer) -> Result<()>;

    /// Deletes a buffer by ID.
    ///
    /// Also deletes associated chunks.
    ///
    /// #[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]Errors
    ///
    /// Returns an error if deletion fails.
    async fn delete_buffer(&mut self, id: i64) -> Result<()>;

    /// Returns the count of buffers.
    ///
    /// #[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]Errors
    ///
    /// Returns an error if the count query fails.
    async fn buffer_count(&self) -> Result<usize>;

    // ==================== Chunk Operations ====================

    /// Adds chunks for a buffer.
    ///
    /// Should be called after buffer is created.
    ///
    /// #[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]Errors
    ///
    /// Returns an error if chunk insertion fails.
    async fn add_chunks(&mut self, buffer_id: i64, chunks: &[Chunk]) -> Result<()>;

    /// Retrieves all chunks for a buffer.
    ///
    /// #[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]Errors
    ///
    /// Returns an error if the query fails.
    async fn get_chunks(&self, buffer_id: i64) -> Result<Vec<Chunk>>;

    /// Retrieves a specific chunk by ID.
    ///
    /// #[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]Errors
    ///
    /// Returns an error if the query fails.
    async fn get_chunk(&self, id: i64) -> Result<Option<Chunk>>;

    /// Deletes all chunks for a buffer.
    ///
    /// #[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]Errors
    ///
    /// Returns an error if deletion fails.
    async fn delete_chunks(&mut self, buffer_id: i64) -> Result<()>;

    /// Returns the count of chunks for a buffer.
    ///
    /// #[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]Errors
    ///
    /// Returns an error if the count query fails.
    async fn chunk_count(&self, buffer_id: i64) -> Result<usize>;

    // ==================== Utility Operations ====================

    /// Exports all buffers as a concatenated string.
    ///
    /// Used for the `export-buffers` command.
    ///
    /// #[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]Errors
    ///
    /// Returns an error if buffer retrieval fails.
    async fn export_buffers(&self) -> Result<String>;

    /// Gets storage statistics.
    ///
    /// #[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]Errors
    ///
    /// Returns an error if statistics cannot be gathered.
    async fn stats(&self) -> Result<StorageStats>;
}

/// Storage statistics.
#[derive(Debug, Clone, Default, Serialize, serde::Deserialize)]
pub struct StorageStats {
    /// Number of buffers stored.
    pub buffer_count: usize,
    /// Total number of chunks across all buffers.
    pub chunk_count: usize,
    /// Total size of all buffer content in bytes.
    pub total_content_size: usize,
    /// Whether a context is stored.
    pub has_context: bool,
    /// Schema version.
    pub schema_version: u32,
    /// Database file size in bytes (if applicable).
    pub db_size: Option<u64>,
}
