//! Pure helpers for the sales-analytics → Bedrock pipeline.
//!
//! The library handles every step that does not require AWS credentials:
//! reading sales numbers out of a CSV, summarizing them, building the
//! Bedrock request body, and pulling the reply out of a Bedrock response.
//! The binary stitches these together with a real `InvokeModel` call.

use std::io::Read;

use serde_json::{json, Value};

/// Default model id used by the binary entry point.
pub const DEFAULT_MODEL_ID: &str = "anthropic.claude-v2";

/// Read the second column of every record in `reader` as `f64`. Rows that
/// fail to parse are silently skipped — matching the original Codeberg
/// demo's tolerance for messy demo CSVs.
///
/// # Errors
///
/// Propagates any I/O or CSV parser error from `csv::Reader`.
pub fn read_sales<R: Read>(reader: R) -> Result<Vec<f64>, csv::Error> {
    let mut rdr = csv::Reader::from_reader(reader);
    let mut sales = Vec::new();
    for record in rdr.records() {
        let record = record?;
        if let Some(value) = record.get(1).and_then(|s| s.parse::<f64>().ok()) {
            sales.push(value);
        }
    }
    Ok(sales)
}

/// Compute `(total, average)` for a slice of sales figures, or `None` if
/// the slice is empty.
#[must_use]
pub fn summarize(sales: &[f64]) -> Option<(f64, f64)> {
    if sales.is_empty() {
        return None;
    }
    let total: f64 = sales.iter().sum();
    #[allow(clippy::cast_precision_loss)]
    let avg = total / sales.len() as f64;
    Some((total, avg))
}

/// Build the analyst-style natural-language prompt used by the demo.
#[must_use]
pub fn build_prompt(total: f64, average: f64) -> String {
    format!(
        "Here are the sales figures for the past quarter: total sales is ${total}, average monthly sales is ${average}. Provide an analytical summary and forecast for the next quarter."
    )
}

/// Build the JSON body for `bedrock-runtime:InvokeModel` against Claude.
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
    use super::{
        build_prompt, build_request_body, parse_completion, read_sales, summarize, DEFAULT_MODEL_ID,
    };

    const SAMPLE_CSV: &str = "month,sales\nJan,100.0\nFeb,200.0\nMar,300.0\n";
    const MESSY_CSV: &str = "month,sales\nJan,abc\nFeb,200.0\n";
    const EMPTY_CSV: &str = "month,sales\n";

    #[test]
    fn default_model_id_is_claude_v2() {
        assert_eq!(DEFAULT_MODEL_ID, "anthropic.claude-v2");
    }

    #[test]
    fn read_sales_parses_clean_csv() {
        let sales = read_sales(SAMPLE_CSV.as_bytes()).expect("clean csv parses");
        assert_eq!(sales, vec![100.0, 200.0, 300.0]);
    }

    #[test]
    fn read_sales_skips_unparseable_rows() {
        let sales = read_sales(MESSY_CSV.as_bytes()).expect("messy csv parses");
        assert_eq!(sales, vec![200.0]);
    }

    #[test]
    fn read_sales_returns_empty_for_header_only() {
        let sales = read_sales(EMPTY_CSV.as_bytes()).expect("empty data parses");
        assert!(sales.is_empty());
    }

    #[test]
    fn read_sales_propagates_io_errors() {
        // A CSV with an inconsistent column count triggers a parser error
        // when `flexible(false)` (the default) is in effect.
        let bad = "a,b\n1,2,3\n";
        assert!(read_sales(bad.as_bytes()).is_err());
    }

    #[test]
    fn summarize_returns_none_for_empty() {
        assert_eq!(summarize(&[]), None);
    }

    #[test]
    fn summarize_computes_total_and_average() {
        let (total, avg) = summarize(&[100.0, 200.0, 300.0]).unwrap();
        assert!((total - 600.0).abs() < f64::EPSILON);
        assert!((avg - 200.0).abs() < f64::EPSILON);
    }

    #[test]
    fn build_prompt_embeds_total_and_average() {
        let prompt = build_prompt(600.0, 200.0);
        assert!(prompt.contains("$600"));
        assert!(prompt.contains("$200"));
        assert!(prompt.contains("forecast"));
    }

    #[test]
    fn request_body_wraps_prompt_for_claude() {
        let body = build_request_body("hi");
        assert_eq!(
            body["prompt"].as_str().unwrap(),
            "\n\nHuman: hi\n\nAssistant:"
        );
        assert_eq!(body["anthropic_version"], "bedrock-2023-05-31");
        assert_eq!(body["max_tokens_to_sample"], 1000);
        assert_eq!(body["stop_sequences"][0], "\n\nHuman:");
    }

    #[test]
    fn parse_completion_extracts_trimmed_text() {
        let body = r#"{"completion": "  hi there  "}"#;
        assert_eq!(parse_completion(body).as_deref(), Some("hi there"));
    }

    #[test]
    fn parse_completion_returns_none_when_field_missing() {
        assert_eq!(parse_completion(r#"{"x": 1}"#), None);
    }

    #[test]
    fn parse_completion_returns_none_for_invalid_json() {
        assert_eq!(parse_completion("nope"), None);
    }

    #[test]
    fn parse_completion_returns_none_when_field_is_not_string() {
        assert_eq!(parse_completion(r#"{"completion": 7}"#), None);
    }
}
