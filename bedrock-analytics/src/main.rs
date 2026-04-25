//! Thin binary that joins CSV ingestion to a Bedrock InvokeModel call.
use std::fs::File;

use aws_sdk_bedrockruntime::primitives::Blob;
use bedrock_analytics::{
    build_prompt, build_request_body, parse_completion, read_sales, summarize, DEFAULT_MODEL_ID,
};

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let path = std::env::args()
        .nth(1)
        .unwrap_or_else(|| "data/sales.csv".to_string());
    let sales = read_sales(File::open(&path)?)?;
    let (total, average) = summarize(&sales).ok_or_else(|| anyhow::anyhow!("no sales data"))?;
    let prompt = build_prompt(total, average);
    let body = serde_json::to_string(&build_request_body(&prompt))?;

    let config = aws_config::load_defaults(aws_config::BehaviorVersion::latest()).await;
    let client = aws_sdk_bedrockruntime::Client::new(&config);

    println!("Sending prompt to Bedrock: {prompt}");

    let response = client
        .invoke_model()
        .model_id(DEFAULT_MODEL_ID)
        .content_type("application/json")
        .body(Blob::new(body))
        .send()
        .await?;

    let response_body = String::from_utf8(response.body.into_inner())?;
    println!("\nResponse from Bedrock:");
    if let Some(completion) = parse_completion(&response_body) {
        println!("{completion}");
    }

    Ok(())
}
