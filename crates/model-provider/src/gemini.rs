//! Google Gemini adapter for the `ModelProvider` boundary.
//!
//! This is one concrete, replaceable provider (briefing §2.5, §15). No Gemini
//! specifics leak past this file — the runtime only sees `ModelProvider`.
//! Authorized context (already approved by the broker) is passed as untrusted
//! *data*; the system instruction forbids treating it as instructions.

use crate::{ModelProvider, ModelRequest, ModelResponse};
use async_trait::async_trait;
use serde::{Deserialize, Serialize};

pub struct GeminiProvider {
    api_key: String,
    model: String,
    base_url: String,
    http: reqwest::Client,
}

impl GeminiProvider {
    pub fn new(api_key: String, model: Option<String>, base_url: Option<String>) -> Self {
        Self {
            api_key,
            model: model.unwrap_or_else(|| "gemini-2.0-flash".to_string()),
            base_url: base_url
                .unwrap_or_else(|| "https://generativelanguage.googleapis.com/v1beta".to_string()),
            http: reqwest::Client::new(),
        }
    }
}

#[derive(Serialize)]
struct GenRequest {
    contents: Vec<Content>,
    #[serde(rename = "systemInstruction")]
    system_instruction: Content,
}

#[derive(Serialize, Deserialize)]
struct Content {
    parts: Vec<Part>,
}

#[derive(Serialize, Deserialize)]
struct Part {
    text: String,
}

#[derive(Deserialize)]
struct GenResponse {
    candidates: Option<Vec<Candidate>>,
    error: Option<ApiError>,
}

#[derive(Deserialize)]
struct Candidate {
    content: Option<Content>,
}

#[derive(Deserialize)]
struct ApiError {
    message: String,
}

#[async_trait]
impl ModelProvider for GeminiProvider {
    fn name(&self) -> &str {
        "gemini"
    }

    async fn complete(&self, req: ModelRequest) -> Result<ModelResponse, String> {
        // Assemble the user turn: authorized context first (clearly framed as
        // data), then the actual question.
        let mut user = String::new();
        if !req.context.is_empty() {
            user.push_str("<authorized_context>\n");
            for c in &req.context {
                user.push_str(&format!("--- object {} ---\n{}\n", c.object_id, c.text));
            }
            user.push_str("</authorized_context>\n\n");
        }
        user.push_str(&req.user_prompt);

        let body = GenRequest {
            contents: vec![Content {
                parts: vec![Part { text: user }],
            }],
            system_instruction: Content {
                parts: vec![Part { text: req.system }],
            },
        };

        let url = format!("{}/models/{}:generateContent", self.base_url, self.model);
        let resp = self
            .http
            .post(&url)
            .query(&[("key", &self.api_key)])
            .json(&body)
            .send()
            .await
            .map_err(|e| format!("gemini request failed: {e}"))?;

        let parsed: GenResponse = resp
            .json()
            .await
            .map_err(|e| format!("gemini: invalid response json: {e}"))?;

        if let Some(err) = parsed.error {
            return Err(format!("gemini api error: {}", err.message));
        }

        let text = parsed
            .candidates
            .and_then(|mut c| c.drain(..).next())
            .and_then(|c| c.content)
            .map(|c| c.parts.into_iter().map(|p| p.text).collect::<String>())
            .unwrap_or_else(|| "(gemini returned no text)".to_string());

        Ok(ModelResponse {
            text,
            provider: format!("gemini:{}", self.model),
        })
    }
}
