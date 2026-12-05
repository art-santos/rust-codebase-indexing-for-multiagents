//! # Opencode Search
//!
//! Semantic search, context exploration, and AST-aware codebase analysis.
//! Unified system that handles RAG via SurrealDB/SQLite, FastEmbed, and Oxc AST parsing.

#![allow(warnings)]
#![allow(clippy::all)]

#[doc(hidden)]
pub mod chunking;

#[doc(hidden)]
pub mod cli;

#[doc(hidden)]
pub mod core;

pub mod embedding;
pub mod error;

#[doc(hidden)]
pub mod io;

#[doc(hidden)]
pub mod search;

#[doc(hidden)]
pub mod storage;

#[doc(hidden)]
pub mod llm;

pub mod ast_explorer;
pub mod domain;

/// The public SDK Facade module.
pub mod sdk;

// Re-export ONLY the public SDK facade and its required boundary types
pub use sdk::AgentSearchSDK;
pub use error::{Error, Result};
pub use search::SearchResult;
pub use embedding::Embedder;
