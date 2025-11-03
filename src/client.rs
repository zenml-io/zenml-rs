use crate::admin::apis::configuration::Configuration as AdminConfiguration;
use crate::admin::{apis as admin_apis, models as admin_models};
use crate::workspace::apis::configuration::Configuration as WorkspaceConfiguration;
use crate::workspace::models::{Project, ProjectNameOrId};
use crate::workspace::{apis as workspace_apis, models as workspace_models};
use crate::workspace_models::{ListModelsRequest, ListSecretsRequest, Pipeline, PipelineId};
use thiserror::Error;

#[derive(Debug, Clone)]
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
                    organization_id,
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
    ) -> ZenMLClientResult<ZenMLWorkspaceClient> {
        let response =
            admin_apis::auth_api::workspace_login(&self.configuration, &workspace_url).await;
        match response {
            Ok(response) => {
                let configuration = WorkspaceConfiguration {
                    base_path: workspace_url,
                    user_agent: Some("ZenML Pro ProMetronics API Client".to_string()),
                    client: reqwest::Client::new(),
                    basic_auth: None,
                    oauth_access_token: None,
                    bearer_access_token: Some(response.access_token),
                    api_key: None,
                };
                let info = _get_workspace_server_info(&configuration).await?;
                let workspace_id = info.pro_workspace_id.flatten();
                match workspace_id {
                    Some(workspace_id) => Ok(ZenMLWorkspaceClient {
                        configuration,
                        workspace_id: workspace_id.to_string(),
                    }),
                    None => Err(ZenMlClientError::Api("Workspace ID not found".to_string())),
                }
            }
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

#[derive(Debug, Clone)]
pub struct ZenMLWorkspaceClient {
    configuration: WorkspaceConfiguration,
    workspace_id: String,
}

impl ZenMLWorkspaceClient {
    pub async fn create_secret(
        &self,
        secret: workspace_models::SecretRequest,
    ) -> ZenMLClientResult<workspace_models::SecretResponse> {
        let response = workspace_apis::secrets_api::create_secret_api_v1_secrets_post(
            &self.configuration,
            secret,
            Some(workspace_models::WorkspaceNameOrId::new(
                self.workspace_id.clone(),
            )),
        )
        .await;
        match response {
            Ok(response) => Ok(response),
            Err(error) => Err(ZenMlClientError::Api(serde_json::to_string(
                &error.to_string(),
            )?)),
        }
    }
    pub async fn delete_secret(&self, secret_id: String) -> ZenMLClientResult<()> {
        let response = workspace_apis::secrets_api::delete_secret_api_v1_secrets_secret_id_delete(
            &self.configuration,
            &secret_id,
        )
        .await;
        match response {
            Ok(_) => Ok(()),
            Err(error) => Err(ZenMlClientError::Api(serde_json::to_string(
                &error.to_string(),
            )?)),
        }
    }
    pub async fn get_secret(
        &self,
        secret_id: String,
        hydrate: Option<bool>,
    ) -> ZenMLClientResult<workspace_models::SecretResponse> {
        let response = workspace_apis::secrets_api::get_secret_api_v1_secrets_secret_id_get(
            &self.configuration,
            &secret_id,
            hydrate,
        )
        .await;
        match response {
            Ok(response) => Ok(response),
            Err(error) => Err(ZenMlClientError::Api(serde_json::to_string(
                &error.to_string(),
            )?)),
        }
    }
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

    pub async fn get_server_info(&self) -> ZenMLClientResult<workspace_models::ServerModel> {
        _get_workspace_server_info(&self.configuration).await
    }

    pub async fn list_snapshots_for_project(
        &self,
        project_name_or_id: ProjectNameOrId,
    ) -> ZenMLClientResult<workspace_models::PagePipelineSnapshotResponse> {
        let response =
            workspace_apis::snapshots_api::list_pipeline_snapshots_api_v1_pipeline_snapshots_get(
                &self.configuration,
                Some(project_name_or_id),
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

    // ========================================
    // Models API Methods
    // ========================================

    pub async fn create_model(
        &self,
        model: workspace_models::ModelRequest,
        project_name_or_id: Option<workspace_models::ProjectNameOrId>,
    ) -> ZenMLClientResult<workspace_models::ModelResponse> {
        let response = workspace_apis::models_api::create_model_api_v1_models_post(
            &self.configuration,
            model,
            project_name_or_id,
        )
        .await;
        match response {
            Ok(response) => Ok(response),
            Err(error) => Err(ZenMlClientError::Api(serde_json::to_string(
                &error.to_string(),
            )?)),
        }
    }

    pub async fn delete_model(&self, model_id: &str) -> ZenMLClientResult<()> {
        let response = workspace_apis::models_api::delete_model_api_v1_models_model_id_delete(
            &self.configuration,
            model_id,
        )
        .await;
        match response {
            Ok(_) => Ok(()),
            Err(error) => Err(ZenMlClientError::Api(serde_json::to_string(
                &error.to_string(),
            )?)),
        }
    }

    pub async fn get_model(
        &self,
        model_id: &str,
        hydrate: Option<bool>,
    ) -> ZenMLClientResult<workspace_models::ModelResponse> {
        let response = workspace_apis::models_api::get_model_api_v1_models_model_id_get(
            &self.configuration,
            model_id,
            hydrate,
        )
        .await;
        match response {
            Ok(response) => Ok(response),
            Err(error) => Err(ZenMlClientError::Api(serde_json::to_string(
                &error.to_string(),
            )?)),
        }
    }

    pub async fn update_model(
        &self,
        model_id: &str,
        model_update: workspace_models::ModelUpdate,
    ) -> ZenMLClientResult<workspace_models::ModelResponse> {
        let response = workspace_apis::models_api::update_model_api_v1_models_model_id_put(
            &self.configuration,
            model_id,
            model_update,
        )
        .await;
        match response {
            Ok(response) => Ok(response),
            Err(error) => Err(ZenMlClientError::Api(serde_json::to_string(
                &error.to_string(),
            )?)),
        }
    }

    pub async fn list_models(
        &self,
        request: ListModelsRequest,
    ) -> ZenMLClientResult<workspace_models::PageModelResponse> {
        let response =
            workspace_apis::models_api::list_models_api_v1_models_get(&self.configuration, request)
                .await;
        match response {
            Ok(response) => Ok(response),
            Err(error) => Err(ZenMlClientError::Api(serde_json::to_string(
                &error.to_string(),
            )?)),
        }
    }

    pub async fn list_model_versions(
        &self,
        model_name_or_id: Option<&str>,
        hydrate: Option<bool>,
        sort_by: Option<&str>,
        logical_operator: Option<workspace_models::LogicalOperators>,
        page: Option<i32>,
        size: Option<i32>,
        id: Option<&str>,
        created: Option<workspace_models::Created>,
        updated: Option<workspace_models::Updated>,
        run_metadata: Option<Vec<String>>,
        tag: Option<&str>,
        tags: Option<Vec<String>>,
        scope_user: Option<&str>,
        user: Option<&str>,
        project: Option<&str>,
        name: Option<&str>,
        number: Option<i32>,
        stage: Option<&str>,
        model: Option<&str>,
    ) -> ZenMLClientResult<workspace_models::PageModelVersionResponse> {
        let response = workspace_apis::models_api::list_model_versions_api_v1_models_model_name_or_id_model_versions_get(
            &self.configuration,
            model_name_or_id,
            hydrate,
            sort_by,
            logical_operator,
            page,
            size,
            id,
            created,
            updated,
            run_metadata,
            tag,
            tags,
            scope_user,
            user,
            project,
            name,
            number,
            stage,
            model,
        )
        .await;
        match response {
            Ok(response) => Ok(response),
            Err(error) => Err(ZenMlClientError::Api(serde_json::to_string(
                &error.to_string(),
            )?)),
        }
    }

    // ========================================
    // Secrets API Methods (additional)
    // ========================================

    pub async fn list_secrets(
        &self,
        request: ListSecretsRequest,
    ) -> ZenMLClientResult<workspace_models::PageSecretResponse> {
        let response = workspace_apis::secrets_api::list_secrets_api_v1_secrets_get(
            &self.configuration,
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

    pub async fn update_secret(
        &self,
        secret_id: &str,
        secret_update: workspace_models::SecretUpdate,
        patch_values: Option<bool>,
    ) -> ZenMLClientResult<workspace_models::SecretResponse> {
        let response = workspace_apis::secrets_api::update_secret_api_v1_secrets_secret_id_put(
            &self.configuration,
            secret_id,
            secret_update,
            patch_values,
        )
        .await;
        match response {
            Ok(response) => Ok(response),
            Err(error) => Err(ZenMlClientError::Api(serde_json::to_string(
                &error.to_string(),
            )?)),
        }
    }

    pub async fn backup_secrets(
        &self,
        ignore_errors: Option<bool>,
        delete_secrets: Option<bool>,
    ) -> ZenMLClientResult<serde_json::Value> {
        let response =
            workspace_apis::secrets_api::backup_secrets_api_v1_secrets_operations_backup_put(
                &self.configuration,
                ignore_errors,
                delete_secrets,
            )
            .await;
        match response {
            Ok(response) => Ok(response),
            Err(error) => Err(ZenMlClientError::Api(serde_json::to_string(
                &error.to_string(),
            )?)),
        }
    }

    pub async fn restore_secrets(
        &self,
        ignore_errors: Option<bool>,
        delete_secrets: Option<bool>,
    ) -> ZenMLClientResult<()> {
        let response =
            workspace_apis::secrets_api::restore_secrets_api_v1_secrets_operations_restore_put(
                &self.configuration,
                ignore_errors,
                delete_secrets,
            )
            .await;
        match response {
            Ok(_) => Ok(()),
            Err(error) => Err(ZenMlClientError::Api(serde_json::to_string(
                &error.to_string(),
            )?)),
        }
    }

    // ========================================
    // Snapshots API Methods (additional)
    // ========================================

    pub async fn create_pipeline_snapshot(
        &self,
        snapshot: workspace_models::PipelineSnapshotRequest,
        project_name_or_id: Option<workspace_models::ProjectNameOrId>,
    ) -> ZenMLClientResult<workspace_models::PipelineSnapshotResponse> {
        let response =
            workspace_apis::snapshots_api::create_pipeline_snapshot_api_v1_pipeline_snapshots_post(
                &self.configuration,
                snapshot,
                project_name_or_id,
            )
            .await;
        match response {
            Ok(response) => Ok(response),
            Err(error) => Err(ZenMlClientError::Api(serde_json::to_string(
                &error.to_string(),
            )?)),
        }
    }

    pub async fn get_pipeline_snapshot(
        &self,
        snapshot_id: &str,
        hydrate: Option<bool>,
        step_configuration_filter: Option<Vec<String>>,
        include_config_schema: Option<bool>,
    ) -> ZenMLClientResult<workspace_models::PipelineSnapshotResponse> {
        let response = workspace_apis::snapshots_api::get_pipeline_snapshot_api_v1_pipeline_snapshots_snapshot_id_get(
            &self.configuration,
            snapshot_id,
            hydrate,
            step_configuration_filter,
            include_config_schema,
        )
        .await;
        match response {
            Ok(response) => Ok(response),
            Err(error) => Err(ZenMlClientError::Api(serde_json::to_string(
                &error.to_string(),
            )?)),
        }
    }

    pub async fn delete_pipeline_snapshot(&self, snapshot_id: &str) -> ZenMLClientResult<()> {
        let response = workspace_apis::snapshots_api::delete_pipeline_snapshot_api_v1_pipeline_snapshots_snapshot_id_delete(
            &self.configuration,
            snapshot_id,
        )
        .await;
        match response {
            Ok(_) => Ok(()),
            Err(error) => Err(ZenMlClientError::Api(serde_json::to_string(
                &error.to_string(),
            )?)),
        }
    }

    pub async fn update_pipeline_snapshot(
        &self,
        snapshot_id: &str,
        snapshot_update: workspace_models::PipelineSnapshotUpdate,
    ) -> ZenMLClientResult<()> {
        let response = workspace_apis::snapshots_api::update_pipeline_snapshot_api_v1_pipeline_snapshots_snapshot_id_put(
            &self.configuration,
            snapshot_id,
            snapshot_update,
        )
        .await;
        match response {
            Ok(_) => Ok(()),
            Err(error) => Err(ZenMlClientError::Api(serde_json::to_string(
                &error.to_string(),
            )?)),
        }
    }

    // ========================================
    // Projects API Methods
    // ========================================

    pub async fn create_project(
        &self,
        project_request: workspace_models::ProjectRequest,
    ) -> ZenMLClientResult<workspace_models::ProjectResponse> {
        let response = workspace_apis::projects_api::create_project_api_v1_projects_post(
            &self.configuration,
            project_request,
        )
        .await;
        match response {
            Ok(response) => Ok(response),
            Err(error) => Err(ZenMlClientError::Api(serde_json::to_string(
                &error.to_string(),
            )?)),
        }
    }

    pub async fn delete_project(&self, project_name_or_id: &str) -> ZenMLClientResult<()> {
        let response =
            workspace_apis::projects_api::delete_project_api_v1_projects_project_name_or_id_delete(
                &self.configuration,
                project_name_or_id,
            )
            .await;
        match response {
            Ok(_) => Ok(()),
            Err(error) => Err(ZenMlClientError::Api(serde_json::to_string(
                &error.to_string(),
            )?)),
        }
    }

    pub async fn get_project(
        &self,
        project_name_or_id: &str,
        hydrate: Option<bool>,
    ) -> ZenMLClientResult<workspace_models::ProjectResponse> {
        let response =
            workspace_apis::projects_api::get_project_api_v1_projects_project_name_or_id_get(
                &self.configuration,
                project_name_or_id,
                hydrate,
            )
            .await;
        match response {
            Ok(response) => Ok(response),
            Err(error) => Err(ZenMlClientError::Api(serde_json::to_string(
                &error.to_string(),
            )?)),
        }
    }

    pub async fn get_project_statistics(
        &self,
        project_name_or_id: &str,
    ) -> ZenMLClientResult<workspace_models::ProjectStatistics> {
        let response = workspace_apis::projects_api::get_project_statistics_api_v1_projects_project_name_or_id_statistics_get(
            &self.configuration,
            project_name_or_id,
        )
        .await;
        match response {
            Ok(response) => Ok(response),
            Err(error) => Err(ZenMlClientError::Api(serde_json::to_string(
                &error.to_string(),
            )?)),
        }
    }

    pub async fn list_projects(
        &self,
        hydrate: Option<bool>,
        sort_by: Option<&str>,
        logical_operator: Option<workspace_models::LogicalOperators>,
        page: Option<i32>,
        size: Option<i32>,
        id: Option<workspace_models::Id>,
        created: Option<workspace_models::Created>,
        updated: Option<workspace_models::Updated>,
        name: Option<&str>,
        display_name: Option<&str>,
    ) -> ZenMLClientResult<workspace_models::PageProjectResponse> {
        let response = workspace_apis::projects_api::list_projects_api_v1_projects_get(
            &self.configuration,
            hydrate,
            sort_by,
            logical_operator,
            page,
            size,
            id,
            created,
            updated,
            name,
            display_name,
        )
        .await;
        match response {
            Ok(response) => Ok(response),
            Err(error) => Err(ZenMlClientError::Api(serde_json::to_string(
                &error.to_string(),
            )?)),
        }
    }

    pub async fn update_project(
        &self,
        project_name_or_id: &str,
        project_update: workspace_models::ProjectUpdate,
    ) -> ZenMLClientResult<workspace_models::ProjectResponse> {
        let response =
            workspace_apis::projects_api::update_project_api_v1_projects_project_name_or_id_put(
                &self.configuration,
                project_name_or_id,
                project_update,
            )
            .await;
        match response {
            Ok(response) => Ok(response),
            Err(error) => Err(ZenMlClientError::Api(serde_json::to_string(
                &error.to_string(),
            )?)),
        }
    }

    // ========================================
    // Artifacts API Methods
    // ========================================

    pub async fn create_artifact(
        &self,
        artifact_request: workspace_models::ArtifactRequest,
    ) -> ZenMLClientResult<workspace_models::ArtifactResponse> {
        let response = workspace_apis::artifacts_api::create_artifact_api_v1_artifacts_post(
            &self.configuration,
            artifact_request,
        )
        .await;
        match response {
            Ok(response) => Ok(response),
            Err(error) => Err(ZenMlClientError::Api(serde_json::to_string(
                &error.to_string(),
            )?)),
        }
    }

    pub async fn delete_artifact(&self, artifact_id: &str) -> ZenMLClientResult<()> {
        let response =
            workspace_apis::artifacts_api::delete_artifact_api_v1_artifacts_artifact_id_delete(
                &self.configuration,
                artifact_id,
            )
            .await;
        match response {
            Ok(_) => Ok(()),
            Err(error) => Err(ZenMlClientError::Api(serde_json::to_string(
                &error.to_string(),
            )?)),
        }
    }

    pub async fn get_artifact(
        &self,
        artifact_id: &str,
        hydrate: Option<bool>,
    ) -> ZenMLClientResult<workspace_models::ArtifactResponse> {
        let response =
            workspace_apis::artifacts_api::get_artifact_api_v1_artifacts_artifact_id_get(
                &self.configuration,
                artifact_id,
                hydrate,
            )
            .await;
        match response {
            Ok(response) => Ok(response),
            Err(error) => Err(ZenMlClientError::Api(serde_json::to_string(
                &error.to_string(),
            )?)),
        }
    }

    pub async fn list_artifacts(
        &self,
        hydrate: Option<bool>,
        sort_by: Option<&str>,
        logical_operator: Option<workspace_models::LogicalOperators>,
        page: Option<i32>,
        size: Option<i32>,
        id: Option<workspace_models::Id>,
        created: Option<workspace_models::Created>,
        updated: Option<workspace_models::Updated>,
        tag: Option<&str>,
        tags: Option<Vec<String>>,
        scope_user: Option<&str>,
        user: Option<workspace_models::User>,
        project: Option<workspace_models::Project>,
        name: Option<&str>,
        has_custom_name: Option<bool>,
    ) -> ZenMLClientResult<workspace_models::PageArtifactResponse> {
        let response = workspace_apis::artifacts_api::list_artifacts_api_v1_artifacts_get(
            &self.configuration,
            hydrate,
            sort_by,
            logical_operator,
            page,
            size,
            id,
            created,
            updated,
            tag,
            tags,
            scope_user,
            user,
            project,
            name,
            has_custom_name,
        )
        .await;
        match response {
            Ok(response) => Ok(response),
            Err(error) => Err(ZenMlClientError::Api(serde_json::to_string(
                &error.to_string(),
            )?)),
        }
    }

    pub async fn update_artifact(
        &self,
        artifact_id: &str,
        artifact_update: workspace_models::ArtifactUpdate,
    ) -> ZenMLClientResult<workspace_models::ArtifactResponse> {
        let response =
            workspace_apis::artifacts_api::update_artifact_api_v1_artifacts_artifact_id_put(
                &self.configuration,
                artifact_id,
                artifact_update,
            )
            .await;
        match response {
            Ok(response) => Ok(response),
            Err(error) => Err(ZenMlClientError::Api(serde_json::to_string(
                &error.to_string(),
            )?)),
        }
    }

    // ========================================
    // Artifact Versions API Methods
    // ========================================

    pub async fn batch_create_artifact_version(
        &self,
        artifact_version_request: Vec<workspace_models::ArtifactVersionRequest>,
    ) -> ZenMLClientResult<Vec<workspace_models::ArtifactVersionResponse>> {
        let response = workspace_apis::artifact_versions_api::batch_create_artifact_version_api_v1_artifact_versions_batch_post(
            &self.configuration,
            artifact_version_request,
        )
        .await;
        match response {
            Ok(response) => Ok(response),
            Err(error) => Err(ZenMlClientError::Api(serde_json::to_string(
                &error.to_string(),
            )?)),
        }
    }

    pub async fn create_artifact_version(
        &self,
        artifact_version_request: workspace_models::ArtifactVersionRequest,
    ) -> ZenMLClientResult<workspace_models::ArtifactVersionResponse> {
        let response =
            workspace_apis::artifact_versions_api::create_artifact_version_api_v1_artifact_versions_post(
                &self.configuration,
                artifact_version_request,
            )
            .await;
        match response {
            Ok(response) => Ok(response),
            Err(error) => Err(ZenMlClientError::Api(serde_json::to_string(
                &error.to_string(),
            )?)),
        }
    }

    pub async fn delete_artifact_version(
        &self,
        artifact_version_id: &str,
    ) -> ZenMLClientResult<()> {
        let response = workspace_apis::artifact_versions_api::delete_artifact_version_api_v1_artifact_versions_artifact_version_id_delete(
            &self.configuration,
            artifact_version_id,
        )
        .await;
        match response {
            Ok(_) => Ok(()),
            Err(error) => Err(ZenMlClientError::Api(serde_json::to_string(
                &error.to_string(),
            )?)),
        }
    }

    pub async fn download_artifact_data(
        &self,
        artifact_version_id: &str,
        token: &str,
    ) -> ZenMLClientResult<serde_json::Value> {
        let response = workspace_apis::artifact_versions_api::download_artifact_data_api_v1_artifact_versions_artifact_version_id_data_get(
            &self.configuration,
            artifact_version_id,
            token,
        )
        .await;
        match response {
            Ok(response) => Ok(response),
            Err(error) => Err(ZenMlClientError::Api(serde_json::to_string(
                &error.to_string(),
            )?)),
        }
    }

    pub async fn get_artifact_download_token(
        &self,
        artifact_version_id: &str,
    ) -> ZenMLClientResult<String> {
        let response = workspace_apis::artifact_versions_api::get_artifact_download_token_api_v1_artifact_versions_artifact_version_id_download_token_get(
            &self.configuration,
            artifact_version_id,
        )
        .await;
        match response {
            Ok(response) => Ok(response),
            Err(error) => Err(ZenMlClientError::Api(serde_json::to_string(
                &error.to_string(),
            )?)),
        }
    }

    pub async fn get_artifact_version(
        &self,
        artifact_version_id: &str,
        hydrate: Option<bool>,
    ) -> ZenMLClientResult<workspace_models::ArtifactVersionResponse> {
        let response = workspace_apis::artifact_versions_api::get_artifact_version_api_v1_artifact_versions_artifact_version_id_get(
            &self.configuration,
            artifact_version_id,
            hydrate,
        )
        .await;
        match response {
            Ok(response) => Ok(response),
            Err(error) => Err(ZenMlClientError::Api(serde_json::to_string(
                &error.to_string(),
            )?)),
        }
    }

    pub async fn get_artifact_visualization(
        &self,
        artifact_version_id: &str,
        index: Option<i32>,
    ) -> ZenMLClientResult<workspace_models::LoadedVisualization> {
        let response = workspace_apis::artifact_versions_api::get_artifact_visualization_api_v1_artifact_versions_artifact_version_id_visualize_get(
            &self.configuration,
            artifact_version_id,
            index,
        )
        .await;
        match response {
            Ok(response) => Ok(response),
            Err(error) => Err(ZenMlClientError::Api(serde_json::to_string(
                &error.to_string(),
            )?)),
        }
    }

    pub async fn list_artifact_versions(
        &self,
        hydrate: Option<bool>,
        sort_by: Option<&str>,
        logical_operator: Option<workspace_models::LogicalOperators>,
        page: Option<i32>,
        size: Option<i32>,
        id: Option<workspace_models::Id>,
        created: Option<workspace_models::Created>,
        updated: Option<workspace_models::Updated>,
        run_metadata: Option<Vec<String>>,
        tag: Option<&str>,
        tags: Option<Vec<String>>,
        scope_user: Option<&str>,
        user: Option<workspace_models::User>,
        project: Option<workspace_models::Project>,
        artifact: Option<workspace_models::Artifact>,
        artifact_id: Option<workspace_models::ArtifactId>,
        version: Option<&str>,
        version_number: Option<workspace_models::VersionNumber>,
        uri: Option<&str>,
        materializer: Option<&str>,
        r#type: Option<&str>,
        data_type: Option<&str>,
        artifact_store_id: Option<workspace_models::ArtifactStoreId>,
        model_version_id: Option<workspace_models::ModelVersionId>,
        only_unused: Option<bool>,
        has_custom_name: Option<bool>,
        model: Option<workspace_models::ModelId>,
        pipeline_run: Option<workspace_models::PipelineRun>,
    ) -> ZenMLClientResult<workspace_models::PageArtifactVersionResponse> {
        let response =
            workspace_apis::artifact_versions_api::list_artifact_versions_api_v1_artifact_versions_get(
                &self.configuration,
                hydrate,
                sort_by,
                logical_operator,
                page,
                size,
                id,
                created,
                updated,
                run_metadata,
                tag,
                tags,
                scope_user,
                user,
                project,
                artifact,
                artifact_id,
                version,
                version_number,
                uri,
                materializer,
                r#type,
                data_type,
                artifact_store_id,
                model_version_id,
                only_unused,
                has_custom_name,
                model,
                pipeline_run,
            )
            .await;
        match response {
            Ok(response) => Ok(response),
            Err(error) => Err(ZenMlClientError::Api(serde_json::to_string(
                &error.to_string(),
            )?)),
        }
    }

    pub async fn prune_artifact_versions(
        &self,
        project_name_or_id: workspace_models::ProjectNameOrId,
        only_versions: Option<bool>,
    ) -> ZenMLClientResult<serde_json::Value> {
        let response = workspace_apis::artifact_versions_api::prune_artifact_versions_api_v1_artifact_versions_delete(
            &self.configuration,
            project_name_or_id,
            only_versions,
        )
        .await;
        match response {
            Ok(response) => Ok(response),
            Err(error) => Err(ZenMlClientError::Api(serde_json::to_string(
                &error.to_string(),
            )?)),
        }
    }

    pub async fn update_artifact_version(
        &self,
        artifact_version_id: &str,
        artifact_version_update: workspace_models::ArtifactVersionUpdate,
    ) -> ZenMLClientResult<workspace_models::ArtifactVersionResponse> {
        let response = workspace_apis::artifact_versions_api::update_artifact_version_api_v1_artifact_versions_artifact_version_id_put(
            &self.configuration,
            artifact_version_id,
            artifact_version_update,
        )
        .await;
        match response {
            Ok(response) => Ok(response),
            Err(error) => Err(ZenMlClientError::Api(serde_json::to_string(
                &error.to_string(),
            )?)),
        }
    }

    // ========================================
    // Model Versions API Methods
    // ========================================

    pub async fn create_model_version(
        &self,
        model_version_request: workspace_models::ModelVersionRequest,
        model_id: Option<&str>,
        project_name_or_id: Option<workspace_models::ProjectNameOrId>,
    ) -> ZenMLClientResult<workspace_models::ModelVersionResponse> {
        let response =
            workspace_apis::model_versions_api::create_model_version_api_v1_model_versions_post(
                &self.configuration,
                model_version_request,
                model_id,
                project_name_or_id,
            )
            .await;
        match response {
            Ok(response) => Ok(response),
            Err(error) => Err(ZenMlClientError::Api(serde_json::to_string(
                &error.to_string(),
            )?)),
        }
    }

    pub async fn delete_all_model_version_artifact_links(
        &self,
        model_version_id: &str,
        only_links: Option<bool>,
    ) -> ZenMLClientResult<()> {
        let response = workspace_apis::model_versions_api::delete_all_model_version_artifact_links_api_v1_model_versions_model_version_id_artifacts_delete(
            &self.configuration,
            model_version_id,
            only_links,
        )
        .await;
        match response {
            Ok(_) => Ok(()),
            Err(error) => Err(ZenMlClientError::Api(serde_json::to_string(
                &error.to_string(),
            )?)),
        }
    }

    pub async fn delete_model_version(&self, model_version_id: &str) -> ZenMLClientResult<()> {
        let response = workspace_apis::model_versions_api::delete_model_version_api_v1_model_versions_model_version_id_delete(
            &self.configuration,
            model_version_id,
        )
        .await;
        match response {
            Ok(_) => Ok(()),
            Err(error) => Err(ZenMlClientError::Api(serde_json::to_string(
                &error.to_string(),
            )?)),
        }
    }

    pub async fn delete_model_version_artifact_link(
        &self,
        model_version_id: &str,
        model_version_artifact_link_name_or_id: &str,
    ) -> ZenMLClientResult<()> {
        let response = workspace_apis::model_versions_api::delete_model_version_artifact_link_api_v1_model_versions_model_version_id_artifacts_model_version_artifact_link_name_or_id_delete(
            &self.configuration,
            model_version_id,
            model_version_artifact_link_name_or_id,
        )
        .await;
        match response {
            Ok(_) => Ok(()),
            Err(error) => Err(ZenMlClientError::Api(serde_json::to_string(
                &error.to_string(),
            )?)),
        }
    }

    pub async fn delete_model_version_pipeline_run_link(
        &self,
        model_version_id: &str,
        model_version_pipeline_run_link_name_or_id: &str,
    ) -> ZenMLClientResult<()> {
        let response = workspace_apis::model_versions_api::delete_model_version_pipeline_run_link_api_v1_model_versions_model_version_id_runs_model_version_pipeline_run_link_name_or_id_delete(
            &self.configuration,
            model_version_id,
            model_version_pipeline_run_link_name_or_id,
        )
        .await;
        match response {
            Ok(_) => Ok(()),
            Err(error) => Err(ZenMlClientError::Api(serde_json::to_string(
                &error.to_string(),
            )?)),
        }
    }

    pub async fn get_model_version(
        &self,
        model_version_id: &str,
        hydrate: Option<bool>,
    ) -> ZenMLClientResult<workspace_models::ModelVersionResponse> {
        let response = workspace_apis::model_versions_api::get_model_version_api_v1_model_versions_model_version_id_get(
            &self.configuration,
            model_version_id,
            hydrate,
        )
        .await;
        match response {
            Ok(response) => Ok(response),
            Err(error) => Err(ZenMlClientError::Api(serde_json::to_string(
                &error.to_string(),
            )?)),
        }
    }

    pub async fn list_model_versions_v2(
        &self,
        model_name_or_id: Option<workspace_models::ModelNameOrId>,
        hydrate: Option<bool>,
        sort_by: Option<&str>,
        logical_operator: Option<workspace_models::LogicalOperators>,
        page: Option<i32>,
        size: Option<i32>,
        id: Option<workspace_models::Id>,
        created: Option<workspace_models::Created>,
        updated: Option<workspace_models::Updated>,
        run_metadata: Option<Vec<String>>,
        tag: Option<&str>,
        tags: Option<Vec<String>>,
        scope_user: Option<&str>,
        user: Option<workspace_models::User>,
        project: Option<workspace_models::Project>,
        name: Option<&str>,
        number: Option<i32>,
        stage: Option<workspace_models::Stage>,
        model: Option<workspace_models::ModelId>,
    ) -> ZenMLClientResult<workspace_models::PageModelVersionResponse> {
        let response =
            workspace_apis::model_versions_api::list_model_versions_api_v1_model_versions_get(
                &self.configuration,
                model_name_or_id,
                hydrate,
                sort_by,
                logical_operator,
                page,
                size,
                id,
                created,
                updated,
                run_metadata,
                tag,
                tags,
                scope_user,
                user,
                project,
                name,
                number,
                stage,
                model,
            )
            .await;
        match response {
            Ok(response) => Ok(response),
            Err(error) => Err(ZenMlClientError::Api(serde_json::to_string(
                &error.to_string(),
            )?)),
        }
    }

    pub async fn update_model_version(
        &self,
        model_version_id: &str,
        model_version_update: workspace_models::ModelVersionUpdate,
    ) -> ZenMLClientResult<workspace_models::ModelVersionResponse> {
        let response = workspace_apis::model_versions_api::update_model_version_api_v1_model_versions_model_version_id_put(
            &self.configuration,
            model_version_id,
            model_version_update,
        )
        .await;
        match response {
            Ok(response) => Ok(response),
            Err(error) => Err(ZenMlClientError::Api(serde_json::to_string(
                &error.to_string(),
            )?)),
        }
    }

    // ========================================
    // Model Version Artifacts API Methods
    // ========================================

    pub async fn create_model_version_artifact_link(
        &self,
        model_version_artifact_request: workspace_models::ModelVersionArtifactRequest,
    ) -> ZenMLClientResult<workspace_models::ModelVersionArtifactResponse> {
        let response = workspace_apis::model_version_artifacts_api::create_model_version_artifact_link_api_v1_model_version_artifacts_post(
            &self.configuration,
            model_version_artifact_request,
        )
        .await;
        match response {
            Ok(response) => Ok(response),
            Err(error) => Err(ZenMlClientError::Api(serde_json::to_string(
                &error.to_string(),
            )?)),
        }
    }

    pub async fn list_model_version_artifact_links(
        &self,
        hydrate: Option<bool>,
        sort_by: Option<&str>,
        logical_operator: Option<workspace_models::LogicalOperators>,
        page: Option<i32>,
        size: Option<i32>,
        id: Option<workspace_models::Id>,
        created: Option<workspace_models::Created>,
        updated: Option<workspace_models::Updated>,
        model_version_id: Option<workspace_models::ModelVersionId>,
        artifact_version_id: Option<workspace_models::ArtifactVersionId>,
        artifact_name: Option<&str>,
        only_data_artifacts: Option<bool>,
        only_model_artifacts: Option<bool>,
        only_deployment_artifacts: Option<bool>,
        has_custom_name: Option<bool>,
        user: Option<workspace_models::User>,
    ) -> ZenMLClientResult<workspace_models::PageModelVersionArtifactResponse> {
        let response = workspace_apis::model_version_artifacts_api::list_model_version_artifact_links_api_v1_model_version_artifacts_get(
            &self.configuration,
            hydrate,
            sort_by,
            logical_operator,
            page,
            size,
            id,
            created,
            updated,
            model_version_id,
            artifact_version_id,
            artifact_name,
            only_data_artifacts,
            only_model_artifacts,
            only_deployment_artifacts,
            has_custom_name,
            user,
        )
        .await;
        match response {
            Ok(response) => Ok(response),
            Err(error) => Err(ZenMlClientError::Api(serde_json::to_string(
                &error.to_string(),
            )?)),
        }
    }

    // ========================================
    // Tags API Methods
    // ========================================

    pub async fn create_tag(
        &self,
        tag_request: workspace_models::TagRequest,
    ) -> ZenMLClientResult<workspace_models::TagResponse> {
        let response =
            workspace_apis::tags_api::create_tag_api_v1_tags_post(&self.configuration, tag_request)
                .await;
        match response {
            Ok(response) => Ok(response),
            Err(error) => Err(ZenMlClientError::Api(serde_json::to_string(
                &error.to_string(),
            )?)),
        }
    }

    pub async fn delete_tag(&self, tag_id: &str) -> ZenMLClientResult<()> {
        let response = workspace_apis::tags_api::delete_tag_api_v1_tags_tag_id_delete(
            &self.configuration,
            tag_id,
        )
        .await;
        match response {
            Ok(_) => Ok(()),
            Err(error) => Err(ZenMlClientError::Api(serde_json::to_string(
                &error.to_string(),
            )?)),
        }
    }

    pub async fn get_tag(
        &self,
        tag_id: &str,
        hydrate: Option<bool>,
    ) -> ZenMLClientResult<workspace_models::TagResponse> {
        let response = workspace_apis::tags_api::get_tag_api_v1_tags_tag_id_get(
            &self.configuration,
            tag_id,
            hydrate,
        )
        .await;
        match response {
            Ok(response) => Ok(response),
            Err(error) => Err(ZenMlClientError::Api(serde_json::to_string(
                &error.to_string(),
            )?)),
        }
    }

    pub async fn list_tags(
        &self,
        hydrate: Option<bool>,
        sort_by: Option<&str>,
        logical_operator: Option<workspace_models::LogicalOperators>,
        page: Option<i32>,
        size: Option<i32>,
        id: Option<workspace_models::Id>,
        created: Option<workspace_models::Created>,
        updated: Option<workspace_models::Updated>,
        scope_user: Option<&str>,
        user: Option<workspace_models::User>,
        name: Option<&str>,
        color: Option<workspace_models::ColorVariants>,
        exclusive: Option<bool>,
        resource_type: Option<workspace_models::TaggableResourceTypes>,
    ) -> ZenMLClientResult<workspace_models::PageTagResponse> {
        let response = workspace_apis::tags_api::list_tags_api_v1_tags_get(
            &self.configuration,
            hydrate,
            sort_by,
            logical_operator,
            page,
            size,
            id,
            created,
            updated,
            scope_user,
            user,
            name,
            color,
            exclusive,
            resource_type,
        )
        .await;
        match response {
            Ok(response) => Ok(response),
            Err(error) => Err(ZenMlClientError::Api(serde_json::to_string(
                &error.to_string(),
            )?)),
        }
    }

    pub async fn update_tag(
        &self,
        tag_id: &str,
        tag_update: workspace_models::TagUpdate,
    ) -> ZenMLClientResult<workspace_models::TagResponse> {
        let response = workspace_apis::tags_api::update_tag_api_v1_tags_tag_id_put(
            &self.configuration,
            tag_id,
            tag_update,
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

async fn _get_workspace_server_info(
    configuration: &WorkspaceConfiguration,
) -> ZenMLClientResult<workspace_models::ServerModel> {
    let response = workspace_apis::server_api::server_info_api_v1_info_get(configuration).await;
    match response {
        Ok(response) => Ok(response),
        Err(error) => Err(ZenMlClientError::Api(serde_json::to_string(
            &error.to_string(),
        )?)),
    }
}
