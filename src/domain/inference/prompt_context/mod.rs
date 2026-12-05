pub mod types;

#[derive(Debug, Clone)]
pub struct PromptContext {
    pub system_prompt: Option<String>,
    pub context_payload: String,
    pub user_query: String,
}

impl PromptContext {
    pub fn new(system_prompt: Option<String>, context_payload: String, user_query: String) -> Self {
        Self { system_prompt, context_payload, user_query }
    }
}

#[cfg(test)]
mod tests;
