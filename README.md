# opencode-search

Standalone Rust codebase search, AST exploration, Obsidian knowledge graph, and AgentFS virtual filesystem backed by `libsql` / Turso (`libsql = "0.6.0"`).

## Build & Test

```bash
# Type-check all targets
cargo check --all-targets

# Run test suite
cargo test

# Build optimized release binary and library
cargo build --release
```

Release outputs:
- Binary: `target/release/opencode-search`
- Library: `target/release/libopencode_search.rlib`

## CLI Usage

```bash
./target/release/opencode-search --help
```

## Library Usage

Add `opencode-search` as a dependency in your `Cargo.toml` and import `opencode_search`.

## Environment Variables

| Variable | Description | Default |
| :--- | :--- | :--- |
| `AGENTFS_DB_PATH` / `OPENCODE_AGENTFS_DB` | Path to the AgentFS `libsql` SQLite database | `<repo_root>/.agentfs/agentfs.db` |
| `OPENCODE_ENV_FILE` | Path to an optional `.env` file loaded by the embedder | `.env.dev`, then `.env` in CWD |
| `OLLAMA_EMBED_DIMENSIONS` | Embedding vector dimensions | `4096` |
| `OBSIDIAN_VAULT_PATH` | Default Obsidian vault path for `obsidian index` / `update` | `./obs-vault` |
