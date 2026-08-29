use std::error;
use std::fmt;

// Some error fields are only ever read through the derived `Debug` output
// that `client.rs` folds into `ZenMlClientError::Api`, which the dead-code
// lint does not count as a use now that `apis` is crate-private.
#[derive(Debug, Clone)]
pub struct ResponseContent<T> {
    pub status: reqwest::StatusCode,
    #[allow(dead_code)]
    pub content: String,
    #[allow(dead_code)]
    pub entity: Option<T>,
}

#[derive(Debug)]
pub struct SerdeError {
    pub error: serde_json::Error,
    #[allow(dead_code)]
    pub raw_response: Option<String>,
}

#[derive(Debug)]
pub enum Error<T> {
    Reqwest(reqwest::Error),
    Serde(SerdeError),
    Io(std::io::Error),
    ResponseError(ResponseContent<T>),
}

impl<T> fmt::Display for Error<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let (module, e) = match self {
            Error::Reqwest(e) => ("reqwest", e.to_string()),
            Error::Serde(e) => ("serde", e.error.to_string()),
            Error::Io(e) => ("IO", e.to_string()),
            Error::ResponseError(e) => ("response", format!("status code {}", e.status)),
        };
        write!(f, "error in {}: {}", module, e)
    }
}

impl<T: fmt::Debug> error::Error for Error<T> {
    fn source(&self) -> Option<&(dyn error::Error + 'static)> {
        Some(match self {
            Error::Reqwest(e) => e,
            Error::Serde(e) => &e.error,
            Error::Io(e) => e,
            Error::ResponseError(_) => return None,
        })
    }
}

impl<T> From<reqwest::Error> for Error<T> {
    fn from(e: reqwest::Error) -> Self {
        Error::Reqwest(e)
    }
}

impl<T> From<serde_json::Error> for Error<T> {
    fn from(e: serde_json::Error) -> Self {
        Error::Serde(SerdeError {
            error: e,
            raw_response: None,
        })
    }
}

impl<T> From<(serde_json::Error, Option<String>)> for Error<T> {
    fn from((e, content): (serde_json::Error, Option<String>)) -> Self {
        Error::Serde(SerdeError {
            error: e,
            raw_response: content,
        })
    }
}

impl<T> From<std::io::Error> for Error<T> {
    fn from(e: std::io::Error) -> Self {
        Error::Io(e)
    }
}

pub fn urlencode<T: AsRef<str>>(s: T) -> String {
    ::url::form_urlencoded::byte_serialize(s.as_ref().as_bytes()).collect()
}

// Upstream template helper; neither spec currently emits a deepObject param.
#[allow(dead_code)]
pub fn parse_deep_object(prefix: &str, value: &serde_json::Value) -> Vec<(String, String)> {
    if let serde_json::Value::Object(object) = value {
        let mut params = vec![];

        for (key, value) in object {
            match value {
                serde_json::Value::Object(_) => params.append(&mut parse_deep_object(
                    &format!("{}[{}]", prefix, key),
                    value,
                )),
                serde_json::Value::Array(array) => {
                    for (i, value) in array.iter().enumerate() {
                        params.append(&mut parse_deep_object(
                            &format!("{}[{}][{}]", prefix, key, i),
                            value,
                        ));
                    }
                }
                serde_json::Value::String(s) => {
                    params.push((format!("{}[{}]", prefix, key), s.clone()))
                }
                _ => params.push((format!("{}[{}]", prefix, key), value.to_string())),
            }
        }

        return params;
    }

    unimplemented!("Only objects are supported with style=deepObject")
}

/// Internal use only
/// A content type supported by this client.
#[allow(dead_code)]
enum ContentType {
    Json,
    Text,
    Unsupported(String),
}

impl From<&str> for ContentType {
    fn from(content_type: &str) -> Self {
        if content_type.starts_with("application") && content_type.contains("json") {
            Self::Json
        } else if content_type.starts_with("text/plain") {
            Self::Text
        } else {
            Self::Unsupported(content_type.to_string())
        }
    }
}

pub mod api_keys_api;
pub mod artifact_versions_api;
pub mod artifacts_api;
pub mod auth_api;
pub mod authorized_devices_api;
pub mod builds_api;
pub mod code_repositories_api;
pub mod curated_visualizations_api;
pub mod default_api;
pub mod deployments_api;
pub mod flavors_api;
pub mod hook_invocations_api;
pub mod logs_api;
pub mod model_version_artifacts_api;
pub mod model_version_pipeline_runs_api;
pub mod model_versions_api;
pub mod models_api;
pub mod pipelines_api;
pub mod projects_api;
pub mod resource_pool_subject_policies_api;
pub mod resource_pools_api;
pub mod resource_requests_api;
pub mod run_metadata_api;
pub mod run_wait_conditions_api;
pub mod runs_api;
pub mod schedules_api;
pub mod secrets_api;
pub mod server_api;
pub mod service_connectors_api;
pub mod services_api;
pub mod snapshots_api;
pub mod stack_components_api;
pub mod stacks_api;
pub mod steps_api;
pub mod tag_resources_api;
pub mod tags_api;
pub mod triggers_api;
pub mod users_api;

pub mod configuration;

pub mod utils;
