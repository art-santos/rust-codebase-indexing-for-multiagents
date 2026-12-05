//! Storage layer for CLI-Use.
//!
//! Provides persistent storage for CLI-Use state using `libSQL`. The storage
//! layer handles contexts, buffers, chunks, and metadata asynchronously.

/// Schema definitions and table structures.
pub mod schema;
/// libSQL backend storage implementation.
pub mod libsql;
/// Storage traits defining backend interfaces.
pub mod traits;

pub use schema::{CURRENT_SCHEMA_VERSION, SCHEMA_SQL};
pub use libsql::SqliteStorage;
pub use traits::{Storage, StorageStats};

/// Default database file name.
pub const DEFAULT_DB_NAME: &str = "cli-use.db";

/// Default database path relative to project root.
pub const DEFAULT_DB_PATH: &str = ".cli-use/cli-use.db";
