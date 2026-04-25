//! Thin binary that sends one prompt to Claude on Bedrock.
use aws_sdk_bedrockruntime::primitives::Blob;
use hello_bedrock::{build_request_body, parse_completion, DEFAULT_MODEL_ID};

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let config = aws_config::load_defaults(aws_config::BehaviorVersion::latest()).await;
    let client = aws_sdk_bedrockruntime::Client::new(&config);

    let prompt = "Say hello world in a creative way.";
    let body = serde_json::to_string(&build_request_body(prompt))?;

    println!("Sending prompt to Claude: {prompt}");

    let response = client
        .invoke_model()
        .model_id(DEFAULT_MODEL_ID)
        .content_type("application/json")
        .body(Blob::new(body))
        .send()
        .await?;

    let response_body = String::from_utf8(response.body.into_inner())?;
    println!("\nResponse from Claude:");
    if let Some(completion) = parse_completion(&response_body) {
        println!("{completion}");
    }

    Ok(())
}
