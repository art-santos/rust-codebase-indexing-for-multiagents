pub mod types;

#[derive(Debug, Clone)]
pub struct RrfConfig {
    pub k_factor: u32,
    pub semantic_weight: f32,
    pub lexical_weight: f32,
}

impl Default for RrfConfig {
    fn default() -> Self {
        Self { k_factor: 60, semantic_weight: 1.0, lexical_weight: 1.0 }
    }
}

#[cfg(test)]
mod tests;
