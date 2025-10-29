# Rust API client for ZenML

A client for interacting with the pro version of ZenML


## Getting Started
The following is an example of how to login and run a snapshot pipeline that has already been set up.

```rust
use zenml_client::ZenMLProClient;
use std::env;

#[tokio::main]
pub async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut zenml_client = ZenMLProClient::new(env::var("ZENML_API_KEY").unwrap());
    zenml_client.login().await?;
    let workspace_client = zenml_client
        .workspace_login("<WORKSPACE_URL>".to_string())
        .await?;
    let pipeline_run_configuration = workspace_models::PipelineRunConfiguration::new();
    let request = workspace_models::PipelineSnapshotRunRequest {
        step_run: None,
        run_configuration: Some(Some(Box::new(pipeline_run_configuration))),
    };
    let _ = workspace_client
        .trigger_pipeline_run("<PIPELINE_RUN_ID>".to_string(), request)
        .await?;
    Ok(())
}
```



