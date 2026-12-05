pub mod types;

#[derive(Debug, Clone)]
pub struct LlmConfig {
    pub model_name: String,
    pub temperature: f32,
    pub top_p: f32,
    pub max_tokens: u32,
}

impl LlmConfig {
    pub fn new(model_name: String, temperature: f32, top_p: f32, max_tokens: u32) -> Result<Self, String> {
        if !(0.0..=2.0).contains(&temperature) {
            return Err("Temperature must be between 0.0 and 2.0".to_string());
        }
        Ok(Self { model_name, temperature, top_p, max_tokens })
    }
}

#[cfg(test)]
mod tests;
