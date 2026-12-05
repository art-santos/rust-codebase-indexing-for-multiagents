//! Implementation of the `kv get` command.

use crate::error::Result;

/// Executes the `kv get` command.
pub async fn handle(key: String) -> Result<Option<String>> {
    // TODO: Implement actual Turso AgentFS SDK functionality
    Ok(Default::default())
}

#[cfg(test)]
mod tests;
