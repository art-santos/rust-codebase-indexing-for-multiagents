//! CLI layer for RLM-RS.
//!
//! Provides the command-line interface using clap, with commands
//! for initializing, managing, and querying RLM state.

/// Implementation of CLI command handlers.
pub mod commands;
/// Format formatting handlers for text/json CLI outputs.
pub mod output;
/// CLI parser module using Clap.
pub mod parser;
/// Handler for RAG codebase Q&A queries.

/// Handler for parallel batch RAG codebase Q&A queries.

/// Handler for parallel codebase directory exploration.


pub use commands::execute;
pub use output::OutputFormat;
pub use parser::{Cli, Commands};
