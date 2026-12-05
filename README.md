# opencode-search

**High-performance Rust codebase indexing, hybrid semantic + BM25 search, AST dependency exploration, Obsidian knowledge graph, and AgentFS virtual filesystem — built on `libsql` / Turso (`libsql = "0.6.0"`) for multi-agent workflows.**

---

## Why `opencode-search`?

Multi-agent coding systems need fast, deterministic, and token-efficient ways to explore large codebases without loading entire repositories into context windows. `opencode-search` provides a single compiled Rust binary and library (`AgentSearchSDK`) that combines:

1. **Hybrid Codebase Indexing & Search (`libsql` + FTS5 + `vector32`)** — Indexes files into deduplicated `buffers` and `chunks`, runs BM25 keyword search via SQLite FTS5 (`chunks_fts`) and dense vector similarity via native `libsql` `vector32` cosine distance, and fuses rankings using **Reciprocal Rank Fusion (RRF, $k = 60$)**.
2. **AST Exploration & Dependency Mapping (`oxc`)** — Parses TypeScript/JavaScript ASTs using `oxc_parser` / `oxc_ast`, extracts type signatures and imports, resolves module dependencies, and caches results for sub-millisecond incremental diffs.
3. **AgentFS (Virtual Filesystem + KV + Tool Audit Log in `libsql`)** — Gives multiple AI agents a shared transactional virtual filesystem (`fs_inode`, `fs_dentry`, `fs_data`), key-value state store, and tool-call audit log backed by `libsql`, with bidirectional host sync (`push` / `pull`).
4. **Obsidian Knowledge Graph (`obsidian-parser`)** — Indexes markdown vaults into `obs_nodes` and `obs_edges` (wikilinks, backlinks, frontmatter tags) and exposes raw SQL querying for agentic reasoning.
5. **RAG & Subagent Dispatch** — Chunks, embeds, peeks, greps, and dispatches bounded chunk batches to parallel subagent workers, or runs RAG queries via Google Gemini (`ask` / `ask-batch`).

---

## How It Works (Architecture)

```text
                    ┌──────────────────────────────────────────┐
                    │         CLI (opencode-search)            │
                    │     or Rust Library (AgentSearchSDK)     │
                    └────────────────────┬─────────────────────┘
                                         │
       ┌─────────────────┬───────────────┼───────────────┬──────────────────┐
       ▼                 ▼               ▼               ▼                  ▼
┌─────────────┐   ┌─────────────┐  ┌───────────┐  ┌──────────────┐   ┌──────────────┐
│   Indexer   │   │AST Explorer │  │  Search   │  │   AgentFS    │   │Obsidian Graph│
│  & Chunkers │   │   (oxc)     │  │BM25 + Vec │  │Virtual FS/KV │   │Nodes & Edges │
└──────┬──────┘   └──────┬──────┘  └─────┬─────┘  └──────┬───────┘   └──────┬───────┘
       │                 │               │               │                  │
       └─────────────────┴───────────────┴───────────────┴──────────────────┘
                                         │
                                         ▼
                    ┌──────────────────────────────────────────┐
                    │        libsql / Turso (v0.6.0)           │
                    │  • buffers & chunks (SHA-256 deduped)    │
                    │  • chunks_fts (SQLite FTS5 BM25)         │
                    │  • vector32 (native cosine similarity)   │
                    │  • fs_inode / fs_dentry / fs_data        │
                    │  • obs_nodes / obs_edges                 │
                    └──────────────────────────────────────────┘
```

### 1. Ingestion & Chunking Pipeline (`src/core/indexer.rs`, `src/chunking/`)
- Walks target directories in parallel using `ignore` + `rayon` while automatically skipping `node_modules`, `.git`, `target`, `dist`, `.next`, `build`, and `.agentfs` database files.
- Computes content hashes (`content_hash`) so unchanged files are skipped during incremental updates (`update-workspace`).
- Splits files into byte-indexed `chunks` using selectable strategies:
  - `code` — AST/structure-aware code chunking (`src/chunking/code.rs`, `oxc_ts.rs`)
  - `semantic` — Semantic boundary chunking (`src/chunking/semantic.rs`)
  - `fixed` — Fixed-size overlapping windows (`src/chunking/fixed.rs`)
  - `parallel` — Parallel chunker for large files via memory-mapped I/O (`memmap2`)

### 2. Hybrid Search & Reciprocal Rank Fusion (`src/search/`)
- **Lexical (BM25):** Queries the FTS5 virtual table `chunks_fts` synchronized with `chunks`.
- **Semantic (Vector):** Queries `chunks.embedding` (`vector32`) directly in `libsql` using native cosine distance (`0.0` = identical, `2.0` = opposite).
- **Fusion (`src/search/rrf.rs`):** Combines ranked lexical and semantic candidate lists with Reciprocal Rank Fusion:
  $$\text{score}(d) = \sum_{L} \frac{1}{k + \text{rank}_L(d)} \quad (k = 60\text{ by default})$$
- **Embedding Providers (`src/embedding/`):** Supports Ollama, Google Gemini, DeepInfra, Baseten, and optional local FastEmbed (`--features fastembed-embeddings`).

### 3. AST Explorer (`src/ast_explorer/`)
- Uses `oxc_parser`, `oxc_ast`, and `oxc_span` to extract exported signatures, internal blocks, and resolved import graphs (`dependencies` / `dependents`) without invoking `tsc`.
- Supports incremental AST diffing (`differ.rs`) and caching (`cache.rs`).

### 4. AgentFS (`src/core/agentfs.rs`, `src/cli/commands/agentfs/`)
- Implements a POSIX-like virtual filesystem inside `libsql` (`fs_inode`, `fs_dentry`, `fs_data`, `agentfs_sync_state`), alongside a KV store and tool execution ledger.
- Agents can read, write, edit, grep, and list virtual files concurrently without mutating the host workspace until an explicit `agent-fs sync pull` flushes changes back to disk.

### 5. Persistent Repo Tree & Ephemeral Querying (`tree`, `query`)
- `tree`: Maintains a repo-local index in `<repo_root>/.opencode/rlm.db` for fast structural SQL queries over `file_tree`, `buffers`, and `chunks`.
- `query`: Executes SQL directly against the indexed database; transformational SQL statements automatically sync AgentFS and refresh the tree index.

---

## Build & Installation

### Prerequisites
- **Rust** (edition `2024`, MSRV `1.95+`)
- **Cargo**

### Commands

```bash
# Type-check library, binary, and unit tests
cargo check --lib --bins --tests

# Run unit test suite (907 unit tests)
cargo test --lib

# Build optimized release binary and library
cargo build --release
```

Optional local FastEmbed feature:
```bash
cargo build --release --features fastembed-embeddings
```

Release outputs:
- **CLI Binary:** `target/release/opencode-search`
- **Rust Library:** `target/release/libopencode_search.rlib`

---

## Quick Start (CLI)

```bash
# 1. Initialize the database (defaults to ~/.cli-use/cli-use.db)
./target/release/opencode-search init

# 2. Index a workspace directory (incremental; add --embed to generate vectors)
./target/release/opencode-search update-workspace ./src

# 3. Hybrid search (BM25 + Vector RRF)
./target/release/opencode-search search "authentication middleware" -k 5 --preview

# 4. Extract AST signatures & dependency graph for files
./target/release/opencode-search explore src/main.rs src/lib.rs --depth 2

# 5. Locate files by glob/symbol pattern
./target/release/opencode-search locate "*Indexer*"

# 6. Query the repo-local file tree with SQL
./target/release/opencode-search tree index-all
./target/release/opencode-search tree query "SELECT path FROM file_tree LIMIT 20"

# 7. Inspect AgentFS virtual filesystem
./target/release/opencode-search agent-fs fs tree /
```

Use `--format json` on any command for machine-readable output suitable for multi-agent tool calls.

---

## Library Usage

Add `opencode-search` to your `Cargo.toml` and interact through the public `AgentSearchSDK` facade (`src/sdk.rs`):

```rust
use opencode_search::{AgentSearchSDK, Result};

#[tokio::main]
async fn main() -> Result<()> {
    let sdk = AgentSearchSDK::open("./my-index.db").await?;
    // Use sdk methods to index, chunk, and run hybrid search
    Ok(())
}
```

---

## Environment Variables

| Variable | Description | Default |
| :--- | :--- | :--- |
| `CLI_USE_DB_PATH` | Path to the primary CLI-Use `libsql` database | `~/.cli-use/cli-use.db` |
| `AGENTFS_DB_PATH` / `OPENCODE_AGENTFS_DB` | Path to the AgentFS `libsql` database | `<repo_root>/.agentfs/agentfs.db` |
| `OPENCODE_ENV_FILE` | Optional `.env` file loaded by the embedder | `.env.dev`, then `.env` in CWD |
| `OLLAMA_EMBED_DIMENSIONS` | Embedding vector dimensions | `4096` |
| `OBSIDIAN_VAULT_PATH` | Default Obsidian vault path for `obsidian index` / `update` | `./obs-vault` |

---

## Project Layout

```text
opencode-search/
├── Cargo.toml                  # Standalone manifest (libsql 0.6.0, oxc 0.137, tokio, clap)
├── Cargo.lock                  # Pinned dependency graph
├── src/
│   ├── lib.rs                  # Public crate exports (AgentSearchSDK, Error, SearchResult)
│   ├── main.rs                 # CLI entrypoint
│   ├── sdk.rs                  # Public Rust SDK facade
│   ├── storage/                # libsql connection, schema (v7), traits, FTS5 + vector32
│   ├── core/                   # Buffer, Chunk, Context, Indexer, AgentFS
│   ├── chunking/               # Code, Oxc TS, Semantic, Fixed, and Parallel chunkers
│   ├── ast_explorer/           # Oxc AST extraction, import resolution, diffing, caching
│   ├── search/                 # Hybrid search, RRF (k=60), reranker
│   ├── embedding/              # Ollama, Google, DeepInfra, Baseten, FastEmbed
│   ├── domain/                 # Domain models (agentfs, host, inference, obsidian, retrieval, session)
│   ├── llm/                    # Gemini RAG client
│   └── cli/                    # Clap parser, command handlers, text/json/ndjson formatters
├── tests/                      # E2E test suites
└── benches/                    # Criterion benchmarks
```
