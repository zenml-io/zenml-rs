use crate::workspace::apis::Error as ApiError;
use reqwest::RequestBuilder;
use serde::{
    de::{DeserializeOwned, Error},
    Deserialize, Serialize,
};

use crate::workspace::apis::{configuration::Configuration, ContentType, ResponseContent};
pub async fn execute_request<A: DeserializeOwned, E: DeserializeOwned>(
    configuration: &Configuration,
    mut req_builder: RequestBuilder,
) -> Result<A, ApiError<E>> {
    if let Some(ref user_agent) = configuration.user_agent {
        req_builder = req_builder.header(reqwest::header::USER_AGENT, user_agent.clone());
    }

    if let Some(ref token) = configuration.bearer_access_token {
        req_builder = req_builder.bearer_auth(token.to_owned());
    };

    let req = req_builder.build()?;

    let resp = configuration.client.execute(req).await?;

    let status = resp.status();
    let content_type = resp
        .headers()
        .get("content-type")
        .and_then(|v| v.to_str().ok())
        .unwrap_or("application/octet-stream");
    let content_type = super::ContentType::from(content_type);

    if !status.is_client_error() && !status.is_server_error() {
        let content = resp.text().await?;
        match content_type {
            ContentType::Json => serde_json::from_str(&content).map_err(|e| ApiError::from((e, Some(content)))),
            ContentType::Text => Err(ApiError::from(serde_json::Error::custom("Received `text/plain` content type response that cannot be converted to `models::WorkspaceRead`"))),
            ContentType::Unsupported(unknown_type) => Err(ApiError::from(serde_json::Error::custom(format!("Received `{unknown_type}` content type response that cannot be converted to `models::WorkspaceRead`")))),
        }
    } else {
        let content = resp.text().await?;
        println!("Content: {}", content);
        let entity: Option<E> = serde_json::from_str(&content).ok();
        Err(ApiError::ResponseError(ResponseContent {
            status,
            content,
            entity,
        }))
    }
}
