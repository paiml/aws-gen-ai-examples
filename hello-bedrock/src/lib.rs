//! Pure helpers for the "hello, Bedrock!" Claude demo.
//!
//! `build_request_body` produces the exact JSON payload the legacy
//! `anthropic.claude-v2` model expects on Bedrock; `parse_completion`
//! extracts the assistant reply from a Bedrock response body. Both are
//! exercised by unit tests; the AWS network call lives in the binary.

use serde_json::{json, Value};

/// Default model id used by the binary entry point.
pub const DEFAULT_MODEL_ID: &str = "anthropic.claude-v2";

/// Build the JSON request body for `bedrock-runtime:InvokeModel` against
/// Claude on Bedrock, using the prompt format the model was trained on.
#[must_use]
pub fn build_request_body(prompt: &str) -> Value {
    json!({
        "prompt": format!("\n\nHuman: {prompt}\n\nAssistant:"),
        "max_tokens_to_sample": 1000,
        "temperature": 0.7,
        "top_p": 0.9,
        "anthropic_version": "bedrock-2023-05-31",
        "stop_sequences": ["\n\nHuman:"]
    })
}

/// Extract and trim the `completion` field from a Bedrock response body.
#[must_use]
pub fn parse_completion(body: &str) -> Option<String> {
    serde_json::from_str::<Value>(body)
        .ok()?
        .get("completion")?
        .as_str()
        .map(|s| s.trim().to_string())
}

#[cfg(test)]
mod tests {
    use super::{build_request_body, parse_completion, DEFAULT_MODEL_ID};

    #[test]
    fn default_model_id_is_claude_v2() {
        assert_eq!(DEFAULT_MODEL_ID, "anthropic.claude-v2");
    }

    #[test]
    fn request_body_wraps_prompt_in_human_assistant_turns() {
        let body = build_request_body("Say hi");
        assert_eq!(
            body["prompt"].as_str().unwrap(),
            "\n\nHuman: Say hi\n\nAssistant:"
        );
    }

    #[test]
    fn request_body_sets_required_anthropic_fields() {
        let body = build_request_body("ignored");
        assert_eq!(body["anthropic_version"], "bedrock-2023-05-31");
        assert_eq!(body["max_tokens_to_sample"], 1000);
        assert_eq!(body["stop_sequences"][0], "\n\nHuman:");
        assert!((body["temperature"].as_f64().unwrap() - 0.7).abs() < f64::EPSILON);
        assert!((body["top_p"].as_f64().unwrap() - 0.9).abs() < f64::EPSILON);
    }

    #[test]
    fn parse_completion_extracts_and_trims_text() {
        let body = r#"{"completion": "  hello world  "}"#;
        assert_eq!(parse_completion(body).as_deref(), Some("hello world"));
    }

    #[test]
    fn parse_completion_returns_none_when_field_missing() {
        let body = r#"{"other": "value"}"#;
        assert_eq!(parse_completion(body), None);
    }

    #[test]
    fn parse_completion_returns_none_for_invalid_json() {
        assert_eq!(parse_completion("not json"), None);
    }

    #[test]
    fn parse_completion_returns_none_when_completion_is_not_string() {
        let body = r#"{"completion": 42}"#;
        assert_eq!(parse_completion(body), None);
    }
}
