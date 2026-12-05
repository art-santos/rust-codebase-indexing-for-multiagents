pub mod types;

use crate::error::Result;
pub use types::ValidByteStart;

pub struct Raw {
    pub text: String,
}
pub struct Tokenized {
    pub text: String,
    pub token_count: usize,
}
pub struct Embedded {
    pub text: String,
    pub token_count: usize,
    pub vector: Vec<f32>,
}

pub struct Chunk<S> {
    pub start_offset: ValidByteStart,
    pub end_offset: u32,
    pub state: S,
}

impl Chunk<Raw> {
    pub fn new(start_offset: ValidByteStart, end_offset: u32, text: String) -> Self {
        Self { start_offset, end_offset, state: Raw { text } }
    }

    pub fn tokenize(self, count: usize) -> Chunk<Tokenized> {
        Chunk {
            start_offset: self.start_offset,
            end_offset: self.end_offset,
            state: Tokenized { text: self.state.text, token_count: count },
        }
    }
}

impl Chunk<Tokenized> {
    pub fn generate_vector(self, vector: Vec<f32>) -> Chunk<Embedded> {
        Chunk {
            start_offset: self.start_offset,
            end_offset: self.end_offset,
            state: Embedded { text: self.state.text, token_count: self.state.token_count, vector },
        }
    }
}

#[cfg(test)]
mod tests;
