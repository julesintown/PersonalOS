//! `pos-model-provider` — the replaceable AI boundary (briefing §15, §2.5).
//!
//! No canonical data format ever contains vendor-specific model state (§15,
//! Appendix D #2). The runtime talks to this trait; a remote provider, a local
//! llama.cpp model, or the deterministic mock all sit behind it.

use async_trait::async_trait;
use serde::{Deserialize, Serialize};

mod gemini;
pub use gemini::GeminiProvider;

/// A single turn of context handed to the model. Note: this carries only the
/// content the capability broker has already authorized (§15). The model never
/// receives ambient access to anything.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ModelRequest {
    pub system: String,
    pub user_prompt: String,
    /// Authorized source snippets (object id -> text), assembled by the runtime
    /// after the broker approved each read.
    pub context: Vec<ContextChunk>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ContextChunk {
    pub object_id: String,
    pub text: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ModelResponse {
    pub text: String,
    /// Which provider produced this (for the audit log; never stored as
    /// canonical object state).
    pub provider: String,
}

#[async_trait]
pub trait ModelProvider: Send + Sync {
    fn name(&self) -> &str;
    async fn complete(&self, req: ModelRequest) -> Result<ModelResponse, String>;
}

/// Deterministic provider for tests and offline development. It does not call
/// any network; it summarizes the authorized context so the whole pipeline
/// (broker -> authorized read -> model -> event) can be exercised without a key.
pub struct MockProvider;

#[async_trait]
impl ModelProvider for MockProvider {
    fn name(&self) -> &str {
        "mock"
    }

    async fn complete(&self, req: ModelRequest) -> Result<ModelResponse, String> {
        let n = req.context.len();
        let total: usize = req.context.iter().map(|c| c.text.len()).sum();
        let ids: Vec<&str> = req.context.iter().map(|c| c.object_id.as_str()).collect();
        let text = format!(
            "[mock summary] Based on {n} authorized object(s) ({total} chars) [{}], \
             re: \"{}\". (No real model was called — deterministic stub.)",
            ids.join(", "),
            req.user_prompt.chars().take(120).collect::<String>()
        );
        Ok(ModelResponse {
            text,
            provider: "mock".into(),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn mock_summarizes_only_provided_context() {
        let p = MockProvider;
        let resp = p
            .complete(ModelRequest {
                system: "s".into(),
                user_prompt: "What is in these docs?".into(),
                context: vec![ContextChunk {
                    object_id: "obj:1".into(),
                    text: "hello world".into(),
                }],
            })
            .await
            .unwrap();
        assert!(resp.text.contains("1 authorized object"));
        assert_eq!(resp.provider, "mock");
    }
}
