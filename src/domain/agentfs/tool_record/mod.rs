pub mod types;

use crate::error::Result;
pub use types::{ToolId, ToolName};

pub struct Pending {
    pub input_payload: serde_json::Value,
}
pub struct Running {
    pub input_payload: serde_json::Value,
    pub started_at: u64,
}
pub struct Completed {
    pub input_payload: serde_json::Value,
    pub output_payload: serde_json::Value,
    pub started_at: u64,
    pub ended_at: u64,
}
pub struct Failed {
    pub input_payload: serde_json::Value,
    pub error_message: String,
    pub started_at: u64,
    pub ended_at: u64,
}

pub struct ToolRecord<S> {
    pub id: ToolId,
    pub name: ToolName,
    pub state: S,
}

impl ToolRecord<Pending> {
    pub fn new(id: ToolId, name: ToolName, input_payload: serde_json::Value) -> Self {
        Self { id, name, state: Pending { input_payload } }
    }

    pub fn start(self, timestamp: u64) -> ToolRecord<Running> {
        ToolRecord {
            id: self.id,
            name: self.name,
            state: Running {
                input_payload: self.state.input_payload,
                started_at: timestamp,
            },
        }
    }
}

impl ToolRecord<Running> {
    pub fn success(self, output_payload: serde_json::Value, timestamp: u64) -> ToolRecord<Completed> {
        ToolRecord {
            id: self.id,
            name: self.name,
            state: Completed {
                input_payload: self.state.input_payload,
                output_payload,
                started_at: self.state.started_at,
                ended_at: timestamp,
            },
        }
    }

    pub fn fail(self, error_message: String, timestamp: u64) -> ToolRecord<Failed> {
        ToolRecord {
            id: self.id,
            name: self.name,
            state: Failed {
                input_payload: self.state.input_payload,
                error_message,
                started_at: self.state.started_at,
                ended_at: timestamp,
            },
        }
    }
}

#[cfg(test)]
mod tests;
