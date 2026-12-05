//! Implementation of the `kv list` command.

use crate::error::Result;

/// Executes the `kv list` command.
pub async fn handle(prefix: Option<String>, limit: Option<usize>) -> Result<Vec<String>> {
    // TODO: Implement actual Turso AgentFS SDK functionality
    Ok(Default::default())
}

#[cfg(test)]
mod tests;
