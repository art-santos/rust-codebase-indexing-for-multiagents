//! libSQL-based storage implementation.

use std::path::{Path, PathBuf};
use std::collections::HashMap;
use libsql::{Builder, Connection, OpenFlags, params};

use crate::core::{Buffer, Chunk, ChunkMetadata, Context};
use crate::error::{Result, StorageError};
use crate::storage::{Storage, StorageStats};
use crate::storage::schema::{
    CHECK_SCHEMA_SQL, CURRENT_SCHEMA_VERSION, GET_VERSION_SQL, SET_VERSION_SQL,
};

/// libSQL-backed storage implementation.
pub struct SqliteStorage {
    pub(crate) conn: Connection,
    path: Option<PathBuf>,
    pub dimensions: usize,
}

impl SqliteStorage {
    /// Opens or creates a libSQL database at the given path with a default dimension of 1536.
    ///
    /// # Errors
    ///
    /// Returns an error if the database cannot be opened.
    pub async fn open<P: AsRef<Path>>(path: P) -> Result<Self> {
        Self::open_with_dimensions(path, 1536).await
    }

    /// Opens or creates a libSQL database at the given path with configurable dimensions.
    ///
    /// # Errors
    ///
    /// Returns an error if the database cannot be opened.
    pub async fn open_with_dimensions<P: AsRef<Path>>(path: P, dimensions: usize) -> Result<Self> {
        let path = path.as_ref().to_path_buf();

        if let Some(parent) = path.parent()
            && !parent.exists()
        {
            std::fs::create_dir_all(parent).map_err(|e| StorageError::Database(e.to_string()))?;
        }

        let db = Builder::new_local(&path)
            .flags(OpenFlags::SQLITE_OPEN_READ_WRITE | OpenFlags::SQLITE_OPEN_CREATE)
            .build()
            .await
            .map_err(|e| StorageError::Database(e.to_string()))?;

        let conn = db.connect().map_err(|e| StorageError::Database(e.to_string()))?;

        Ok(Self {
            conn,
            path: Some(path),
            dimensions,
        })
    }

    /// Creates an in-memory libSQL database for testing.
    ///
    /// # Errors
    ///
    /// Returns an error if database creation fails.
    pub async fn in_memory() -> Result<Self> {
        let db = Builder::new_local(":memory:")
            .build()
            .await
            .map_err(|e| StorageError::Database(e.to_string()))?;

        let conn = db.connect().map_err(|e| StorageError::Database(e.to_string()))?;

        Ok(Self { conn, path: None, dimensions: 1536 })
    }

    /// Returns the database path (None for in-memory).
    #[must_use]
    pub const fn path(&self) -> Option<&PathBuf> {
        self.path.as_ref()
    }

    /// Gets the current schema version from database.
    async fn get_schema_version(&self) -> Result<Option<u32>> {
        let mut rows = self.conn.query(GET_VERSION_SQL, ()).await.map_err(StorageError::from)?;
        if let Some(row) = rows.next().await.map_err(StorageError::from)? {
            let version_str: String = row.get(0).map_err(StorageError::from)?;
            Ok(version_str.parse().ok())
        } else {
            Ok(None)
        }
    }

    /// Sets the schema version.
    async fn set_schema_version(&self, version: u32) -> Result<()> {
        self.conn
            .execute(SET_VERSION_SQL, params![version.to_string()])
            .await
            .map_err(StorageError::from)?;
        Ok(())
    }

    /// Gets the configured vector dimensions from the database.
    pub async fn get_dimensions(&self) -> Result<Option<usize>> {
        let mut rows = self.conn.query("SELECT value FROM schema_info WHERE key = 'dimensions'", ()).await.map_err(StorageError::from)?;
        if let Some(row) = rows.next().await.map_err(StorageError::from)? {
            let dim_str: String = row.get(0).map_err(StorageError::from)?;
            Ok(dim_str.parse().ok())
        } else {
            Ok(None)
        }
    }

    /// Sets the configured vector dimensions in the database.
    pub async fn set_dimensions(&mut self, dimensions: usize) -> Result<()> {
        self.conn.execute(
            "INSERT OR REPLACE INTO schema_info (key, value) VALUES ('dimensions', ?)",
            params![dimensions.to_string()],
        ).await.map_err(StorageError::from)?;
        self.dimensions = dimensions;
        Ok(())
    }

    // ==================== Caching & Embedding APIs ====================

    /// Stores a chunk's embedding vector as standard BLOB bytes.
    ///
    /// # Errors
    ///
    /// Returns an error if the database update fails.
    pub async fn store_embedding(&self, chunk_id: i64, embedding: &[f32], model_name: &str) -> Result<()> {
        let json_str = serde_json::to_string(embedding).unwrap_or_default();
        self.conn
            .execute(
                "UPDATE chunks SET embedding = vector32(json(?)), embedding_model = ? WHERE id = ?",
                params![json_str, model_name, chunk_id],
            )
            .await
            .map_err(StorageError::from)?;
        Ok(())
    }

    /// Checks if a specific chunk has an embedding.
    ///
    /// # Errors
    ///
    /// Returns an error if the query fails.
    pub async fn has_embedding(&self, chunk_id: i64) -> Result<bool> {
        let mut stmt = self
            .conn
            .prepare("SELECT 1 FROM chunks WHERE id = ? AND embedding IS NOT NULL")
            .await
            .map_err(StorageError::from)?;

        let mut rows = stmt.query(params![chunk_id]).await.map_err(StorageError::from)?;
        Ok(rows.next().await.map_err(StorageError::from)?.is_some())
    }

    /// Returns the total count of chunks with embeddings.
    ///
    /// # Errors
    ///
    /// Returns an error if the query fails.
    pub async fn embedding_count(&self) -> Result<usize> {
        let mut rows = self
            .conn
            .query("SELECT COUNT(*) FROM chunks WHERE embedding IS NOT NULL", ())
            .await
            .map_err(StorageError::from)?;

        if let Some(row) = rows.next().await.map_err(StorageError::from)? {
            let count: i64 = row.get(0).map_err(StorageError::from)?;
            Ok(count as usize)
        } else {
            Ok(0)
        }
    }

    /// Retrieves a cached query by its exact hash ID.
    ///
    /// # Errors
    ///
    /// Returns an error if the database query fails.
    pub async fn get_cached_query(&self, hash_id: &str) -> Result<Option<(String, String, i64, i64, i64, HashMap<String, Option<String>>)>> {
        let mut stmt = self
            .conn
            .prepare("SELECT query_text, answer_text, prompt_tokens, candidates_tokens, total_tokens, dependencies FROM query_cache WHERE id = ?")
            .await
            .map_err(StorageError::from)?;

        let mut rows = stmt.query(params![hash_id]).await.map_err(StorageError::from)?;

        if let Some(row) = rows.next().await.map_err(StorageError::from)? {
            let query: String = row.get(0).map_err(StorageError::from)?;
            let answer: String = row.get(1).map_err(StorageError::from)?;
            let prompt_tok: i64 = row.get(2).map_err(StorageError::from)?;
            let cand_tok: i64 = row.get(3).map_err(StorageError::from)?;
            let tot_tok: i64 = row.get(4).map_err(StorageError::from)?;
            let deps_raw: String = row.get(5).map_err(StorageError::from)?;
            let deps: HashMap<String, Option<String>> = serde_json::from_str(&deps_raw).unwrap_or_default();
            Ok(Some((query, answer, prompt_tok, cand_tok, tot_tok, deps)))
        } else {
            Ok(None)
        }
    }

    /// Stores a RAG query result in the SQLite cache table.
    ///
    /// # Errors
    ///
    /// Returns an error if the insert fails.
    pub async fn save_cached_query(
        &self,
        hash_id: &str,
        query_text: &str,
        query_embedding: &[f32],
        params_hash: &str,
        answer_text: &str,
        prompt_tokens: i64,
        candidates_tokens: i64,
        total_tokens: i64,
        dependencies: &HashMap<String, Option<String>>,
    ) -> Result<()> {
        let deps_json = serde_json::to_string(dependencies).unwrap_or_else(|_| "{}".to_string());
        let embedding_bytes: Vec<u8> = query_embedding.iter().flat_map(|&f| f.to_le_bytes()).collect();
        let now = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap_or_default()
            .as_secs() as i64;

        self.conn
            .execute(
                r"
                INSERT OR REPLACE INTO query_cache 
                (id, query_text, query_embedding, params_hash, answer_text, prompt_tokens, candidates_tokens, total_tokens, dependencies, created_at)
                VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?)
                ",
                params![
                    hash_id,
                    query_text,
                    embedding_bytes,
                    params_hash,
                    answer_text,
                    prompt_tokens,
                    candidates_tokens,
                    total_tokens,
                    deps_json,
                    now
                ],
            )
            .await
            .map_err(StorageError::from)?;
        Ok(())
    }

    /// Retrieves all cached queries with their embeddings for semantic cache lookups.
    ///
    /// # Errors
    ///
    /// Returns an error if the query fails.
    pub async fn get_all_cached_queries(&self) -> Result<Vec<(String, String, Vec<f32>, String, String, i64, i64, i64, HashMap<String, Option<String>>)>> {
        let mut stmt = self
            .conn
            .prepare("SELECT id, query_text, query_embedding, params_hash, answer_text, prompt_tokens, candidates_tokens, total_tokens, dependencies FROM query_cache WHERE query_embedding IS NOT NULL")
            .await
            .map_err(StorageError::from)?;

        let mut rows = stmt.query(()).await.map_err(StorageError::from)?;
        let mut results = Vec::new();

        while let Some(row) = rows.next().await.map_err(StorageError::from)? {
            let id: String = row.get(0).map_err(StorageError::from)?;
            let query: String = row.get(1).map_err(StorageError::from)?;
            let bytes: Vec<u8> = row.get(2).map_err(StorageError::from)?;
            let embedding: Vec<f32> = bytes
                .chunks_exact(4)
                .map(|chunk| f32::from_le_bytes([chunk[0], chunk[1], chunk[2], chunk[3]]))
                .collect();
            let params_hash: String = row.get(3).map_err(StorageError::from)?;
            let answer: String = row.get(4).map_err(StorageError::from)?;
            let prompt_tok: i64 = row.get(5).map_err(StorageError::from)?;
            let cand_tok: i64 = row.get(6).map_err(StorageError::from)?;
            let tot_tok: i64 = row.get(7).map_err(StorageError::from)?;
            let deps_raw: String = row.get(8).map_err(StorageError::from)?;
            let deps: HashMap<String, Option<String>> = serde_json::from_str(&deps_raw).unwrap_or_default();

            results.push((id, query, embedding, params_hash, answer, prompt_tok, cand_tok, tot_tok, deps));
        }

        Ok(results)
    }

    /// Performs FTS5 BM25 full-text search.
    ///
    /// # Errors
    ///
    /// Returns an error if the query fails.
    pub async fn search_fts(&self, query: &str, limit: usize) -> Result<Vec<(i64, f64)>> {
        let fts_query = query
            .split_whitespace()
            .map(|term| format!("\"{}\"", term.replace('"', "\"\"")))
            .collect::<Vec<_>>()
            .join(" OR ");

        let mut stmt = self
            .conn
            .prepare(
                r"
                SELECT rowid, -bm25(chunks_fts) as score
                FROM chunks_fts
                WHERE chunks_fts MATCH ?
                ORDER BY score DESC
                LIMIT ?
            ",
            )
            .await
            .map_err(StorageError::from)?;

        let mut rows = stmt.query(params![fts_query, limit as i64]).await.map_err(StorageError::from)?;
        let mut results = Vec::new();

        while let Some(row) = rows.next().await.map_err(StorageError::from)? {
            results.push((row.get::<i64>(0).map_err(StorageError::from)?, row.get::<f64>(1).map_err(StorageError::from)?));
        }

        Ok(results)
    }
}

fn row_to_buffer(row: &libsql::Row) -> std::result::Result<Buffer, libsql::Error> {
    let id: i64 = row.get(0)?;
    let name: Option<String> = row.get(1)?;
    let source_path: Option<String> = row.get(2)?;
    let content: String = row.get(3)?;
    let content_hash: Option<String> = row.get(4)?;
    let created_at: i64 = row.get(5)?;
    
    let dependencies_str: Option<String> = row.get(6)?;
    let dependencies: Option<Vec<String>> = dependencies_str.and_then(|s| serde_json::from_str(&s).ok());
    
    let dependents_str: Option<String> = row.get(7)?;
    let dependents: Option<Vec<String>> = dependents_str.and_then(|s| serde_json::from_str(&s).ok());
    
    let internal_blocks_str: Option<String> = row.get(8)?;
    let internal_blocks: Option<Vec<String>> = internal_blocks_str.and_then(|s| serde_json::from_str(&s).ok());
    
    let roles_str: Option<String> = row.get(9)?;
    let roles: Option<Vec<String>> = roles_str.and_then(|s| serde_json::from_str(&s).ok());
    
    let embedding_bytes: Option<Vec<u8>> = row.get(10)?;
    let context_embedding: Option<Vec<f32>> = embedding_bytes.map(|bytes| {
        bytes.chunks_exact(4)
            .map(|chunk| f32::from_le_bytes([chunk[0], chunk[1], chunk[2], chunk[3]]))
            .collect()
    });

    Ok(Buffer {
        id: Some(id),
        name,
        source: source_path.map(PathBuf::from),
        content,
        metadata: crate::core::BufferMetadata {
            content_type: None,
            content_hash,
            size: 0,
            line_count: None,
            chunk_count: None,
            created_at,
            updated_at: 0,
        },
        dependencies,
        dependents,
        internal_blocks,
        roles,
        context_embedding,
    })
}

#[async_trait::async_trait]
impl Storage for SqliteStorage {
    async fn init(&mut self) -> Result<()> {
        let mut rows = self
            .conn
            .query(CHECK_SCHEMA_SQL, ())
            .await
            .map_err(StorageError::from)?;

        let is_init = if let Some(row) = rows.next().await.map_err(StorageError::from)? {
            row.get::<i64>(0).map_err(StorageError::from)?
        } else {
            0
        };

        if is_init == 0 {
            // Fresh install - create schema
            let schema_sql = crate::storage::schema::get_schema_sql(self.dimensions);
            self.conn
                .execute_batch(&schema_sql)
                .await
                .map_err(StorageError::from)?;
            self.set_schema_version(CURRENT_SCHEMA_VERSION).await?;
            self.set_dimensions(self.dimensions).await?;
        } else if let Some(current) = self.get_schema_version().await?
            && current < CURRENT_SCHEMA_VERSION
        {
            // Run migrations
            let migrations = crate::storage::schema::get_migrations_from(current);
            for migration in migrations {
                self.conn
                    .execute_batch(migration.sql)
                    .await
                    .map_err(|e| StorageError::Migration(e.to_string()))?;
            }
            self.set_schema_version(CURRENT_SCHEMA_VERSION).await?;
        }

        Ok(())
    }

    async fn is_initialized(&self) -> Result<bool> {
        let mut rows = self
            .conn
            .query(CHECK_SCHEMA_SQL, ())
            .await
            .map_err(StorageError::from)?;

        if let Some(row) = rows.next().await.map_err(StorageError::from)? {
            let count: i64 = row.get(0).map_err(StorageError::from)?;
            Ok(count > 0)
        } else {
            Ok(false)
        }
    }

    async fn reset(&mut self) -> Result<()> {
        self.conn.execute("DELETE FROM context", ()).await.map_err(StorageError::from)?;
        self.conn.execute("DELETE FROM chunks", ()).await.map_err(StorageError::from)?;
        self.conn.execute("DELETE FROM buffers", ()).await.map_err(StorageError::from)?;
        self.conn.execute("DELETE FROM metadata", ()).await.map_err(StorageError::from)?;
        self.conn.execute("DELETE FROM query_cache", ()).await.map_err(StorageError::from)?;
        Ok(())
    }

    async fn save_context(&mut self, context: &Context) -> Result<()> {
        let data = serde_json::to_string(context).map_err(StorageError::from)?;
        let now = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap_or_default()
            .as_secs() as i64;

        self.conn
            .execute(
                "INSERT OR REPLACE INTO context (id, data, created_at, updated_at) VALUES (1, ?, ?, ?)",
                params![data, now, now],
            )
            .await
            .map_err(StorageError::from)?;
        Ok(())
    }

    async fn load_context(&self) -> Result<Option<Context>> {
        let mut rows = self
            .conn
            .query("SELECT data FROM context WHERE id = 1", ())
            .await
            .map_err(StorageError::from)?;

        if let Some(row) = rows.next().await? {
            let data: String = row.get(0)?;
            let ctx: Context = serde_json::from_str(&data).map_err(StorageError::from)?;
            Ok(Some(ctx))
        } else {
            Ok(None)
        }
    }

    async fn delete_context(&mut self) -> Result<()> {
        self.conn
            .execute("DELETE FROM context WHERE id = 1", ())
            .await
            .map_err(StorageError::from)?;
        Ok(())
    }

    async fn add_buffer(&mut self, buffer: &Buffer) -> Result<i64> {
        let now = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap_or_default()
            .as_secs() as i64;

        let source_path = buffer.source.as_ref().map(|p| p.to_string_lossy().to_string());

        let dependencies_json = buffer.dependencies.as_ref().map(|v| serde_json::to_string(v).unwrap_or_default());
        let dependents_json = buffer.dependents.as_ref().map(|v| serde_json::to_string(v).unwrap_or_default());
        let internal_blocks_json = buffer.internal_blocks.as_ref().map(|v| serde_json::to_string(v).unwrap_or_default());
        let roles_json = buffer.roles.as_ref().map(|v| serde_json::to_string(v).unwrap_or_default());
        let embedding_json = buffer.context_embedding.as_ref().map(|v| serde_json::to_string(v).unwrap_or_default());

        self.conn
            .execute(
                r"
                INSERT INTO buffers (name, source_path, content, content_type, content_hash, size, line_count, chunk_count, dependencies, dependents, internal_blocks, roles, context_embedding, created_at, updated_at)
                VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, CASE WHEN ? IS NULL THEN NULL ELSE vector32(json(?)) END, ?, ?)
                ",
                (
                    buffer.name.as_deref(),
                    source_path.as_deref(),
                    buffer.content.as_str(),
                    buffer.metadata.content_type.as_deref(),
                    buffer.metadata.content_hash.as_deref(),
                    buffer.content.len() as i64,
                    buffer.metadata.line_count.map(|c| c as i64),
                    buffer.metadata.chunk_count.map(|c| c as i64),
                    dependencies_json,
                    dependents_json,
                    internal_blocks_json,
                    roles_json,
                    embedding_json.clone(),
                    embedding_json,
                    now,
                    now,
                ),
            )
            .await
            .map_err(StorageError::from)?;

        let id = self.conn.last_insert_rowid();
        Ok(id)
    }

    async fn get_buffer(&self, id: i64) -> Result<Option<Buffer>> {
        let mut stmt = self
            .conn
            .prepare("SELECT id, name, source_path, content, content_hash, created_at, dependencies, dependents, internal_blocks, roles, CAST(context_embedding AS BLOB) FROM buffers WHERE id = ?")
            .await
            .map_err(StorageError::from)?;

        let mut rows = stmt.query(params![id]).await.map_err(StorageError::from)?;

        if let Some(row) = rows.next().await? {
            let buffer = row_to_buffer(&row).map_err(|e| StorageError::Database(e.to_string()))?;
            Ok(Some(buffer))
        } else {
            Ok(None)
        }
    }

    async fn get_buffer_by_name(&self, name: &str) -> Result<Option<Buffer>> {
        let mut stmt = self
            .conn
            .prepare("SELECT id, name, source_path, content, content_hash, created_at, dependencies, dependents, internal_blocks, roles, CAST(context_embedding AS BLOB) FROM buffers WHERE name = ?")
            .await
            .map_err(StorageError::from)?;

        let mut rows = stmt.query(params![name]).await.map_err(StorageError::from)?;

        if let Some(row) = rows.next().await? {
            let buffer = row_to_buffer(&row).map_err(|e| StorageError::Database(e.to_string()))?;
            Ok(Some(buffer))
        } else {
            Ok(None)
        }
    }

    async fn list_buffers(&self) -> Result<Vec<Buffer>> {
        let mut stmt = self
            .conn
            .prepare("SELECT id, name, source_path, content, content_hash, created_at, dependencies, dependents, internal_blocks, roles, CAST(context_embedding AS BLOB) FROM buffers")
            .await
            .map_err(StorageError::from)?;

        let mut rows = stmt.query(()).await.map_err(StorageError::from)?;
        let mut buffers = Vec::new();

        while let Some(row) = rows.next().await? {
            let buffer = row_to_buffer(&row).map_err(|e| StorageError::Database(e.to_string()))?;
            buffers.push(buffer);
        }

        Ok(buffers)
    }

    async fn update_buffer(&mut self, buffer: &Buffer) -> Result<()> {
        let id = buffer.id.ok_or_else(|| StorageError::Database("Buffer has no ID".to_string()))?;
        let now = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap_or_default()
            .as_secs() as i64;

        let dependencies_json = buffer.dependencies.as_ref().map(|v| serde_json::to_string(v).unwrap_or_default());
        let dependents_json = buffer.dependents.as_ref().map(|v| serde_json::to_string(v).unwrap_or_default());
        let internal_blocks_json = buffer.internal_blocks.as_ref().map(|v| serde_json::to_string(v).unwrap_or_default());
        let roles_json = buffer.roles.as_ref().map(|v| serde_json::to_string(v).unwrap_or_default());
        let embedding_json = buffer.context_embedding.as_ref().map(|v| serde_json::to_string(v).unwrap_or_default());

        self.conn
            .execute(
                "UPDATE buffers SET content = ?, content_type = ?, content_hash = ?, line_count = ?, chunk_count = ?, dependencies = ?, dependents = ?, internal_blocks = ?, roles = ?, context_embedding = CASE WHEN ? IS NULL THEN NULL ELSE vector32(json(?)) END, updated_at = ? WHERE id = ?",
                params![
                    buffer.content.clone(),
                    buffer.metadata.content_type.as_deref(),
                    buffer.metadata.content_hash.as_deref(),
                    buffer.metadata.line_count.map(|c| c as i64),
                    buffer.metadata.chunk_count.map(|c| c as i64),
                    dependencies_json,
                    dependents_json,
                    internal_blocks_json,
                    roles_json,
                    embedding_json.clone(),
                    embedding_json,
                    now,
                    id,
                ],
            )
            .await
            .map_err(StorageError::from)?;
        Ok(())
    }

    async fn delete_buffer(&mut self, id: i64) -> Result<()> {
        self.conn
            .execute("DELETE FROM buffers WHERE id = ?", params![id])
            .await
            .map_err(StorageError::from)?;
        Ok(())
    }

    async fn buffer_count(&self) -> Result<usize> {
        let mut rows = self
            .conn
            .query("SELECT COUNT(*) FROM buffers", ())
            .await
            .map_err(StorageError::from)?;

        if let Some(row) = rows.next().await? {
            let count: i64 = row.get(0).map_err(StorageError::from)?;
            Ok(count as usize)
        } else {
            Ok(0)
        }
    }

    async fn add_chunks(&mut self, buffer_id: i64, chunks: &[Chunk]) -> Result<()> {
        let now = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap_or_default()
            .as_secs() as i64;

        let mut stmt = self
            .conn
            .prepare(
                r"
                INSERT INTO chunks (buffer_id, content, byte_start, byte_end, chunk_index, strategy, token_count, line_start, line_end, has_overlap, is_definition, content_hash, custom_metadata, created_at)
                VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)
                ",
            )
            .await
            .map_err(StorageError::from)?;

        for chunk in chunks {
            let line_start = chunk.metadata.line_range.as_ref().map(|r| r.start as i64);
            let line_end = chunk.metadata.line_range.as_ref().map(|r| r.end as i64);

            stmt.execute(params![
                buffer_id,
                chunk.content.clone(),
                chunk.byte_range.start as i64,
                chunk.byte_range.end as i64,
                chunk.index as i64,
                chunk.metadata.strategy.clone(),
                chunk.metadata.token_count.map(|c| c as i64),
                line_start,
                line_end,
                i64::from(chunk.metadata.has_overlap),
                i64::from(chunk.metadata.is_definition),
                chunk.metadata.content_hash.clone(),
                chunk.metadata.custom.clone(),
                now,
            ])
            .await
            .map_err(StorageError::from)?;
        }

        Ok(())
    }

    async fn get_chunks(&self, buffer_id: i64) -> Result<Vec<Chunk>> {
        let mut stmt = self
            .conn
            .prepare(
                r"
                SELECT id, buffer_id, content, byte_start, byte_end, chunk_index,
                       strategy, token_count, line_start, line_end, has_overlap,
                       is_definition, content_hash, custom_metadata, created_at
                FROM chunks WHERE buffer_id = ?
                ORDER BY chunk_index ASC
                ",
            )
            .await
            .map_err(StorageError::from)?;

        let mut rows = stmt.query(params![buffer_id]).await.map_err(StorageError::from)?;
        let mut chunks = Vec::new();

        while let Some(row) = rows.next().await? {
            let line_start: Option<i64> = row.get(8)?;
            let line_end: Option<i64> = row.get(9)?;
            let line_range = line_start.zip(line_end).map(|(s, e)| (s as usize)..(e as usize));

            chunks.push(Chunk {
                id: Some(row.get(0)?),
                buffer_id: row.get(1)?,
                content: row.get(2)?,
                byte_range: (row.get::<i64>(3)? as usize)..(row.get::<i64>(4)? as usize),
                index: row.get::<i64>(5)? as usize,
                metadata: ChunkMetadata {
                    strategy: row.get(6)?,
                    token_count: row.get::<Option<i64>>(7)?.map(|c| c as usize),
                    line_range,
                    is_definition: row.get::<i64>(11)? > 0,
                    has_overlap: row.get::<i64>(10)? > 0,
                    content_hash: row.get(12)?,
                    custom: row.get(13)?,
                    created_at: row.get(14)?,
                },
            });
        }

        Ok(chunks)
    }

    async fn get_chunk(&self, id: i64) -> Result<Option<Chunk>> {
        let mut stmt = self
            .conn
            .prepare(
                r"
                SELECT id, buffer_id, content, byte_start, byte_end, chunk_index,
                       strategy, token_count, line_start, line_end, has_overlap,
                       is_definition, content_hash, custom_metadata, created_at
                FROM chunks WHERE id = ?
                ",
            )
            .await
            .map_err(StorageError::from)?;

        let mut rows = stmt.query(params![id]).await.map_err(StorageError::from)?;

        if let Some(row) = rows.next().await? {
            let line_start: Option<i64> = row.get(8)?;
            let line_end: Option<i64> = row.get(9)?;
            let line_range = line_start.zip(line_end).map(|(s, e)| (s as usize)..(e as usize));

            Ok(Some(Chunk {
                id: Some(row.get(0)?),
                buffer_id: row.get(1)?,
                content: row.get(2)?,
                byte_range: (row.get::<i64>(3)? as usize)..(row.get::<i64>(4)? as usize),
                index: row.get::<i64>(5)? as usize,
                metadata: ChunkMetadata {
                    strategy: row.get(6)?,
                    token_count: row.get::<Option<i64>>(7)?.map(|c| c as usize),
                    line_range,
                    is_definition: row.get::<i64>(11)? > 0,
                    has_overlap: row.get::<i64>(10)? > 0,
                    content_hash: row.get(12)?,
                    custom: row.get(13)?,
                    created_at: row.get(14)?,
                },
            }))
        } else {
            Ok(None)
        }
    }

    async fn delete_chunks(&mut self, buffer_id: i64) -> Result<()> {
        self.conn
            .execute("DELETE FROM chunks WHERE buffer_id = ?", params![buffer_id])
            .await
            .map_err(StorageError::from)?;
        Ok(())
    }

    async fn chunk_count(&self, buffer_id: i64) -> Result<usize> {
        let mut rows = self
            .conn
            .query("SELECT COUNT(*) FROM chunks WHERE buffer_id = ?", params![buffer_id])
            .await
            .map_err(StorageError::from)?;

        if let Some(row) = rows.next().await? {
            let count: i64 = row.get(0).map_err(StorageError::from)?;
            Ok(count as usize)
        } else {
            Ok(0)
        }
    }

    async fn export_buffers(&self) -> Result<String> {
        let buffers = self.list_buffers().await?;
        let mut output = String::new();

        for b in buffers {
            if let Some(ref path) = b.source {
                output.push_str(&format!("--- File: {} ---\n", path.display()));
            } else if let Some(ref name) = b.name {
                output.push_str(&format!("--- Buffer: {} ---\n", name));
            }
            output.push_str(&b.content);
            output.push('\n');
        }

        Ok(output)
    }

    async fn stats(&self) -> Result<StorageStats> {
        let buffer_count = self.buffer_count().await?;
        
        let mut rows = self
            .conn
            .query("SELECT COUNT(*), SUM(size) FROM buffers", ())
            .await
            .map_err(StorageError::from)?;

        let mut chunk_count = 0;
        let mut total_content_size = 0;

        if let Some(row) = rows.next().await? {
            chunk_count = row.get::<i64>(0).unwrap_or(0) as usize;
            total_content_size = row.get::<i64>(1).unwrap_or(0) as usize;
        }

        let has_context = self.load_context().await?.is_some();
        let schema_version = CURRENT_SCHEMA_VERSION;

        Ok(StorageStats {
            buffer_count,
            chunk_count,
            total_content_size,
            has_context,
            schema_version,
            db_size: None,
        })
    }
}
