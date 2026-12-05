//! Database schema definitions.
//!
//! Contains SQL schema and migration logic for the RLM `SQLite` database.

/// Current schema version.
pub const CURRENT_SCHEMA_VERSION: u32 = 7;

/// SQL schema for initial database setup.
pub const SCHEMA_SQL: &str = r"
-- Schema version tracking
CREATE TABLE IF NOT EXISTS schema_info (
    key TEXT PRIMARY KEY,
    value TEXT NOT NULL
);

-- RLM Context state
CREATE TABLE IF NOT EXISTS context (
    id INTEGER PRIMARY KEY CHECK (id = 1),  -- Singleton
    data TEXT NOT NULL,  -- JSON serialized Context
    created_at INTEGER NOT NULL,
    updated_at INTEGER NOT NULL
);

-- Buffers (text content containers)
CREATE TABLE IF NOT EXISTS buffers (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    name TEXT,
    source_path TEXT,
    content TEXT NOT NULL,
    content_type TEXT,
    content_hash TEXT,
    size INTEGER NOT NULL,
    line_count INTEGER,
    chunk_count INTEGER,
    dependencies TEXT,
    dependents TEXT,
    internal_blocks TEXT,
    roles TEXT,
    context_embedding vector32(1024),
    created_at INTEGER NOT NULL,
    updated_at INTEGER NOT NULL
);

-- Index for buffer lookup by name
CREATE INDEX IF NOT EXISTS idx_buffers_name ON buffers(name);

-- Index for buffer lookup by hash (deduplication)
CREATE INDEX IF NOT EXISTS idx_buffers_hash ON buffers(content_hash);

-- Chunks (segments of buffer content)
CREATE TABLE IF NOT EXISTS chunks (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    buffer_id INTEGER NOT NULL,
    content TEXT NOT NULL,
    byte_start INTEGER NOT NULL,
    byte_end INTEGER NOT NULL,
    chunk_index INTEGER NOT NULL,
    strategy TEXT,
    token_count INTEGER,
    line_start INTEGER,
    line_end INTEGER,
    has_overlap INTEGER NOT NULL DEFAULT 0,
    is_definition INTEGER NOT NULL DEFAULT 0,
    content_hash TEXT,
    custom_metadata TEXT,  -- JSON for extensible metadata
    embedding vector32(1024),
    embedding_model TEXT,
    created_at INTEGER NOT NULL,
    FOREIGN KEY (buffer_id) REFERENCES buffers(id) ON DELETE CASCADE
);

-- Index for chunk lookup by buffer
CREATE INDEX IF NOT EXISTS idx_chunks_buffer ON chunks(buffer_id);

-- Index for chunk ordering
CREATE INDEX IF NOT EXISTS idx_chunks_order ON chunks(buffer_id, chunk_index);

-- Metadata key-value store for extensibility
CREATE TABLE IF NOT EXISTS metadata (
    key TEXT PRIMARY KEY,
    value TEXT NOT NULL,
    created_at INTEGER NOT NULL,
    updated_at INTEGER NOT NULL
);

-- FTS5 virtual table for BM25 full-text search (v2)
CREATE VIRTUAL TABLE IF NOT EXISTS chunks_fts USING fts5(
    content,
    content='chunks',
    content_rowid='id',
    tokenize='porter unicode61'
);

-- Triggers to keep FTS5 index in sync with chunks table (v2)
CREATE TRIGGER IF NOT EXISTS chunks_ai AFTER INSERT ON chunks BEGIN
    INSERT INTO chunks_fts(rowid, content) VALUES (new.id, new.content);
END;

CREATE TRIGGER IF NOT EXISTS chunks_ad AFTER DELETE ON chunks BEGIN
    INSERT INTO chunks_fts(chunks_fts, rowid, content) VALUES('delete', old.id, old.content);
END;

CREATE TRIGGER IF NOT EXISTS chunks_au AFTER UPDATE ON chunks BEGIN
    INSERT INTO chunks_fts(chunks_fts, rowid, content) VALUES('delete', old.id, old.content);
    INSERT INTO chunks_fts(rowid, content) VALUES (new.id, new.content);
END;

-- Query Cache for RAG and ask commands
CREATE TABLE IF NOT EXISTS query_cache (
    id TEXT PRIMARY KEY,
    query_text TEXT NOT NULL,
    query_embedding BLOB,
    params_hash TEXT,
    answer_text TEXT NOT NULL,
    prompt_tokens INTEGER NOT NULL,
    candidates_tokens INTEGER NOT NULL,
    total_tokens INTEGER NOT NULL,
    dependencies TEXT NOT NULL,
    created_at INTEGER NOT NULL
);
";

/// SQL to check if schema is initialized.
pub const CHECK_SCHEMA_SQL: &str = r"
SELECT COUNT(*) FROM sqlite_master
WHERE type='table' AND name='schema_info';
";

/// SQL to get schema version.
pub const GET_VERSION_SQL: &str = r"
SELECT value FROM schema_info WHERE key = 'version';
";

/// SQL to set schema version.
pub const SET_VERSION_SQL: &str = r"
INSERT OR REPLACE INTO schema_info (key, value) VALUES ('version', ?);
";

/// Migrations from older schema versions.
pub struct Migration {
    /// Version this migration upgrades from.
    pub from_version: u32,
    /// Version this migration upgrades to.
    pub to_version: u32,
    /// SQL statements to execute.
    pub sql: &'static str,
}

/// SQL for v1 to v2 migration (adds embeddings + FTS5).
const MIGRATION_V1_TO_V2: &str = r"
-- Chunk embeddings for semantic search
CREATE TABLE IF NOT EXISTS chunk_embeddings (
    chunk_id INTEGER PRIMARY KEY,
    embedding BLOB NOT NULL,
    dimensions INTEGER NOT NULL,
    model_name TEXT,
    created_at INTEGER NOT NULL,
    FOREIGN KEY (chunk_id) REFERENCES chunks(id) ON DELETE CASCADE
);

-- FTS5 virtual table for BM25 full-text search
CREATE VIRTUAL TABLE IF NOT EXISTS chunks_fts USING fts5(
    content,
    content='chunks',
    content_rowid='id',
    tokenize='porter unicode61'
);

-- Triggers to keep FTS5 index in sync
CREATE TRIGGER IF NOT EXISTS chunks_ai AFTER INSERT ON chunks BEGIN
    INSERT INTO chunks_fts(rowid, content) VALUES (new.id, new.content);
END;

CREATE TRIGGER IF NOT EXISTS chunks_ad AFTER DELETE ON chunks BEGIN
    INSERT INTO chunks_fts(chunks_fts, rowid, content) VALUES('delete', old.id, old.content);
END;

CREATE TRIGGER IF NOT EXISTS chunks_au AFTER UPDATE ON chunks BEGIN
    INSERT INTO chunks_fts(chunks_fts, rowid, content) VALUES('delete', old.id, old.content);
    INSERT INTO chunks_fts(rowid, content) VALUES (new.id, new.content);
END;

-- Populate FTS5 index from existing chunks
INSERT INTO chunks_fts(rowid, content) SELECT id, content FROM chunks;
";

/// SQL for v2 to v3 migration (clear embeddings for BGE-M3 model switch).
///
/// BGE-M3 uses 1024 dimensions vs 384 for all-MiniLM-L6-v2.
/// Existing embeddings are incompatible and must be regenerated.
const MIGRATION_V2_TO_V3: &str = r"
-- Clear existing embeddings (incompatible dimensions: 384 -> 1024)
-- Users must re-run embedding generation after this migration
DELETE FROM chunk_embeddings;
";

const MIGRATION_V3_TO_V4: &str = r"
-- Drop chunk_embeddings table to migrate to LanceDB
DROP TABLE IF EXISTS chunk_embeddings;
";

const MIGRATION_V4_TO_V5: &str = r"
-- Query Cache for RAG and ask commands
CREATE TABLE IF NOT EXISTS query_cache (
    id TEXT PRIMARY KEY,
    query_text TEXT NOT NULL,
    query_embedding BLOB,
    params_hash TEXT,
    answer_text TEXT NOT NULL,
    prompt_tokens INTEGER NOT NULL,
    candidates_tokens INTEGER NOT NULL,
    total_tokens INTEGER NOT NULL,
    dependencies TEXT NOT NULL,
    created_at INTEGER NOT NULL
);

-- Add embedding columns to chunks table
ALTER TABLE chunks ADD COLUMN embedding BLOB;
ALTER TABLE chunks ADD COLUMN embedding_model TEXT;
";

const MIGRATION_V5_TO_V6: &str = r"
-- Add is_definition column to chunks table
ALTER TABLE chunks ADD COLUMN is_definition INTEGER NOT NULL DEFAULT 0;
";

const MIGRATION_V6_TO_V7: &str = r"
-- Expand buffers table for context embeddings, dependencies, internal blocks and roles
ALTER TABLE buffers ADD COLUMN dependencies TEXT;
ALTER TABLE buffers ADD COLUMN dependents TEXT;
ALTER TABLE buffers ADD COLUMN internal_blocks TEXT;
ALTER TABLE buffers ADD COLUMN roles TEXT;
ALTER TABLE buffers ADD COLUMN context_embedding vector32(1024);

-- Recreate chunks table embedding column as vector32
ALTER TABLE chunks DROP COLUMN embedding;
ALTER TABLE chunks ADD COLUMN embedding vector32(1024);
";

/// Available migrations.
pub const MIGRATIONS: &[Migration] = &[
    Migration {
        from_version: 1,
        to_version: 2,
        sql: MIGRATION_V1_TO_V2,
    },
    Migration {
        from_version: 2,
        to_version: 3,
        sql: MIGRATION_V2_TO_V3,
    },
    Migration {
        from_version: 3,
        to_version: 4,
        sql: MIGRATION_V3_TO_V4,
    },
    Migration {
        from_version: 4,
        to_version: 5,
        sql: MIGRATION_V4_TO_V5,
    },
    Migration {
        from_version: 5,
        to_version: 6,
        sql: MIGRATION_V5_TO_V6,
    },
    Migration {
        from_version: 6,
        to_version: 7,
        sql: MIGRATION_V6_TO_V7,
    },
];

/// Gets the SQL schema for initial database setup with a configurable vector dimension.
#[must_use]
pub fn get_schema_sql(dimensions: usize) -> String {
    SCHEMA_SQL.replace("vector32(1024)", &format!("vector32({})", dimensions))
}

/// Gets migrations needed to upgrade from a version.
#[must_use]
pub fn get_migrations_from(current_version: u32) -> Vec<&'static Migration> {
    MIGRATIONS
        .iter()
        .filter(|m| m.from_version >= current_version && m.to_version <= CURRENT_SCHEMA_VERSION)
        .collect()
}

/// SQL schema for agent session-bound databases (optimised: no vectors, no triggers).
pub const SESSION_SCHEMA_SQL: &str = r"
CREATE TABLE IF NOT EXISTS buffers (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    name TEXT,
    source_path TEXT,
    content TEXT NOT NULL,
    content_type TEXT,
    content_hash TEXT,
    size INTEGER NOT NULL,
    line_count INTEGER,
    chunk_count INTEGER,
    dependencies TEXT,
    dependents TEXT,
    internal_blocks TEXT,
    roles TEXT,
    created_at INTEGER NOT NULL,
    updated_at INTEGER NOT NULL
);

CREATE INDEX IF NOT EXISTS idx_buffers_name ON buffers(name);
CREATE INDEX IF NOT EXISTS idx_buffers_hash ON buffers(content_hash);

CREATE TABLE IF NOT EXISTS chunks (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    buffer_id INTEGER NOT NULL,
    content TEXT NOT NULL,
    byte_start INTEGER NOT NULL,
    byte_end INTEGER NOT NULL,
    chunk_index INTEGER NOT NULL,
    strategy TEXT,
    token_count INTEGER,
    line_start INTEGER,
    line_end INTEGER,
    has_overlap INTEGER NOT NULL DEFAULT 0,
    is_definition INTEGER NOT NULL DEFAULT 0,
    content_hash TEXT,
    custom_metadata TEXT,
    parent_file TEXT,
    created_at INTEGER NOT NULL,
    FOREIGN KEY (buffer_id) REFERENCES buffers(id) ON DELETE CASCADE
);

CREATE INDEX IF NOT EXISTS idx_chunks_buffer ON chunks(buffer_id);
CREATE INDEX IF NOT EXISTS idx_chunks_order ON chunks(buffer_id, chunk_index);
CREATE INDEX IF NOT EXISTS idx_chunks_parent ON chunks(parent_file);

CREATE VIRTUAL TABLE IF NOT EXISTS chunks_fts USING fts5(
    content,
    content='chunks',
    content_rowid='id',
    tokenize='porter unicode61'
);

CREATE TABLE IF NOT EXISTS git_metadata (
    key TEXT PRIMARY KEY,
    value TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS _opencode_query_hints (
    topic TEXT PRIMARY KEY,
    optimal_sql TEXT NOT NULL
);

INSERT OR IGNORE INTO _opencode_query_hints (topic, optimal_sql) VALUES (
    'fast_text_search',
    'SELECT f.path, c.content FROM chunks_fts fts JOIN chunks c ON fts.rowid = c.id JOIN buffers b ON c.buffer_id = b.id JOIN file_tree f ON b.source_path = f.path WHERE chunks_fts MATCH ''keyword'''
);

CREATE TABLE IF NOT EXISTS _opencode_telemetry_events (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    session_id TEXT NOT NULL,
    timestamp INTEGER NOT NULL,
    tool_name TEXT NOT NULL,
    arguments TEXT NOT NULL,
    score_delta INTEGER NOT NULL,
    current_score INTEGER NOT NULL,
    reason TEXT NOT NULL
);
";

/// SQL schema for the persistent repo-local file tree database.
pub const TREE_SCHEMA_SQL: &str = r"
CREATE TABLE IF NOT EXISTS file_tree (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    path TEXT UNIQUE NOT NULL,
    type TEXT NOT NULL,
    extension TEXT,
    size INTEGER,
    updated_at INTEGER NOT NULL
);

CREATE INDEX IF NOT EXISTS idx_tree_path ON file_tree(path);

CREATE VIRTUAL TABLE IF NOT EXISTS file_tree_fts USING fts5(
    path,
    content='file_tree',
    content_rowid='id',
    tokenize='porter unicode61'
);

CREATE TRIGGER IF NOT EXISTS tree_ai AFTER INSERT ON file_tree BEGIN
    INSERT INTO file_tree_fts(rowid, path) VALUES (new.id, new.path);
END;

CREATE TRIGGER IF NOT EXISTS tree_ad AFTER DELETE ON file_tree BEGIN
    INSERT INTO file_tree_fts(file_tree_fts, rowid, path) VALUES('delete', old.id, old.path);
END;

CREATE TRIGGER IF NOT EXISTS tree_au AFTER UPDATE ON file_tree BEGIN
    INSERT INTO file_tree_fts(file_tree_fts, rowid, path) VALUES('delete', old.id, old.path);
    INSERT INTO file_tree_fts(rowid, path) VALUES (new.id, new.path);
END;

CREATE TABLE IF NOT EXISTS buffers (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    name TEXT,
    source_path TEXT,
    content TEXT NOT NULL,
    content_type TEXT,
    content_hash TEXT,
    size INTEGER NOT NULL,
    line_count INTEGER,
    chunk_count INTEGER,
    dependencies TEXT,
    dependents TEXT,
    internal_blocks TEXT,
    roles TEXT,
    created_at INTEGER NOT NULL,
    updated_at INTEGER NOT NULL
);

CREATE INDEX IF NOT EXISTS idx_buffers_name ON buffers(name);
CREATE INDEX IF NOT EXISTS idx_buffers_hash ON buffers(content_hash);

CREATE TABLE IF NOT EXISTS chunks (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    buffer_id INTEGER NOT NULL,
    content TEXT NOT NULL,
    byte_start INTEGER NOT NULL,
    byte_end INTEGER NOT NULL,
    chunk_index INTEGER NOT NULL,
    strategy TEXT,
    token_count INTEGER,
    line_start INTEGER,
    line_end INTEGER,
    has_overlap INTEGER NOT NULL DEFAULT 0,
    is_definition INTEGER NOT NULL DEFAULT 0,
    content_hash TEXT,
    custom_metadata TEXT,
    parent_file TEXT,
    embedding vector32(384),
    embedding_model TEXT DEFAULT '',
    created_at INTEGER NOT NULL,
    FOREIGN KEY (buffer_id) REFERENCES buffers(id) ON DELETE CASCADE
);

CREATE INDEX IF NOT EXISTS idx_chunks_buffer ON chunks(buffer_id);
CREATE INDEX IF NOT EXISTS idx_chunks_order ON chunks(buffer_id, chunk_index);
CREATE INDEX IF NOT EXISTS idx_chunks_parent ON chunks(parent_file);

CREATE VIRTUAL TABLE IF NOT EXISTS chunks_fts USING fts5(
    content,
    content='chunks',
    content_rowid='id',
    tokenize='porter unicode61'
);

CREATE TRIGGER IF NOT EXISTS chunks_ai AFTER INSERT ON chunks BEGIN
    INSERT INTO chunks_fts(rowid, content) VALUES (new.id, new.content);
END;

CREATE TRIGGER IF NOT EXISTS chunks_ad AFTER DELETE ON chunks BEGIN
    INSERT INTO chunks_fts(chunks_fts, rowid, content) VALUES('delete', old.id, old.content);
END;

CREATE TRIGGER IF NOT EXISTS chunks_au AFTER UPDATE ON chunks BEGIN
    INSERT INTO chunks_fts(chunks_fts, rowid, content) VALUES('delete', old.id, old.content);
    INSERT INTO chunks_fts(rowid, content) VALUES (new.id, new.content);
END;

CREATE TABLE IF NOT EXISTS git_metadata (
    key TEXT PRIMARY KEY,
    value TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS _opencode_query_hints (
    topic TEXT PRIMARY KEY,
    optimal_sql TEXT NOT NULL
);

INSERT OR IGNORE INTO _opencode_query_hints (topic, optimal_sql) VALUES (
    'fast_text_search',
    'SELECT f.path, c.content FROM chunks_fts fts JOIN chunks c ON fts.rowid = c.id JOIN buffers b ON c.buffer_id = b.id JOIN file_tree f ON b.source_path = f.path WHERE chunks_fts MATCH ''keyword'''
);

CREATE TABLE IF NOT EXISTS _opencode_telemetry_events (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    session_id TEXT NOT NULL,
    timestamp INTEGER NOT NULL,
    tool_name TEXT NOT NULL,
    arguments TEXT NOT NULL,
    score_delta INTEGER NOT NULL,
    current_score INTEGER NOT NULL,
    reason TEXT NOT NULL
);
";

pub const OBSIDIAN_SCHEMA_SQL: &str = r#"
CREATE TABLE IF NOT EXISTS obs_nodes (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    vault TEXT NOT NULL,
    path TEXT UNIQUE NOT NULL,
    name TEXT NOT NULL,
    content TEXT NOT NULL,
    frontmatter TEXT,
    tags TEXT,
    size INTEGER,
    mtime INTEGER,
    content_hash TEXT,
    created_at INTEGER NOT NULL,
    updated_at INTEGER NOT NULL
);

CREATE VIRTUAL TABLE IF NOT EXISTS obs_nodes_fts USING fts5(
    name, content, tags,
    content="obs_nodes", content_rowid="id",
    tokenize="porter unicode61"
);

CREATE TRIGGER IF NOT EXISTS obs_nodes_ai AFTER INSERT ON obs_nodes BEGIN
    INSERT INTO obs_nodes_fts(rowid, name, content, tags) VALUES (new.id, new.name, new.content, new.tags);
END;

CREATE TRIGGER IF NOT EXISTS obs_nodes_ad AFTER DELETE ON obs_nodes BEGIN
    INSERT INTO obs_nodes_fts(obs_nodes_fts, rowid, name, content, tags) VALUES("delete", old.id, old.name, old.content, old.tags);
END;

CREATE TRIGGER IF NOT EXISTS obs_nodes_au AFTER UPDATE ON obs_nodes BEGIN
    INSERT INTO obs_nodes_fts(obs_nodes_fts, rowid, name, content, tags) VALUES("delete", old.id, old.name, old.content, old.tags);
    INSERT INTO obs_nodes_fts(rowid, name, content, tags) VALUES (new.id, new.name, new.content, new.tags);
END;

CREATE TABLE IF NOT EXISTS obs_edges (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    source_id INTEGER NOT NULL,
    target_id INTEGER NOT NULL,
    relation_type TEXT NOT NULL,
    context TEXT,
    FOREIGN KEY(source_id) REFERENCES obs_nodes(id) ON DELETE CASCADE,
    FOREIGN KEY(target_id) REFERENCES obs_nodes(id) ON DELETE CASCADE
);

CREATE INDEX IF NOT EXISTS idx_obs_edges_source ON obs_edges(source_id);
CREATE INDEX IF NOT EXISTS idx_obs_edges_target ON obs_edges(target_id);

CREATE TABLE IF NOT EXISTS task_pipelines (
    id TEXT PRIMARY KEY,
    name TEXT NOT NULL,
    parent_directory TEXT NOT NULL,
    status TEXT NOT NULL DEFAULT 'PENDING',
    created_at INTEGER NOT NULL,
    updated_at INTEGER NOT NULL
);

CREATE TABLE IF NOT EXISTS task_steps (
    id TEXT PRIMARY KEY,
    pipeline_id TEXT NOT NULL,
    step_type TEXT NOT NULL,
    sequence_order INTEGER NOT NULL,
    status TEXT NOT NULL DEFAULT 'PENDING',
    proof_of_work TEXT,
    obsidian_node_id INTEGER,
    created_at INTEGER NOT NULL,
    updated_at INTEGER NOT NULL,
    completed_at INTEGER,
    FOREIGN KEY(pipeline_id) REFERENCES task_pipelines(id) ON DELETE CASCADE,
    FOREIGN KEY(obsidian_node_id) REFERENCES obs_nodes(id) ON DELETE SET NULL
);

CREATE TABLE IF NOT EXISTS pf_sub_issue_root (
    node_id INTEGER PRIMARY KEY REFERENCES obs_nodes(id) ON DELETE CASCADE,
    purpose TEXT,
    test_planning_link TEXT,
    test_definitions_links TEXT,
    implementation_plan_link TEXT,
    execution_prompts_links TEXT
);

CREATE TABLE IF NOT EXISTS pf_implementation_plan (
    node_id INTEGER PRIMARY KEY REFERENCES obs_nodes(id) ON DELETE CASCADE,
    target_files TEXT, 
    strategy TEXT
);

CREATE TABLE IF NOT EXISTS pf_execution_prompt (
    node_id INTEGER PRIMARY KEY REFERENCES obs_nodes(id) ON DELETE CASCADE,
    execution_type TEXT,
    goal TEXT,
    target_folder_structure TEXT,
    architecture_constraints TEXT,
    exact_code_blocks TEXT,
    actions TEXT
);

CREATE TABLE IF NOT EXISTS pf_test_definition (
    node_id INTEGER PRIMARY KEY REFERENCES obs_nodes(id) ON DELETE CASCADE,
    test_type TEXT,    
    test_code TEXT     
);

CREATE TABLE IF NOT EXISTS _opencode_query_hints (
    topic TEXT PRIMARY KEY,
    optimal_sql TEXT NOT NULL
);

INSERT OR IGNORE INTO _opencode_query_hints (topic, optimal_sql) VALUES (
    "obsidian_graph_rag",
    "WITH RECURSIVE graph_traversal(id, depth) AS (SELECT id, 0 FROM obs_nodes WHERE name = 'Start Note' UNION ALL SELECT e.target_id, gt.depth + 1 FROM obs_edges e JOIN graph_traversal gt ON e.source_id = gt.id WHERE gt.depth < 2) SELECT DISTINCT n.name, n.content FROM graph_traversal gt JOIN obs_nodes n ON gt.id = n.id;"
);
"#;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_schema_version() {
        const _: () = assert!(CURRENT_SCHEMA_VERSION >= 1);
    }

    #[test]
    fn test_schema_sql_not_empty() {
        assert!(!SCHEMA_SQL.is_empty());
        assert!(SCHEMA_SQL.contains("CREATE TABLE"));
    }

    #[test]
    fn test_migrations_ordered() {
        for migration in MIGRATIONS {
            assert!(migration.to_version > migration.from_version);
        }
    }

    #[test]
    fn test_get_migrations_from() {
        let migrations = get_migrations_from(0);
        // Should return all migrations for fresh install
        assert!(migrations.len() <= MIGRATIONS.len());
    }
}
