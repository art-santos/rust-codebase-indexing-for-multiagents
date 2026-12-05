//! Command-line argument parsing.
//!
//! Defines the CLI structure using clap derive macros.

use clap::{Parser, Subcommand};
use std::path::PathBuf;

use crate::chunking::{DEFAULT_CHUNK_SIZE, DEFAULT_OVERLAP};

/// Opencode Search: Semantic search, AST exploration, and RAG.
///
/// A CLI tool for handling large context files via chunking and
/// recursive sub-LLM calls.
#[derive(Parser, Debug)]
#[command(name = "opencode-search")]
#[command(version, about, long_about = None)]
#[command(propagate_version = true)]
pub struct Cli {
    /// Path to the CLI-Use database file.
    ///
    /// Defaults to `~/.cli-use/cli-use.db` (user home directory) for global stability.
    #[arg(short, long, env = "CLI_USE_DB_PATH")]
    pub db_path: Option<PathBuf>,

    /// Enable verbose output.
    #[arg(short, long, global = true)]
    pub verbose: bool,

    /// Output format (text, json).
    #[arg(long, default_value = "text", global = true)]
    pub format: String,

    /// The subcommand to execute.
    #[command(subcommand)]
    pub command: Commands,
}

/// Available CLI commands.
#[derive(Subcommand, Debug)]
pub enum Commands {
    /// Initialize the CLI-Use database.
    ///
    /// Creates the database file and schema if they don't exist.
    #[command(after_help = r#"Examples:
  opencode-search init                    # Initialize in current directory
  opencode-search init --force            # Re-initialize (destroys existing data)
  opencode-search --db-path ./my.db init  # Initialize with custom path
"#)]
    Init {
        /// Force re-initialization (destroys existing data).
        #[arg(short, long)]
        force: bool,

        /// Vector dimension size for the database schema.
        #[arg(long, default_value = "4096")]
        dimensions: usize,
    },

    /// Manage AgentFS operations
    AgentFs {
        #[command(subcommand)]
        command: AgentFsCommands,
    },

    /// Extract AST type signatures and resolve imports using oxc.
    #[command(after_help = r#"Examples:
  opencode-search explore src/main.rs src/lib.rs --depth 2
"#)]
    Explore {
        /// Files to explore.
        #[arg(required = true, num_args = 1..)]
        files: Vec<String>,

        /// Import resolution depth.
        #[arg(short, long, default_value_t = 1)]
        depth: usize,

        /// Return raw code instead of AST signatures.
        #[arg(long)]
        raw: bool,

        /// Return only the recursive dependency list up to depth, hiding AST signatures/code.
        #[arg(long)]
        dependencies_only: bool,
    },

    /// Safely update the index for modified or new files (max 200 file changes).
    #[command(after_help = r#"Examples:
  opencode-search update-workspace packages/core-payments packages/db --embed
"#)]
    UpdateWorkspace {
        /// The directories to scan.
        #[arg(required = true, num_args = 1..)]
        dirs: Vec<PathBuf>,

        /// Comma-separated list of directories to ignore.
        #[arg(long, default_value = "node_modules,dist,.turbo,.next,target,build,.git,.cli-use,zipfy-sdk,tooling-prompt-factory,docs,api-collection")]
        ignore: String,

        /// File extensions to include (comma separated).
        #[arg(long, default_value = "rs,ts,tsx,js,jsx,md,json,toml")]
        extensions: String,

        /// Automatically generate embeddings for all loaded files.
        #[arg(short, long, default_value_t = true)]
        embed: bool,
    },

    /// DANGEROUS: Force a complete re-embedding of the entire workspace, ignoring cached hashes.
    #[command(after_help = r#"Examples:
  opencode-search rebuild-workspace packages/core-payments packages/db --force
"#)]
    RebuildWorkspace {
        /// The directories to scan.
        #[arg(required = true, num_args = 1..)]
        dirs: Vec<PathBuf>,

        /// Comma-separated list of directories to ignore.
        #[arg(long, default_value = "node_modules,dist,.turbo,.next,target,build,.git,.cli-use,zipfy-sdk,tooling-prompt-factory,docs,api-collection")]
        ignore: String,

        /// File extensions to include (comma separated).
        #[arg(long, default_value = "rs,ts,tsx,js,jsx,md,json,toml")]
        extensions: String,

        /// Force a complete rebuild (destroys existing data).
        #[arg(short, long)]
        force: bool,
    },

    /// Locate files instantly using indexed workspace metadata.
    #[command(after_help = r#"Examples:
  opencode-search locate "*PaymentAggregate*"
"#)]
    Locate {
        /// Glob pattern to match file paths (e.g. "*payment*").
        pattern: String,
    },

    /// Statefully query and explore the codebase in an ephemeral, runtime-mounted database.
    #[command(after_help = r#"Examples:
  opencode-search query --ingest "packages/core-payments" --sql "SELECT count(*) FROM buffers"
"#)]
    Query {
        /// Optional file path or directory to ingest into the ephemeral database before querying.
        #[arg(short, long)]
        ingest: Option<String>,

        /// Optional SQL query to run against the persistent file tree database to dynamically discover paths for ingestion.
        #[arg(long)]
        tree_query: Option<String>,

        /// Comma-separated list of directories to ignore during ingestion.
        #[arg(long, default_value = "node_modules,dist,.turbo,.next,target,build,.git,.cli-use,zipfy-sdk,tooling-prompt-factory,docs,api-collection")]
        ignore: String,

        /// Extensions to scan during ingestion.
        #[arg(long, default_value = "rs,ts,tsx,js,jsx,md,json,toml")]
        extensions: String,

        /// Raw SQL SELECT query to execute against the ephemeral mounted database.
        sql: String,
    },

    /// Manage and query the persistent, repo-local file tree database.
    #[command(after_help = r#"Examples:
  opencode-search tree index-all
  opencode-search tree query "SELECT path FROM file_tree WHERE path LIKE '%ProcessPayment%'"
"#)]
    Tree {
        #[command(subcommand)]
        command: TreeCommands,
    },

    /// Manage and query the persistent Obsidian Knowledge Graph database.
    Obsidian {
        #[command(subcommand)]
        command: ObsidianCommands,
    },

    /// Show current CLI-Use state status.
    Status,

    /// Reset CLI-Use state (delete all data).
    Reset {
        /// Skip confirmation prompt.
        #[arg(short = 'y', long)]
        yes: bool,
    },

    /// Load a context file into a buffer.
    #[command(after_help = r#"Examples:
  opencode-search load large_file.txt                      # Load with semantic chunking
  opencode-search load src/main.rs --name main-source      # Load with custom name
  opencode-search load src/lib.rs --chunker code           # Code-aware chunking
  opencode-search load doc.md --chunker fixed --chunk-size 2000
  opencode-search load big.log --chunker parallel          # Parallel for large files
  opencode-search --format json load file.txt | jq '.buffer_id'
"#)]
    Load {
        /// Path to the context file or directory.
        file: PathBuf,

        /// Optional name for the buffer.
        #[arg(short, long)]
        name: Option<String>,

        /// Chunking strategy (fixed, semantic, code, parallel).
        #[arg(short, long, default_value = "semantic")]
        chunker: String,

        /// Chunk size in characters.
        #[arg(long, default_value_t = DEFAULT_CHUNK_SIZE)]
        chunk_size: usize,

        /// Overlap between chunks in characters.
        #[arg(long, default_value_t = DEFAULT_OVERLAP)]
        overlap: usize,
    },

    /// List all buffers.
    #[command(name = "list", alias = "ls")]
    #[command(after_help = r#"Examples:
  opencode-search list                            # List all buffers
  opencode-search ls                              # Alias for list
  opencode-search --format json list | jq '.[].name'
"#)]
    ListBuffers,

    /// Show buffer details.
    #[command(name = "show")]
    #[command(after_help = r#"Examples:
  opencode-search show main-source                # Show buffer by name
  opencode-search show 1                          # Show buffer by ID
  opencode-search show 1 --chunks                 # Include chunk list
  opencode-search --format json show 1            # JSON output
"#)]
    ShowBuffer {
        /// Buffer ID or name.
        buffer: String,

        /// Show chunks as well.
        #[arg(short, long)]
        chunks: bool,
    },

    /// Delete a buffer.
    #[command(name = "delete", alias = "rm")]
    DeleteBuffer {
        /// Buffer ID or name.
        buffer: String,

        /// Skip confirmation prompt.
        #[arg(short = 'y', long)]
        yes: bool,
    },

    /// Peek at buffer content.
    Peek {
        /// Buffer ID or name.
        buffer: String,

        /// Start offset in bytes.
        #[arg(long, default_value = "0")]
        start: usize,

        /// End offset in bytes (default: start + 3000).
        #[arg(long)]
        end: Option<usize>,
    },

    /// Search buffer content with regex.
    Grep {
        /// Buffer ID or name.
        buffer: String,

        /// Search pattern (regex).
        pattern: String,

        /// Maximum number of matches.
        #[arg(short = 'n', long, default_value = "20")]
        max_matches: usize,

        /// Context window size around matches.
        #[arg(short, long, default_value = "120")]
        window: usize,

        /// Case-insensitive search.
        #[arg(short, long)]
        ignore_case: bool,
    },

    /// Get chunk indices for a buffer.
    ChunkIndices {
        /// Buffer ID or name.
        buffer: String,

        /// Chunk size in characters.
        #[arg(long, default_value_t = DEFAULT_CHUNK_SIZE)]
        chunk_size: usize,

        /// Overlap between chunks in characters.
        #[arg(long, default_value_t = DEFAULT_OVERLAP)]
        overlap: usize,
    },

    /// Write chunks to files.
    WriteChunks {
        /// Buffer ID or name.
        buffer: String,

        /// Output directory.
        #[arg(short, long, default_value = ".cli-use/chunks")]
        out_dir: PathBuf,

        /// Chunk size in characters.
        #[arg(long, default_value_t = DEFAULT_CHUNK_SIZE)]
        chunk_size: usize,

        /// Overlap between chunks in characters.
        #[arg(long, default_value_t = DEFAULT_OVERLAP)]
        overlap: usize,

        /// Filename prefix.
        #[arg(long, default_value = "chunk")]
        prefix: String,
    },

    /// Add text to a buffer (intermediate results).
    AddBuffer {
        /// Buffer name.
        name: String,

        /// Content to add (reads from stdin if not provided).
        content: Option<String>,
    },

    /// Update an existing buffer with new content.
    ///
    /// Re-chunks the buffer and incrementally updates embeddings.
    #[command(after_help = r#"Examples:
  cat updated.txt | opencode-search update main-source   # Update from stdin
  opencode-search update my-buffer "new content"         # Update with inline content
  opencode-search update my-buffer --embed               # Update and generate embeddings
  opencode-search update my-buffer --chunk-size 500      # Custom chunk size"#)]
    #[command(alias = "update")]
    UpdateBuffer {
        /// Buffer ID or name.
        buffer: String,

        /// New content (reads from stdin if not provided).
        content: Option<String>,

        /// Automatically embed new chunks after update.
        #[arg(short, long)]
        embed: bool,

        /// Chunking strategy (semantic, fixed, parallel).
        #[arg(long, default_value = "semantic")]
        strategy: String,

        /// Chunk size in characters.
        #[arg(long, default_value_t = DEFAULT_CHUNK_SIZE)]
        chunk_size: usize,

        /// Chunk overlap in characters.
        #[arg(long, default_value_t = DEFAULT_OVERLAP)]
        overlap: usize,
    },

    /// Export all buffers to a file.
    ExportBuffers {
        /// Output file path (stdout if not specified).
        #[arg(short, long)]
        output: Option<PathBuf>,

        /// Pretty-print if JSON format.
        #[arg(short, long)]
        pretty: bool,
    },

    /// Set or get context variables.
    #[command(name = "var")]
    Variable {
        /// Variable name.
        name: String,

        /// Value to set (omit to get current value).
        value: Option<String>,

        /// Delete the variable.
        #[arg(short, long)]
        delete: bool,
    },

    /// Set or get global variables.
    Global {
        /// Variable name.
        name: String,

        /// Value to set (omit to get current value).
        value: Option<String>,

        /// Delete the variable.
        #[arg(short, long)]
        delete: bool,
    },

    /// Search chunks using hybrid semantic + BM25 search.
    ///
    /// Returns chunk IDs and scores. Use `chunk get <id>` to retrieve content.
    #[command(after_help = r#"Examples:
  opencode-search search "error handling"                  # Hybrid search (default)
  opencode-search search "authentication" -k 5             # Top 5 results
  opencode-search search "config" --mode bm25              # BM25 keyword search only
  opencode-search search "API" --mode semantic             # Semantic search only
  opencode-search search "bug fix" --buffer main-source    # Filter by buffer
  opencode-search search "auth" --preview                  # Include content preview
  opencode-search --format json search "test" | jq '.results[].chunk_id'
"#)]
    Search {
        /// Search query text.
        query: String,

        /// Maximum number of file results to return.
        #[arg(short = 'k', long, default_value = "10")]
        top_k: usize,

        /// Maximum number of chunks to return per file.
        #[arg(short = 'c', long, default_value = "3")]
        max_chunks_per_file: usize,

        /// Minimum similarity threshold (0.0-1.0).
        #[arg(short, long, default_value = "0.3")]
        threshold: f32,

        /// Search mode: hybrid, semantic, bm25.
        #[arg(short, long, default_value = "hybrid")]
        mode: String,

        /// RRF k parameter for rank fusion.
        #[arg(long, default_value = "60")]
        rrf_k: u32,

        /// Filter by buffer ID or name.
        #[arg(short, long)]
        buffer: Option<String>,

        /// Include content preview in results.
        #[arg(short, long)]
        preview: bool,

        /// Preview length in characters.
        #[arg(long, default_value = "150")]
        preview_len: usize,

        /// Return only a unique list of file paths, hiding chunk content and scores.
        #[arg(long)]
        paths_only: bool,

        /// Return the parsed AST signature of the files matched by the search.
        #[arg(long)]
        explore_ast: bool,

        /// Recursively trace imports up to this depth when exploring AST.
        #[arg(long, default_value_t = 1)]
        explore_depth: usize,

        /// If exploring, return the full raw source files instead of AST signatures.
        #[arg(long)]
        explore_raw: bool,
    },

    /// Ask a question about the codebase using RAG with Google Gemini.
    #[command(after_help = r#"Examples:
  opencode-search ask "how do billing pipelines work?"
  opencode-search ask "what is the hybrid search strategy?" -k 5
"#)]
    Ask {
        /// The question to ask the codebase.
        query: String,

        /// Maximum number of file results to return.
        #[arg(short = 'k', long, default_value = "10")]
        top_k: usize,

        /// Maximum number of chunks to return per file.
        #[arg(short = 'c', long, default_value = "3")]
        max_chunks_per_file: usize,

        /// Minimum similarity threshold (0.0-1.0).
        #[arg(short, long, default_value = "0.3")]
        threshold: f32,

        /// Search mode: hybrid, semantic, bm25.
        #[arg(short, long, default_value = "hybrid")]
        mode: String,

        /// RRF k parameter for rank fusion.
        #[arg(long, default_value = "60")]
        rrf_k: u32,

        /// Filter by buffer ID or name.
        #[arg(short, long)]
        buffer: Option<String>,

        /// LLM model to use for generation (defaults to gemini-2.5-flash).
        #[arg(long, default_value = "gemini-2.5-flash")]
        model: String,

        /// Custom system instruction to override the default RAG persona.
        #[arg(long)]
        system_prompt: Option<String>,

        /// Extra context to inject BEFORE the code snippets.
        #[arg(long)]
        prompt_prefix: Option<String>,

        /// Extra context to inject AFTER the code snippets.
        #[arg(long)]
        prompt_suffix: Option<String>,

        /// LLM generation temperature (e.g., 0.0 for deterministic).
        #[arg(long)]
        temperature: Option<f32>,

        /// LLM Top-P sampling threshold.
        #[arg(long)]
        top_p: Option<f32>,

        /// LLM Top-K token sampling parameter.
        #[arg(long)]
        top_k_model: Option<u32>,

        /// Enable "thinking" mode for supported Gemini models.
        #[arg(long)]
        thinking: bool,
    },

    /// Ask multiple questions in parallel about the codebase using RAG.
    ///
    /// Reads a JSON array of questions from stdin and outputs a JSON array of answers.
    #[command(after_help = r#"Examples:
  echo '["how do billing pipelines work?", "where is context-explorer?"]' | opencode-search ask-batch
"#)]
    AskBatch {
        /// Maximum number of file results to return per query.
        #[arg(short = 'k', long, default_value = "10")]
        top_k: usize,

        /// Minimum similarity threshold (0.0-1.0).
        #[arg(short, long, default_value = "0.3")]
        threshold: f32,

        /// Search mode: hybrid, semantic, bm25.
        #[arg(short, long, default_value = "hybrid")]
        mode: String,

        /// RRF k parameter for rank fusion.
        #[arg(long, default_value = "60")]
        rrf_k: u32,

        /// Filter by buffer ID or name.
        #[arg(short, long)]
        buffer: Option<String>,

        /// LLM model to use for generation (defaults to gemini-2.5-flash).
        #[arg(long, default_value = "gemini-2.5-flash")]
        model: String,

        /// Custom system instruction to override the default RAG persona.
        #[arg(long)]
        system_prompt: Option<String>,

        /// Extra context to inject BEFORE the code snippets.
        #[arg(long)]
        prompt_prefix: Option<String>,

        /// Extra context to inject AFTER the code snippets.
        #[arg(long)]
        prompt_suffix: Option<String>,

        /// LLM generation temperature (e.g., 0.0 for deterministic).
        #[arg(long)]
        temperature: Option<f32>,

        /// LLM Top-P sampling threshold.
        #[arg(long)]
        top_p: Option<f32>,

        /// LLM Top-K token sampling parameter.
        #[arg(long)]
        top_k_model: Option<u32>,

        /// Enable "thinking" mode for supported Gemini models.
        #[arg(long)]
        thinking: bool,
    },

    /// Explore an entire directory in parallel, explaining all files while respecting ignore lists.
    #[command(after_help = r#"Examples:
  opencode-search explore-dir packages/core-payments/src/domain --ignore "node_modules,dist"
"#)]
    ExploreDir {
        /// The directory to explore.
        dir: PathBuf,

        /// Comma-separated list of directories to ignore.
        #[arg(long, default_value = "node_modules,dist,.turbo,.next,target,build,.git,.cli-use,zipfy-sdk,tooling-prompt-factory,docs,api-collection")]
        ignore: String,

        /// File extensions to include (comma separated).
        #[arg(long, default_value = "rs,ts,tsx,js,jsx,md,json,toml")]
        extensions: String,

        /// LLM model to use for generation (defaults to gemini-2.5-flash).
        #[arg(long, default_value = "gemini-2.5-flash")]
        model: String,

        /// Custom system instruction to override the default RAG persona.
        #[arg(long)]
        system_prompt: Option<String>,

        /// Extra context to inject BEFORE the code snippets.
        #[arg(long)]
        prompt_prefix: Option<String>,

        /// Extra context to inject AFTER the code snippets.
        #[arg(long)]
        prompt_suffix: Option<String>,

        /// LLM generation temperature (e.g., 0.0 for deterministic).
        #[arg(long)]
        temperature: Option<f32>,

        /// LLM Top-P sampling threshold.
        #[arg(long)]
        top_p: Option<f32>,

        /// LLM Top-K token sampling parameter.
        #[arg(long)]
        top_k_model: Option<u32>,

        /// Enable "thinking" mode for supported Gemini models.
        #[arg(long)]
        thinking: bool,
    },

    /// Aggregate findings from analyst subagents.
    ///
    /// Reads JSON findings from stdin or a buffer, groups by relevance,
    /// deduplicates, and outputs a synthesizer-ready report.
    #[command(after_help = r#"Examples:
  cat findings.json | opencode-search aggregate           # Aggregate from stdin
  opencode-search aggregate --buffer findings             # Read from buffer
  opencode-search aggregate --min-relevance medium        # Filter low relevance
  opencode-search --format json aggregate | jq '.findings'

Input format (JSON array of analyst findings):
[
  {"chunk_id": 12, "relevance": "high", "findings": ["..."], "summary": "..."},
  {"chunk_id": 27, "relevance": "medium", "findings": ["..."], "summary": "..."}
]"#)]
    Aggregate {
        /// Read findings from a buffer instead of stdin.
        #[arg(short, long)]
        buffer: Option<String>,

        /// Minimum relevance to include (none, low, medium, high).
        #[arg(long, default_value = "low")]
        min_relevance: String,

        /// Group findings by this field (`chunk_id`, `relevance`, `none`).
        #[arg(long, default_value = "relevance")]
        group_by: String,

        /// Sort findings by this field (`relevance`, `chunk_id`, `findings_count`).
        #[arg(long, default_value = "relevance")]
        sort_by: String,

        /// Store aggregated results in a new buffer with this name.
        #[arg(short, long)]
        output_buffer: Option<String>,
    },

    /// Dispatch chunks for parallel subagent processing.
    ///
    /// Splits chunks into batches suitable for parallel subagent analysis.
    /// Returns batch assignments with chunk IDs and metadata.
    #[command(after_help = r#"Examples:
  opencode-search dispatch my-buffer                     # Dispatch all chunks
  opencode-search dispatch my-buffer --batch-size 5      # 5 chunks per batch
  opencode-search dispatch my-buffer --workers 4         # Split into 4 batches
  opencode-search dispatch my-buffer --query "error"     # Only relevant chunks
  opencode-search --format json dispatch my-buffer       # JSON for orchestrator"#)]
    Dispatch {
        /// Buffer ID or name.
        buffer: String,

        /// Number of chunks per batch (overrides --workers).
        #[arg(long, default_value = "10")]
        batch_size: usize,

        /// Number of worker batches to create (alternative to --batch-size).
        #[arg(long)]
        workers: Option<usize>,

        /// Filter to chunks matching this search query.
        #[arg(short, long)]
        query: Option<String>,

        /// Search mode for query filtering (hybrid, semantic, bm25).
        #[arg(long, default_value = "hybrid")]
        mode: String,

        /// Minimum similarity threshold for query filtering.
        #[arg(long, default_value = "0.3")]
        threshold: f32,
    },

    /// Chunk operations (get, list, embed).
    #[command(subcommand)]
    Chunk(ChunkCommands),
}

/// Chunk subcommands for pass-by-reference retrieval.
#[derive(Subcommand, Debug)]
pub enum ChunkCommands {
    /// Get a chunk by ID.
    ///
    /// Returns the chunk content and metadata. This is the primary
    /// pass-by-reference retrieval mechanism for subagents.
    #[command(after_help = r#"Examples:
  opencode-search chunk get 42                    # Get chunk content
  opencode-search chunk get 42 --metadata         # Include byte range, token count
  opencode-search --format json chunk get 42      # JSON output for programmatic use
"#)]
    Get {
        /// Chunk ID.
        id: i64,

        /// Include metadata in output.
        #[arg(short, long)]
        metadata: bool,
    },

    /// List chunks for a buffer.
    #[command(after_help = r#"Examples:
  opencode-search chunk list main-source          # List chunk IDs
  opencode-search chunk list 1 --preview          # Show content preview
  opencode-search --format json chunk list 1 | jq '.[].id'
"#)]
    List {
        /// Buffer ID or name.
        buffer: String,

        /// Show content preview.
        #[arg(short, long)]
        preview: bool,

        /// Preview length in characters.
        #[arg(long, default_value = "100")]
        preview_len: usize,
    },

    /// Generate embeddings for buffer chunks.
    #[command(after_help = r#"Examples:
  opencode-search chunk embed main-source         # Generate embeddings
  opencode-search chunk embed 1 --force           # Re-embed existing chunks
"#)]
    Embed {
        /// Buffer ID or name.
        buffer: String,

        /// Re-embed even if already embedded.
        #[arg(short, long)]
        force: bool,
    },

    /// Show embedding status for buffers.
    Status,
}

/// Persistent tree subcommands for repository-local file structures.
#[derive(Subcommand, Debug)]
pub enum TreeCommands {
    /// Update specific paths in the persistent tree database.
    Update {
        /// The directories or files to scan and update in the tree index.
        #[arg(required = true, num_args = 1..)]
        paths: Vec<String>,

        /// Comma-separated list of directories to ignore.
        #[arg(long, default_value = "node_modules,dist,.turbo,.next,target,build,.git,.cli-use,zipfy-sdk,tooling-prompt-factory,docs,api-collection")]
        ignore: String,

        /// Extensions to scan during ingestion.
        #[arg(long, default_value = "rs,ts,tsx,js,jsx,md,json,toml")]
        extensions: String,
    },
    /// Wipes and rebuilds the entire file tree index starting from the repository root.
    IndexAll {
        /// Comma-separated list of directories to ignore.
        #[arg(long, default_value = "node_modules,dist,.turbo,.next,target,build,.git,.cli-use,zipfy-sdk,tooling-prompt-factory,docs,api-collection")]
        ignore: String,

        /// Extensions to scan during ingestion.
        #[arg(long, default_value = "rs,ts,tsx,js,jsx,md,json,toml")]
        extensions: String,
    },
    /// Execute raw SQL query against the persistent repo-local file tree database.
    Query {
        /// Raw SQL SELECT query (SQLite syntax) to run on the file_tree table.
        sql: String,
    },
    /// Merges a session-specific copy database back to the main file tree database and updates the git commit hash.
    Merge {
        /// The session ID whose copy database should be merged.
        #[arg(long)]
        session: String,

        /// The commit hash to write into the schema to track when the persistent DB was last changed.
        #[arg(long)]
        commit: String,
    },
}

/// Persistent Obsidian Knowledge Graph subcommands.
#[derive(Subcommand, Debug, Clone)]
pub enum AgentFsCommands {
    /// Synchronizes changes from host into AgentFS codebase directory
    PushCodebase,
    /// Synchronizes changes from host into AgentFS obsidian directory
    PushObsidian,
    /// Pulls AgentFS codebase changes to host
    PullCodebase,
    /// Pulls AgentFS obsidian changes to host
    PullObsidian,
    /// Key-Value store operations
    #[command(subcommand)]
    Kv(KvSubcommands),
    /// FileSystem operations
    #[command(subcommand)]
    Fs(FsSubcommands),
    /// Tool tracking and auditing
    #[command(subcommand)]
    Tools(ToolsSubcommands),
}

#[derive(Subcommand, Debug, Clone)]
pub enum KvSubcommands {
    Set { key: String, value: String },
    Get { key: String },
    Delete { key: String },
    List { #[arg(long)] prefix: Option<String>, #[arg(long)] limit: Option<usize> },
    Clear,
}

#[derive(Subcommand, Debug, Clone)]
pub enum FsSubcommands {
    WriteFile { path: String, data: String },
    ReadFile { path: String },
    Mkdir { path: String },
    Readdir { path: String },
    Stat { path: String },
    Exists { path: String },
    Rm { path: String },
    Rename { old_path: String, new_path: String },
    CopyFile { src: String, dest: String },
}

#[derive(Subcommand, Debug, Clone)]
pub enum ToolsSubcommands {
    Record { name: String, input: String, output: String },
    List { #[arg(long)] name: Option<String>, #[arg(long)] limit: Option<usize> },
    Get { id: String },
    Delete { id: String },
    Clear,
}

#[derive(Subcommand, Debug)]
pub enum ObsidianCommands {
    /// Wipes and rebuilds the entire Obsidian Knowledge Graph database starting from the vault path.
    Index {
        /// Path to the Obsidian vault directory on disk.
        #[arg(env = "OBSIDIAN_VAULT_PATH", default_value = "./obs-vault")]
        vault_path: String,
    },
    /// Automatically detects and updates only the changed files in the Obsidian Knowledge Graph.
    Update {
        /// Path to the Obsidian vault directory on disk.
        #[arg(env = "OBSIDIAN_VAULT_PATH", default_value = "./obs-vault")]
        vault_path: String,
    },
    /// Execute raw SQL query (SQLite syntax) against the indexed Obsidian Knowledge Graph.
    Query {
        /// Raw SQL SELECT query to run against obs_nodes and obs_edges tables.
        sql: String,
    },
}

impl Cli {
    /// Returns the database path, using the default home-relative path if not specified.
    #[must_use]
    pub fn get_db_path(&self) -> PathBuf {
        if let Some(ref path) = self.db_path {
            path.clone()
        } else {
            // Resolve home directory dynamically for global stability across folders
            let home_dir = std::env::var("HOME")
                .or_else(|_| std::env::var("USERPROFILE"))
                .unwrap_or_else(|_| ".".to_string());
            let mut path = PathBuf::from(home_dir);
            path.push(".cli-use");
            path.push("cli-use.db");
            path
        }
    }
}
