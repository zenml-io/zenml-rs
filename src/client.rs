use crate::admin::apis::configuration::Configuration as AdminConfiguration;
use crate::admin::{apis as admin_apis, models as admin_models};
use crate::workspace::apis::configuration::Configuration as WorkspaceConfiguration;
use crate::workspace::models::{Project, ProjectNameOrId};
use crate::workspace::{apis as workspace_apis, models as workspace_models};
use thiserror::Error;

pub struct ZenMLProClient {
    configuration: AdminConfiguration,
    api_key: String,
    organization_id: Option<String>,
}

#[derive(Debug, Error)]
pub enum ZenMlClientError {
    #[error("HTTP request failed: {0}")]
    Request(#[from] reqwest::Error),
    #[error("Invalid URL: {0}")]
    InvalidUrl(#[from] url::ParseError),
    #[error("API error: {0}")]
    Api(String),
    #[error("Serialization error: {0}")]
    Serialization(#[from] serde_json::Error),
}

pub type ZenMLClientResult<T> = std::result::Result<T, ZenMlClientError>;

impl ZenMLProClient {
    async fn get_current_user(&self) -> ZenMLClientResult<admin_models::UserRead> {
        let response =
            admin_apis::users_api::get_current_user_endpoint_users_me_get(&self.configuration)
                .await;
        match response {
            Ok(response) => Ok(response),
            Err(error) => Err(ZenMlClientError::Api(serde_json::to_string(
                &error.to_string(),
            )?)),
        }
    }

    pub async fn list_workspaces(&self) -> ZenMLClientResult<Vec<admin_models::WorkspaceRead>> {
        match &self.organization_id {
            Some(organization_id) => {
                let response = admin_apis::organizations_api::list_organization_workspaces_endpoint_organizations_organization_id_tenants_get(
                    &self.configuration,
                    &organization_id,
                    None,
                    None,
                    None,
                )
                .await;
                match response {
                    Ok(response) => Ok(response),
                    Err(error) => Err(ZenMlClientError::Api(serde_json::to_string(
                        &error.to_string(),
                    )?)),
                }
            }
            None => Err(ZenMlClientError::Api(
                "Organization ID not set in client".to_string(),
            )),
        }
    }

    pub async fn login(&mut self) -> ZenMLClientResult<()> {
        let response = admin_apis::auth_api::oauth_login_auth_login_post(
            &self.configuration,
            None,
            None,
            Some(&self.api_key),
            None,
            None,
            None,
            None,
        )
        .await;

        match response {
            Ok(response) => {
                self.configuration.bearer_access_token = Some(response.access_token);
                let current_user = self.get_current_user().await?;
                let organization_id = current_user.organization_id.flatten();
                if let Some(organization_id) = organization_id {
                    self.organization_id = Some(organization_id.to_string());
                }
                Ok(())
            }
            Err(error) => Err(ZenMlClientError::Api(serde_json::to_string(
                &error.to_string(),
            )?)),
        }
    }

    pub async fn workspace_login(
        &mut self,
        workspace_url: String,
    ) -> ZenMLClientResult<WorkspaceClient> {
        let response =
            admin_apis::auth_api::workspace_login(&self.configuration, &workspace_url).await;
        match response {
            Ok(response) => Ok(WorkspaceClient {
                configuration: WorkspaceConfiguration {
                    base_path: workspace_url,
                    user_agent: Some("ZenML Pro ProMetronics API Client".to_string()),
                    client: reqwest::Client::new(),
                    basic_auth: None,
                    oauth_access_token: None,
                    bearer_access_token: Some(response.access_token),
                    api_key: None,
                },
            }),
            Err(error) => Err(ZenMlClientError::Api(serde_json::to_string(
                &error.to_string(),
            )?)),
        }
    }

    pub fn new(api_key: String) -> Self {
        let mut configuration = AdminConfiguration::new();
        configuration.base_path = "https://cloudapi.zenml.io".to_string();
        configuration.user_agent = Some("ZenML Pro ProMetronics API Client".to_string());

        Self {
            configuration,
            api_key,
            organization_id: None,
        }
    }
}

pub struct WorkspaceClient {
    configuration: WorkspaceConfiguration,
}

impl WorkspaceClient {
    pub async fn get_current_user(&self) -> ZenMLClientResult<workspace_models::UserResponse> {
        let response = workspace_apis::users_api::get_current_user_api_v1_current_user_get(
            &self.configuration,
        )
        .await;
        match response {
            Ok(response) => Ok(response),
            Err(error) => Err(ZenMlClientError::Api(serde_json::to_string(
                &error.to_string(),
            )?)),
        }
    }
    pub fn new(configuration: WorkspaceConfiguration) -> Self {
        Self { configuration }
    }

    pub async fn list_snapshots(
        &self,
    ) -> ZenMLClientResult<workspace_models::PagePipelineSnapshotResponse> {
        let response =
            workspace_apis::snapshots_api::list_pipeline_snapshots_api_v1_pipeline_snapshots_get(
                &self.configuration,
                None,
                None,
                None,
                None,
                None,
                None,
                None,
                None,
                None,
                None,
                None,
                None,
                None,
                None,
                None,
                None,
                None,
                None,
                None,
                None,
                None,
                None,
                None,
                None,
            )
            .await;
        match response {
            Ok(response) => Ok(response),
            Err(error) => Err(ZenMlClientError::Api(serde_json::to_string(
                &error.to_string(),
            )?)),
        }
    }

    pub async fn trigger_pipeline_run(
        &self,
        pipeline_run_id: String,
        request: workspace_models::PipelineSnapshotRunRequest,
    ) -> ZenMLClientResult<workspace_models::PipelineRunResponse> {
        let response = workspace_apis::snapshots_api::create_snapshot_run_api_v1_pipeline_snapshots_snapshot_id_runs_post(
            &self.configuration,
            &pipeline_run_id,
            request,
        )
        .await;
        match response {
            Ok(response) => Ok(response),
            Err(error) => Err(ZenMlClientError::Api(serde_json::to_string(
                &error.to_string(),
            )?)),
        }
    }
}
