//! Implementation of the `tools list` command.

use crate::error::Result;

/// Executes the `tools list` command.
pub async fn handle(name: Option<String>, limit: Option<usize>) -> Result<Vec<String>> {
    // TODO: Implement actual Turso AgentFS SDK functionality
    Ok(Default::default())
}

#[cfg(test)]
mod tests;
