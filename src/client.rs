//! Generated high-level clients for the ZenML APIs.
//!
//! One method per route. Required parameters are positional; optional
//! parameters ride in the per-route `*Options` structs defined next to each
//! API function. `ZenMLProClient` adds the admin login / workspace login flow
//! on top.

use crate::admin::apis as admin_apis;
use crate::admin::apis::configuration::Configuration as AdminConfiguration;
use crate::admin::models as admin_models;
use crate::workspace::apis as workspace_apis;
use crate::workspace::apis::configuration::Configuration as WorkspaceConfiguration;
use crate::workspace::models as workspace_models;
use thiserror::Error;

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

#[derive(Debug, Clone)]
pub struct ZenMLWorkspaceClient {
    pub configuration: WorkspaceConfiguration,
}

impl ZenMLWorkspaceClient {
    pub fn new(configuration: WorkspaceConfiguration) -> Self {
        Self { configuration }
    }

    /// Client for a server at `base_path` with a bearer token already
    /// in hand.
    pub fn from_url_and_token(base_path: String, bearer_access_token: String) -> Self {
        let mut configuration = WorkspaceConfiguration::new();
        configuration.base_path = base_path;
        configuration.user_agent = Some("ZenML Pro Rust Client".to_string());
        configuration.bearer_access_token = Some(bearer_access_token);
        Self { configuration }
    }

    /// Calls [`workspace_apis::api_keys_api::create_api_key_api_v1_service_accounts_service_account_id_api_keys_post`].
    pub async fn create_api_key(
        &self,
        service_account_id: &str,
        api_key_request: workspace_models::ApiKeyRequest,
    ) -> ZenMLClientResult<workspace_models::ApiKeyResponse> {
        workspace_apis::api_keys_api::create_api_key_api_v1_service_accounts_service_account_id_api_keys_post(&self.configuration, service_account_id, api_key_request)
            .await
            .map_err(|error| ZenMlClientError::Api(format!("{:?}", error)))
    }

    /// Calls [`workspace_apis::api_keys_api::create_service_account_api_v1_service_accounts_post`].
    pub async fn create_service_account(
        &self,
        service_account_request: workspace_models::ServiceAccountRequest,
    ) -> ZenMLClientResult<workspace_models::ServiceAccountResponse> {
        workspace_apis::api_keys_api::create_service_account_api_v1_service_accounts_post(
            &self.configuration,
            service_account_request,
        )
        .await
        .map_err(|error| ZenMlClientError::Api(format!("{:?}", error)))
    }

    /// Calls [`workspace_apis::api_keys_api::delete_api_key_api_v1_service_accounts_service_account_id_api_keys_api_key_name_or_id_delete`].
    pub async fn delete_api_key(
        &self,
        service_account_id: &str,
        api_key_name_or_id: &str,
    ) -> ZenMLClientResult<serde_json::Value> {
        workspace_apis::api_keys_api::delete_api_key_api_v1_service_accounts_service_account_id_api_keys_api_key_name_or_id_delete(&self.configuration, service_account_id, api_key_name_or_id)
            .await
            .map_err(|error| ZenMlClientError::Api(format!("{:?}", error)))
    }

    /// Calls [`workspace_apis::api_keys_api::delete_service_account_api_v1_service_accounts_service_account_name_or_id_delete`].
    pub async fn delete_service_account(
        &self,
        service_account_name_or_id: &str,
    ) -> ZenMLClientResult<serde_json::Value> {
        workspace_apis::api_keys_api::delete_service_account_api_v1_service_accounts_service_account_name_or_id_delete(&self.configuration, service_account_name_or_id)
            .await
            .map_err(|error| ZenMlClientError::Api(format!("{:?}", error)))
    }

    /// Calls [`workspace_apis::api_keys_api::get_api_key_api_v1_service_accounts_service_account_id_api_keys_api_key_name_or_id_get`].
    pub async fn get_api_key(
        &self,
        service_account_id: &str,
        api_key_name_or_id: &str,
        options: workspace_apis::api_keys_api::GetApiKeyOptions,
    ) -> ZenMLClientResult<workspace_models::ApiKeyResponse> {
        workspace_apis::api_keys_api::get_api_key_api_v1_service_accounts_service_account_id_api_keys_api_key_name_or_id_get(&self.configuration, service_account_id, api_key_name_or_id, options)
            .await
            .map_err(|error| ZenMlClientError::Api(format!("{:?}", error)))
    }

    /// Calls [`workspace_apis::api_keys_api::get_service_account_api_v1_service_accounts_service_account_name_or_id_get`].
    pub async fn get_service_account(
        &self,
        service_account_name_or_id: &str,
        options: workspace_apis::api_keys_api::GetServiceAccountOptions,
    ) -> ZenMLClientResult<workspace_models::ServiceAccountResponse> {
        workspace_apis::api_keys_api::get_service_account_api_v1_service_accounts_service_account_name_or_id_get(&self.configuration, service_account_name_or_id, options)
            .await
            .map_err(|error| ZenMlClientError::Api(format!("{:?}", error)))
    }

    /// Calls [`workspace_apis::api_keys_api::list_api_keys_api_v1_service_accounts_service_account_id_api_keys_get`].
    pub async fn list_api_keys(
        &self,
        service_account_id: &str,
        options: workspace_apis::api_keys_api::ListApiKeysOptions,
    ) -> ZenMLClientResult<workspace_models::PageApiKeyResponse> {
        workspace_apis::api_keys_api::list_api_keys_api_v1_service_accounts_service_account_id_api_keys_get(&self.configuration, service_account_id, options)
            .await
            .map_err(|error| ZenMlClientError::Api(format!("{:?}", error)))
    }

    /// Calls [`workspace_apis::api_keys_api::list_service_accounts_api_v1_service_accounts_get`].
    pub async fn list_service_accounts(
        &self,
        options: workspace_apis::api_keys_api::ListServiceAccountsOptions,
    ) -> ZenMLClientResult<workspace_models::PageServiceAccountResponse> {
        workspace_apis::api_keys_api::list_service_accounts_api_v1_service_accounts_get(
            &self.configuration,
            options,
        )
        .await
        .map_err(|error| ZenMlClientError::Api(format!("{:?}", error)))
    }

    /// Calls [`workspace_apis::api_keys_api::rotate_api_key_api_v1_service_accounts_service_account_id_api_keys_api_key_name_or_id_rotate_put`].
    pub async fn rotate_api_key(
        &self,
        service_account_id: &str,
        api_key_name_or_id: &str,
        api_key_rotate_request: workspace_models::ApiKeyRotateRequest,
    ) -> ZenMLClientResult<workspace_models::ApiKeyResponse> {
        workspace_apis::api_keys_api::rotate_api_key_api_v1_service_accounts_service_account_id_api_keys_api_key_name_or_id_rotate_put(&self.configuration, service_account_id, api_key_name_or_id, api_key_rotate_request)
            .await
            .map_err(|error| ZenMlClientError::Api(format!("{:?}", error)))
    }

    /// Calls [`workspace_apis::api_keys_api::update_api_key_api_v1_service_accounts_service_account_id_api_keys_api_key_name_or_id_put`].
    pub async fn update_api_key(
        &self,
        service_account_id: &str,
        api_key_name_or_id: &str,
        api_key_update: workspace_models::ApiKeyUpdate,
    ) -> ZenMLClientResult<workspace_models::ApiKeyResponse> {
        workspace_apis::api_keys_api::update_api_key_api_v1_service_accounts_service_account_id_api_keys_api_key_name_or_id_put(&self.configuration, service_account_id, api_key_name_or_id, api_key_update)
            .await
            .map_err(|error| ZenMlClientError::Api(format!("{:?}", error)))
    }

    /// Calls [`workspace_apis::api_keys_api::update_service_account_api_v1_service_accounts_service_account_name_or_id_put`].
    pub async fn update_service_account(
        &self,
        service_account_name_or_id: &str,
        service_account_update: workspace_models::ServiceAccountUpdate,
    ) -> ZenMLClientResult<workspace_models::ServiceAccountResponse> {
        workspace_apis::api_keys_api::update_service_account_api_v1_service_accounts_service_account_name_or_id_put(&self.configuration, service_account_name_or_id, service_account_update)
            .await
            .map_err(|error| ZenMlClientError::Api(format!("{:?}", error)))
    }

    /// Calls [`workspace_apis::artifact_versions_api::batch_create_artifact_version_api_v1_artifact_versions_batch_post`].
    pub async fn batch_create_artifact_version(
        &self,
        artifact_version_request: Vec<workspace_models::ArtifactVersionRequest>,
    ) -> ZenMLClientResult<Vec<workspace_models::ArtifactVersionResponse>> {
        workspace_apis::artifact_versions_api::batch_create_artifact_version_api_v1_artifact_versions_batch_post(&self.configuration, artifact_version_request)
            .await
            .map_err(|error| ZenMlClientError::Api(format!("{:?}", error)))
    }

    /// Calls [`workspace_apis::artifact_versions_api::create_artifact_version_api_v1_artifact_versions_post`].
    pub async fn create_artifact_version(
        &self,
        artifact_version_request: workspace_models::ArtifactVersionRequest,
    ) -> ZenMLClientResult<workspace_models::ArtifactVersionResponse> {
        workspace_apis::artifact_versions_api::create_artifact_version_api_v1_artifact_versions_post(&self.configuration, artifact_version_request)
            .await
            .map_err(|error| ZenMlClientError::Api(format!("{:?}", error)))
    }

    /// Calls [`workspace_apis::artifact_versions_api::delete_artifact_version_api_v1_artifact_versions_artifact_version_id_delete`].
    pub async fn delete_artifact_version(
        &self,
        artifact_version_id: &str,
        options: workspace_apis::artifact_versions_api::DeleteArtifactVersionOptions,
    ) -> ZenMLClientResult<serde_json::Value> {
        workspace_apis::artifact_versions_api::delete_artifact_version_api_v1_artifact_versions_artifact_version_id_delete(&self.configuration, artifact_version_id, options)
            .await
            .map_err(|error| ZenMlClientError::Api(format!("{:?}", error)))
    }

    /// Calls [`workspace_apis::artifact_versions_api::download_artifact_data_api_v1_artifact_versions_artifact_version_id_data_get`].
    pub async fn download_artifact_data(
        &self,
        artifact_version_id: &str,
        token: &str,
    ) -> ZenMLClientResult<serde_json::Value> {
        workspace_apis::artifact_versions_api::download_artifact_data_api_v1_artifact_versions_artifact_version_id_data_get(&self.configuration, artifact_version_id, token)
            .await
            .map_err(|error| ZenMlClientError::Api(format!("{:?}", error)))
    }

    /// Calls [`workspace_apis::artifact_versions_api::get_artifact_download_token_api_v1_artifact_versions_artifact_version_id_download_token_get`].
    pub async fn get_artifact_download_token(
        &self,
        artifact_version_id: &str,
    ) -> ZenMLClientResult<String> {
        workspace_apis::artifact_versions_api::get_artifact_download_token_api_v1_artifact_versions_artifact_version_id_download_token_get(&self.configuration, artifact_version_id)
            .await
            .map_err(|error| ZenMlClientError::Api(format!("{:?}", error)))
    }

    /// Calls [`workspace_apis::artifact_versions_api::get_artifact_version_api_v1_artifact_versions_artifact_version_id_get`].
    pub async fn get_artifact_version(
        &self,
        artifact_version_id: &str,
        options: workspace_apis::artifact_versions_api::GetArtifactVersionOptions,
    ) -> ZenMLClientResult<workspace_models::ArtifactVersionResponse> {
        workspace_apis::artifact_versions_api::get_artifact_version_api_v1_artifact_versions_artifact_version_id_get(&self.configuration, artifact_version_id, options)
            .await
            .map_err(|error| ZenMlClientError::Api(format!("{:?}", error)))
    }

    /// Calls [`workspace_apis::artifact_versions_api::get_artifact_visualization_api_v1_artifact_versions_artifact_version_id_visualize_get`].
    pub async fn get_artifact_visualization(
        &self,
        artifact_version_id: &str,
        options: workspace_apis::artifact_versions_api::GetArtifactVisualizationOptions,
    ) -> ZenMLClientResult<workspace_models::LoadedVisualization> {
        workspace_apis::artifact_versions_api::get_artifact_visualization_api_v1_artifact_versions_artifact_version_id_visualize_get(&self.configuration, artifact_version_id, options)
            .await
            .map_err(|error| ZenMlClientError::Api(format!("{:?}", error)))
    }

    /// Calls [`workspace_apis::artifact_versions_api::list_artifact_versions_api_v1_artifact_versions_get`].
    pub async fn list_artifact_versions(
        &self,
        options: workspace_apis::artifact_versions_api::ListArtifactVersionsOptions,
    ) -> ZenMLClientResult<workspace_models::PageArtifactVersionResponse> {
        workspace_apis::artifact_versions_api::list_artifact_versions_api_v1_artifact_versions_get(
            &self.configuration,
            options,
        )
        .await
        .map_err(|error| ZenMlClientError::Api(format!("{:?}", error)))
    }

    /// Calls [`workspace_apis::artifact_versions_api::prune_artifact_versions_api_v1_artifact_versions_delete`].
    pub async fn prune_artifact_versions(
        &self,
        project_name_or_id: workspace_models::ProjectNameOrId,
        options: workspace_apis::artifact_versions_api::PruneArtifactVersionsOptions,
    ) -> ZenMLClientResult<serde_json::Value> {
        workspace_apis::artifact_versions_api::prune_artifact_versions_api_v1_artifact_versions_delete(&self.configuration, project_name_or_id, options)
            .await
            .map_err(|error| ZenMlClientError::Api(format!("{:?}", error)))
    }

    /// Calls [`workspace_apis::artifact_versions_api::update_artifact_version_api_v1_artifact_versions_artifact_version_id_put`].
    pub async fn update_artifact_version(
        &self,
        artifact_version_id: &str,
        artifact_version_update: workspace_models::ArtifactVersionUpdate,
    ) -> ZenMLClientResult<workspace_models::ArtifactVersionResponse> {
        workspace_apis::artifact_versions_api::update_artifact_version_api_v1_artifact_versions_artifact_version_id_put(&self.configuration, artifact_version_id, artifact_version_update)
            .await
            .map_err(|error| ZenMlClientError::Api(format!("{:?}", error)))
    }

    /// Calls [`workspace_apis::artifacts_api::create_artifact_api_v1_artifacts_post`].
    pub async fn create_artifact(
        &self,
        artifact_request: workspace_models::ArtifactRequest,
    ) -> ZenMLClientResult<workspace_models::ArtifactResponse> {
        workspace_apis::artifacts_api::create_artifact_api_v1_artifacts_post(
            &self.configuration,
            artifact_request,
        )
        .await
        .map_err(|error| ZenMlClientError::Api(format!("{:?}", error)))
    }

    /// Calls [`workspace_apis::artifacts_api::delete_artifact_api_v1_artifacts_artifact_id_delete`].
    pub async fn delete_artifact(&self, artifact_id: &str) -> ZenMLClientResult<serde_json::Value> {
        workspace_apis::artifacts_api::delete_artifact_api_v1_artifacts_artifact_id_delete(
            &self.configuration,
            artifact_id,
        )
        .await
        .map_err(|error| ZenMlClientError::Api(format!("{:?}", error)))
    }

    /// Calls [`workspace_apis::artifacts_api::get_artifact_api_v1_artifacts_artifact_id_get`].
    pub async fn get_artifact(
        &self,
        artifact_id: &str,
        options: workspace_apis::artifacts_api::GetArtifactOptions,
    ) -> ZenMLClientResult<workspace_models::ArtifactResponse> {
        workspace_apis::artifacts_api::get_artifact_api_v1_artifacts_artifact_id_get(
            &self.configuration,
            artifact_id,
            options,
        )
        .await
        .map_err(|error| ZenMlClientError::Api(format!("{:?}", error)))
    }

    /// Calls [`workspace_apis::artifacts_api::list_artifacts_api_v1_artifacts_get`].
    pub async fn list_artifacts(
        &self,
        options: workspace_apis::artifacts_api::ListArtifactsOptions,
    ) -> ZenMLClientResult<workspace_models::PageArtifactResponse> {
        workspace_apis::artifacts_api::list_artifacts_api_v1_artifacts_get(
            &self.configuration,
            options,
        )
        .await
        .map_err(|error| ZenMlClientError::Api(format!("{:?}", error)))
    }

    /// Calls [`workspace_apis::artifacts_api::update_artifact_api_v1_artifacts_artifact_id_put`].
    pub async fn update_artifact(
        &self,
        artifact_id: &str,
        artifact_update: workspace_models::ArtifactUpdate,
    ) -> ZenMLClientResult<workspace_models::ArtifactResponse> {
        workspace_apis::artifacts_api::update_artifact_api_v1_artifacts_artifact_id_put(
            &self.configuration,
            artifact_id,
            artifact_update,
        )
        .await
        .map_err(|error| ZenMlClientError::Api(format!("{:?}", error)))
    }

    /// Calls [`workspace_apis::auth_api::api_token_api_v1_api_token_get`].
    pub async fn api_token(
        &self,
        options: workspace_apis::auth_api::ApiTokenOptions,
    ) -> ZenMLClientResult<String> {
        workspace_apis::auth_api::api_token_api_v1_api_token_get(&self.configuration, options)
            .await
            .map_err(|error| ZenMlClientError::Api(format!("{:?}", error)))
    }

    /// Calls [`workspace_apis::auth_api::device_authorization_api_v1_device_authorization_post`].
    pub async fn device_authorization(
        &self,
        client_id: &str,
    ) -> ZenMLClientResult<workspace_models::OAuthDeviceAuthorizationResponse> {
        workspace_apis::auth_api::device_authorization_api_v1_device_authorization_post(
            &self.configuration,
            client_id,
        )
        .await
        .map_err(|error| ZenMlClientError::Api(format!("{:?}", error)))
    }

    /// Calls [`workspace_apis::auth_api::logout_api_v1_logout_get`].
    pub async fn logout(&self) -> ZenMLClientResult<serde_json::Value> {
        workspace_apis::auth_api::logout_api_v1_logout_get(&self.configuration)
            .await
            .map_err(|error| ZenMlClientError::Api(format!("{:?}", error)))
    }

    /// Calls [`workspace_apis::auth_api::token_api_v1_login_post`].
    pub async fn token(
        &self,
        options: workspace_apis::auth_api::TokenOptions,
    ) -> ZenMLClientResult<workspace_models::ResponseTokenApiV1LoginPost> {
        workspace_apis::auth_api::token_api_v1_login_post(&self.configuration, options)
            .await
            .map_err(|error| ZenMlClientError::Api(format!("{:?}", error)))
    }

    /// Calls [`workspace_apis::authorized_devices_api::delete_authorized_device_api_v1_devices_device_id_delete`].
    pub async fn delete_authorized_device(
        &self,
        device_id: &str,
    ) -> ZenMLClientResult<serde_json::Value> {
        workspace_apis::authorized_devices_api::delete_authorized_device_api_v1_devices_device_id_delete(&self.configuration, device_id)
            .await
            .map_err(|error| ZenMlClientError::Api(format!("{:?}", error)))
    }

    /// Calls [`workspace_apis::authorized_devices_api::get_authorization_device_api_v1_devices_device_id_get`].
    pub async fn get_authorization_device(
        &self,
        device_id: &str,
        options: workspace_apis::authorized_devices_api::GetAuthorizationDeviceOptions,
    ) -> ZenMLClientResult<workspace_models::OAuthDeviceResponse> {
        workspace_apis::authorized_devices_api::get_authorization_device_api_v1_devices_device_id_get(&self.configuration, device_id, options)
            .await
            .map_err(|error| ZenMlClientError::Api(format!("{:?}", error)))
    }

    /// Calls [`workspace_apis::authorized_devices_api::list_authorized_devices_api_v1_devices_get`].
    pub async fn list_authorized_devices(
        &self,
        options: workspace_apis::authorized_devices_api::ListAuthorizedDevicesOptions,
    ) -> ZenMLClientResult<workspace_models::PageOAuthDeviceResponse> {
        workspace_apis::authorized_devices_api::list_authorized_devices_api_v1_devices_get(
            &self.configuration,
            options,
        )
        .await
        .map_err(|error| ZenMlClientError::Api(format!("{:?}", error)))
    }

    /// Calls [`workspace_apis::authorized_devices_api::update_authorized_device_api_v1_devices_device_id_put`].
    pub async fn update_authorized_device(
        &self,
        device_id: &str,
        o_auth_device_update: workspace_models::OAuthDeviceUpdate,
    ) -> ZenMLClientResult<workspace_models::OAuthDeviceResponse> {
        workspace_apis::authorized_devices_api::update_authorized_device_api_v1_devices_device_id_put(&self.configuration, device_id, o_auth_device_update)
            .await
            .map_err(|error| ZenMlClientError::Api(format!("{:?}", error)))
    }

    /// Calls [`workspace_apis::authorized_devices_api::verify_authorized_device_api_v1_devices_device_id_verify_put`].
    pub async fn verify_authorized_device(
        &self,
        device_id: &str,
        o_auth_device_verification_request: workspace_models::OAuthDeviceVerificationRequest,
    ) -> ZenMLClientResult<workspace_models::OAuthDeviceResponse> {
        workspace_apis::authorized_devices_api::verify_authorized_device_api_v1_devices_device_id_verify_put(&self.configuration, device_id, o_auth_device_verification_request)
            .await
            .map_err(|error| ZenMlClientError::Api(format!("{:?}", error)))
    }

    /// Calls [`workspace_apis::builds_api::create_build_api_v1_pipeline_builds_post`].
    pub async fn create_build(
        &self,
        pipeline_build_request: workspace_models::PipelineBuildRequest,
        options: workspace_apis::builds_api::CreateBuildOptions,
    ) -> ZenMLClientResult<workspace_models::PipelineBuildResponse> {
        workspace_apis::builds_api::create_build_api_v1_pipeline_builds_post(
            &self.configuration,
            pipeline_build_request,
            options,
        )
        .await
        .map_err(|error| ZenMlClientError::Api(format!("{:?}", error)))
    }

    /// Calls [`workspace_apis::builds_api::delete_build_api_v1_pipeline_builds_build_id_delete`].
    pub async fn delete_build(&self, build_id: &str) -> ZenMLClientResult<serde_json::Value> {
        workspace_apis::builds_api::delete_build_api_v1_pipeline_builds_build_id_delete(
            &self.configuration,
            build_id,
        )
        .await
        .map_err(|error| ZenMlClientError::Api(format!("{:?}", error)))
    }

    /// Calls [`workspace_apis::builds_api::get_build_api_v1_pipeline_builds_build_id_get`].
    pub async fn get_build(
        &self,
        build_id: &str,
        options: workspace_apis::builds_api::GetBuildOptions,
    ) -> ZenMLClientResult<workspace_models::PipelineBuildResponse> {
        workspace_apis::builds_api::get_build_api_v1_pipeline_builds_build_id_get(
            &self.configuration,
            build_id,
            options,
        )
        .await
        .map_err(|error| ZenMlClientError::Api(format!("{:?}", error)))
    }

    /// Calls [`workspace_apis::builds_api::list_builds_api_v1_pipeline_builds_get`].
    pub async fn list_builds(
        &self,
        options: workspace_apis::builds_api::ListBuildsOptions,
    ) -> ZenMLClientResult<workspace_models::PagePipelineBuildResponse> {
        workspace_apis::builds_api::list_builds_api_v1_pipeline_builds_get(
            &self.configuration,
            options,
        )
        .await
        .map_err(|error| ZenMlClientError::Api(format!("{:?}", error)))
    }

    /// Calls [`workspace_apis::code_repositories_api::create_code_repository_api_v1_code_repositories_post`].
    pub async fn create_code_repository(
        &self,
        code_repository_request: workspace_models::CodeRepositoryRequest,
        options: workspace_apis::code_repositories_api::CreateCodeRepositoryOptions,
    ) -> ZenMLClientResult<workspace_models::CodeRepositoryResponse> {
        workspace_apis::code_repositories_api::create_code_repository_api_v1_code_repositories_post(
            &self.configuration,
            code_repository_request,
            options,
        )
        .await
        .map_err(|error| ZenMlClientError::Api(format!("{:?}", error)))
    }

    /// Calls [`workspace_apis::code_repositories_api::delete_code_repository_api_v1_code_repositories_code_repository_id_delete`].
    pub async fn delete_code_repository(
        &self,
        code_repository_id: &str,
    ) -> ZenMLClientResult<serde_json::Value> {
        workspace_apis::code_repositories_api::delete_code_repository_api_v1_code_repositories_code_repository_id_delete(&self.configuration, code_repository_id)
            .await
            .map_err(|error| ZenMlClientError::Api(format!("{:?}", error)))
    }

    /// Calls [`workspace_apis::code_repositories_api::get_code_repository_api_v1_code_repositories_code_repository_id_get`].
    pub async fn get_code_repository(
        &self,
        code_repository_id: &str,
        options: workspace_apis::code_repositories_api::GetCodeRepositoryOptions,
    ) -> ZenMLClientResult<workspace_models::CodeRepositoryResponse> {
        workspace_apis::code_repositories_api::get_code_repository_api_v1_code_repositories_code_repository_id_get(&self.configuration, code_repository_id, options)
            .await
            .map_err(|error| ZenMlClientError::Api(format!("{:?}", error)))
    }

    /// Calls [`workspace_apis::code_repositories_api::list_code_repositories_api_v1_code_repositories_get`].
    pub async fn list_code_repositories(
        &self,
        options: workspace_apis::code_repositories_api::ListCodeRepositoriesOptions,
    ) -> ZenMLClientResult<workspace_models::PageCodeRepositoryResponse> {
        workspace_apis::code_repositories_api::list_code_repositories_api_v1_code_repositories_get(
            &self.configuration,
            options,
        )
        .await
        .map_err(|error| ZenMlClientError::Api(format!("{:?}", error)))
    }

    /// Calls [`workspace_apis::code_repositories_api::update_code_repository_api_v1_code_repositories_code_repository_id_put`].
    pub async fn update_code_repository(
        &self,
        code_repository_id: &str,
        code_repository_update: workspace_models::CodeRepositoryUpdate,
    ) -> ZenMLClientResult<workspace_models::CodeRepositoryResponse> {
        workspace_apis::code_repositories_api::update_code_repository_api_v1_code_repositories_code_repository_id_put(&self.configuration, code_repository_id, code_repository_update)
            .await
            .map_err(|error| ZenMlClientError::Api(format!("{:?}", error)))
    }

    /// Calls [`workspace_apis::curated_visualizations_api::create_curated_visualization_api_v1_curated_visualizations_post`].
    pub async fn create_curated_visualization(
        &self,
        curated_visualization_request: workspace_models::CuratedVisualizationRequest,
    ) -> ZenMLClientResult<workspace_models::CuratedVisualizationResponse> {
        workspace_apis::curated_visualizations_api::create_curated_visualization_api_v1_curated_visualizations_post(&self.configuration, curated_visualization_request)
            .await
            .map_err(|error| ZenMlClientError::Api(format!("{:?}", error)))
    }

    /// Calls [`workspace_apis::curated_visualizations_api::delete_curated_visualization_api_v1_curated_visualizations_visualization_id_delete`].
    pub async fn delete_curated_visualization(
        &self,
        visualization_id: &str,
    ) -> ZenMLClientResult<serde_json::Value> {
        workspace_apis::curated_visualizations_api::delete_curated_visualization_api_v1_curated_visualizations_visualization_id_delete(&self.configuration, visualization_id)
            .await
            .map_err(|error| ZenMlClientError::Api(format!("{:?}", error)))
    }

    /// Calls [`workspace_apis::curated_visualizations_api::get_curated_visualization_api_v1_curated_visualizations_visualization_id_get`].
    pub async fn get_curated_visualization(
        &self,
        visualization_id: &str,
        options: workspace_apis::curated_visualizations_api::GetCuratedVisualizationOptions,
    ) -> ZenMLClientResult<workspace_models::CuratedVisualizationResponse> {
        workspace_apis::curated_visualizations_api::get_curated_visualization_api_v1_curated_visualizations_visualization_id_get(&self.configuration, visualization_id, options)
            .await
            .map_err(|error| ZenMlClientError::Api(format!("{:?}", error)))
    }

    /// Calls [`workspace_apis::curated_visualizations_api::update_curated_visualization_api_v1_curated_visualizations_visualization_id_put`].
    pub async fn update_curated_visualization(
        &self,
        visualization_id: &str,
        curated_visualization_update: workspace_models::CuratedVisualizationUpdate,
    ) -> ZenMLClientResult<workspace_models::CuratedVisualizationResponse> {
        workspace_apis::curated_visualizations_api::update_curated_visualization_api_v1_curated_visualizations_visualization_id_put(&self.configuration, visualization_id, curated_visualization_update)
            .await
            .map_err(|error| ZenMlClientError::Api(format!("{:?}", error)))
    }

    /// Calls [`workspace_apis::default_api::health_health_get`].
    pub async fn health_health_get(&self) -> ZenMLClientResult<String> {
        workspace_apis::default_api::health_health_get(&self.configuration)
            .await
            .map_err(|error| ZenMlClientError::Api(format!("{:?}", error)))
    }

    /// Calls [`workspace_apis::default_api::ready_ready_get`].
    pub async fn ready_ready_get(&self) -> ZenMLClientResult<String> {
        workspace_apis::default_api::ready_ready_get(&self.configuration)
            .await
            .map_err(|error| ZenMlClientError::Api(format!("{:?}", error)))
    }

    /// Calls [`workspace_apis::deployments_api::create_deployment_api_v1_deployments_post`].
    pub async fn create_deployment(
        &self,
        deployment_request: workspace_models::DeploymentRequest,
    ) -> ZenMLClientResult<workspace_models::DeploymentResponse> {
        workspace_apis::deployments_api::create_deployment_api_v1_deployments_post(
            &self.configuration,
            deployment_request,
        )
        .await
        .map_err(|error| ZenMlClientError::Api(format!("{:?}", error)))
    }

    /// Calls [`workspace_apis::deployments_api::delete_deployment_api_v1_deployments_deployment_id_delete`].
    pub async fn delete_deployment(
        &self,
        deployment_id: &str,
    ) -> ZenMLClientResult<serde_json::Value> {
        workspace_apis::deployments_api::delete_deployment_api_v1_deployments_deployment_id_delete(
            &self.configuration,
            deployment_id,
        )
        .await
        .map_err(|error| ZenMlClientError::Api(format!("{:?}", error)))
    }

    /// Calls [`workspace_apis::deployments_api::get_deployment_api_v1_deployments_deployment_id_get`].
    pub async fn get_deployment(
        &self,
        deployment_id: &str,
        options: workspace_apis::deployments_api::GetDeploymentOptions,
    ) -> ZenMLClientResult<workspace_models::DeploymentResponse> {
        workspace_apis::deployments_api::get_deployment_api_v1_deployments_deployment_id_get(
            &self.configuration,
            deployment_id,
            options,
        )
        .await
        .map_err(|error| ZenMlClientError::Api(format!("{:?}", error)))
    }

    /// Calls [`workspace_apis::deployments_api::list_deployments_api_v1_deployments_get`].
    pub async fn list_deployments(
        &self,
        options: workspace_apis::deployments_api::ListDeploymentsOptions,
    ) -> ZenMLClientResult<workspace_models::PageDeploymentResponse> {
        workspace_apis::deployments_api::list_deployments_api_v1_deployments_get(
            &self.configuration,
            options,
        )
        .await
        .map_err(|error| ZenMlClientError::Api(format!("{:?}", error)))
    }

    /// Calls [`workspace_apis::deployments_api::update_deployment_api_v1_deployments_deployment_id_put`].
    pub async fn update_deployment(
        &self,
        deployment_id: &str,
        deployment_update: workspace_models::DeploymentUpdate,
    ) -> ZenMLClientResult<workspace_models::DeploymentResponse> {
        workspace_apis::deployments_api::update_deployment_api_v1_deployments_deployment_id_put(
            &self.configuration,
            deployment_id,
            deployment_update,
        )
        .await
        .map_err(|error| ZenMlClientError::Api(format!("{:?}", error)))
    }

    /// Calls [`workspace_apis::flavors_api::create_flavor_api_v1_flavors_post`].
    pub async fn create_flavor(
        &self,
        flavor_request: workspace_models::FlavorRequest,
    ) -> ZenMLClientResult<workspace_models::FlavorResponse> {
        workspace_apis::flavors_api::create_flavor_api_v1_flavors_post(
            &self.configuration,
            flavor_request,
        )
        .await
        .map_err(|error| ZenMlClientError::Api(format!("{:?}", error)))
    }

    /// Calls [`workspace_apis::flavors_api::delete_flavor_api_v1_flavors_flavor_id_delete`].
    pub async fn delete_flavor(&self, flavor_id: &str) -> ZenMLClientResult<serde_json::Value> {
        workspace_apis::flavors_api::delete_flavor_api_v1_flavors_flavor_id_delete(
            &self.configuration,
            flavor_id,
        )
        .await
        .map_err(|error| ZenMlClientError::Api(format!("{:?}", error)))
    }

    /// Calls [`workspace_apis::flavors_api::get_flavor_api_v1_flavors_flavor_id_get`].
    pub async fn get_flavor(
        &self,
        flavor_id: &str,
        options: workspace_apis::flavors_api::GetFlavorOptions,
    ) -> ZenMLClientResult<workspace_models::FlavorResponse> {
        workspace_apis::flavors_api::get_flavor_api_v1_flavors_flavor_id_get(
            &self.configuration,
            flavor_id,
            options,
        )
        .await
        .map_err(|error| ZenMlClientError::Api(format!("{:?}", error)))
    }

    /// Calls [`workspace_apis::flavors_api::list_flavors_api_v1_flavors_get`].
    pub async fn list_flavors(
        &self,
        options: workspace_apis::flavors_api::ListFlavorsOptions,
    ) -> ZenMLClientResult<workspace_models::PageFlavorResponse> {
        workspace_apis::flavors_api::list_flavors_api_v1_flavors_get(&self.configuration, options)
            .await
            .map_err(|error| ZenMlClientError::Api(format!("{:?}", error)))
    }

    /// Calls [`workspace_apis::flavors_api::sync_flavors_api_v1_flavors_sync_patch`].
    pub async fn sync_flavors(&self) -> ZenMLClientResult<serde_json::Value> {
        workspace_apis::flavors_api::sync_flavors_api_v1_flavors_sync_patch(&self.configuration)
            .await
            .map_err(|error| ZenMlClientError::Api(format!("{:?}", error)))
    }

    /// Calls [`workspace_apis::flavors_api::update_flavor_api_v1_flavors_flavor_id_put`].
    pub async fn update_flavor(
        &self,
        flavor_id: &str,
        flavor_update: workspace_models::FlavorUpdate,
    ) -> ZenMLClientResult<workspace_models::FlavorResponse> {
        workspace_apis::flavors_api::update_flavor_api_v1_flavors_flavor_id_put(
            &self.configuration,
            flavor_id,
            flavor_update,
        )
        .await
        .map_err(|error| ZenMlClientError::Api(format!("{:?}", error)))
    }

    /// Calls [`workspace_apis::hook_invocations_api::create_hook_invocation_api_v1_hook_invocations_post`].
    pub async fn create_hook_invocation(
        &self,
        hook_invocation_request: workspace_models::HookInvocationRequest,
    ) -> ZenMLClientResult<workspace_models::HookInvocationResponse> {
        workspace_apis::hook_invocations_api::create_hook_invocation_api_v1_hook_invocations_post(
            &self.configuration,
            hook_invocation_request,
        )
        .await
        .map_err(|error| ZenMlClientError::Api(format!("{:?}", error)))
    }

    /// Calls [`workspace_apis::hook_invocations_api::delete_hook_invocation_api_v1_hook_invocations_hook_invocation_id_delete`].
    pub async fn delete_hook_invocation(
        &self,
        hook_invocation_id: &str,
    ) -> ZenMLClientResult<serde_json::Value> {
        workspace_apis::hook_invocations_api::delete_hook_invocation_api_v1_hook_invocations_hook_invocation_id_delete(&self.configuration, hook_invocation_id)
            .await
            .map_err(|error| ZenMlClientError::Api(format!("{:?}", error)))
    }

    /// Calls [`workspace_apis::hook_invocations_api::get_hook_invocation_api_v1_hook_invocations_hook_invocation_id_get`].
    pub async fn get_hook_invocation(
        &self,
        hook_invocation_id: &str,
        options: workspace_apis::hook_invocations_api::GetHookInvocationOptions,
    ) -> ZenMLClientResult<workspace_models::HookInvocationResponse> {
        workspace_apis::hook_invocations_api::get_hook_invocation_api_v1_hook_invocations_hook_invocation_id_get(&self.configuration, hook_invocation_id, options)
            .await
            .map_err(|error| ZenMlClientError::Api(format!("{:?}", error)))
    }

    /// Calls [`workspace_apis::hook_invocations_api::list_hook_invocations_api_v1_hook_invocations_get`].
    pub async fn list_hook_invocations(
        &self,
        options: workspace_apis::hook_invocations_api::ListHookInvocationsOptions,
    ) -> ZenMLClientResult<workspace_models::PageHookInvocationResponse> {
        workspace_apis::hook_invocations_api::list_hook_invocations_api_v1_hook_invocations_get(
            &self.configuration,
            options,
        )
        .await
        .map_err(|error| ZenMlClientError::Api(format!("{:?}", error)))
    }

    /// Calls [`workspace_apis::logs_api::create_logs_api_v1_logs_post`].
    pub async fn create_logs(
        &self,
        logs_request: workspace_models::LogsRequest,
    ) -> ZenMLClientResult<workspace_models::LogsResponse> {
        workspace_apis::logs_api::create_logs_api_v1_logs_post(&self.configuration, logs_request)
            .await
            .map_err(|error| ZenMlClientError::Api(format!("{:?}", error)))
    }

    /// Calls [`workspace_apis::logs_api::get_logs_api_v1_logs_logs_id_get`].
    pub async fn get_logs(
        &self,
        logs_id: &str,
        options: workspace_apis::logs_api::GetLogsOptions,
    ) -> ZenMLClientResult<workspace_models::LogsResponse> {
        workspace_apis::logs_api::get_logs_api_v1_logs_logs_id_get(
            &self.configuration,
            logs_id,
            options,
        )
        .await
        .map_err(|error| ZenMlClientError::Api(format!("{:?}", error)))
    }

    /// Calls [`workspace_apis::logs_api::update_logs_api_v1_logs_logs_id_put`].
    pub async fn update_logs(
        &self,
        logs_id: &str,
        logs_update: workspace_models::LogsUpdate,
    ) -> ZenMLClientResult<workspace_models::LogsResponse> {
        workspace_apis::logs_api::update_logs_api_v1_logs_logs_id_put(
            &self.configuration,
            logs_id,
            logs_update,
        )
        .await
        .map_err(|error| ZenMlClientError::Api(format!("{:?}", error)))
    }

    /// Calls [`workspace_apis::model_version_artifacts_api::create_model_version_artifact_link_api_v1_model_version_artifacts_post`].
    pub async fn create_model_version_artifact_link(
        &self,
        model_version_artifact_request: workspace_models::ModelVersionArtifactRequest,
    ) -> ZenMLClientResult<workspace_models::ModelVersionArtifactResponse> {
        workspace_apis::model_version_artifacts_api::create_model_version_artifact_link_api_v1_model_version_artifacts_post(&self.configuration, model_version_artifact_request)
            .await
            .map_err(|error| ZenMlClientError::Api(format!("{:?}", error)))
    }

    /// Calls [`workspace_apis::model_version_artifacts_api::list_model_version_artifact_links_api_v1_model_version_artifacts_get`].
    pub async fn list_model_version_artifact_links(
        &self,
        options: workspace_apis::model_version_artifacts_api::ListModelVersionArtifactLinksOptions,
    ) -> ZenMLClientResult<workspace_models::PageModelVersionArtifactResponse> {
        workspace_apis::model_version_artifacts_api::list_model_version_artifact_links_api_v1_model_version_artifacts_get(&self.configuration, options)
            .await
            .map_err(|error| ZenMlClientError::Api(format!("{:?}", error)))
    }

    /// Calls [`workspace_apis::model_version_pipeline_runs_api::create_model_version_pipeline_run_link_api_v1_model_version_pipeline_runs_post`].
    pub async fn create_model_version_pipeline_run_link(
        &self,
        model_version_pipeline_run_request: workspace_models::ModelVersionPipelineRunRequest,
    ) -> ZenMLClientResult<workspace_models::ModelVersionPipelineRunResponse> {
        workspace_apis::model_version_pipeline_runs_api::create_model_version_pipeline_run_link_api_v1_model_version_pipeline_runs_post(&self.configuration, model_version_pipeline_run_request)
            .await
            .map_err(|error| ZenMlClientError::Api(format!("{:?}", error)))
    }

    /// Calls [`workspace_apis::model_version_pipeline_runs_api::list_model_version_pipeline_run_links_api_v1_model_version_pipeline_runs_get`].
    pub async fn list_model_version_pipeline_run_links(
        &self,
        options: workspace_apis::model_version_pipeline_runs_api::ListModelVersionPipelineRunLinksOptions,
    ) -> ZenMLClientResult<workspace_models::PageModelVersionPipelineRunResponse> {
        workspace_apis::model_version_pipeline_runs_api::list_model_version_pipeline_run_links_api_v1_model_version_pipeline_runs_get(&self.configuration, options)
            .await
            .map_err(|error| ZenMlClientError::Api(format!("{:?}", error)))
    }

    /// Calls [`workspace_apis::model_versions_api::create_model_version_api_v1_model_versions_post`].
    pub async fn create_model_version(
        &self,
        model_version_request: workspace_models::ModelVersionRequest,
        options: workspace_apis::model_versions_api::CreateModelVersionOptions,
    ) -> ZenMLClientResult<workspace_models::ModelVersionResponse> {
        workspace_apis::model_versions_api::create_model_version_api_v1_model_versions_post(
            &self.configuration,
            model_version_request,
            options,
        )
        .await
        .map_err(|error| ZenMlClientError::Api(format!("{:?}", error)))
    }

    /// Calls [`workspace_apis::model_versions_api::delete_all_model_version_artifact_links_api_v1_model_versions_model_version_id_artifacts_delete`].
    pub async fn delete_all_model_version_artifact_links(
        &self,
        model_version_id: &str,
        options: workspace_apis::model_versions_api::DeleteAllModelVersionArtifactLinksOptions,
    ) -> ZenMLClientResult<serde_json::Value> {
        workspace_apis::model_versions_api::delete_all_model_version_artifact_links_api_v1_model_versions_model_version_id_artifacts_delete(&self.configuration, model_version_id, options)
            .await
            .map_err(|error| ZenMlClientError::Api(format!("{:?}", error)))
    }

    /// Calls [`workspace_apis::model_versions_api::delete_model_version_api_v1_model_versions_model_version_id_delete`].
    pub async fn delete_model_version(
        &self,
        model_version_id: &str,
    ) -> ZenMLClientResult<serde_json::Value> {
        workspace_apis::model_versions_api::delete_model_version_api_v1_model_versions_model_version_id_delete(&self.configuration, model_version_id)
            .await
            .map_err(|error| ZenMlClientError::Api(format!("{:?}", error)))
    }

    /// Calls [`workspace_apis::model_versions_api::delete_model_version_artifact_link_api_v1_model_versions_model_version_id_artifacts_model_version_artifact_link_name_or_id_delete`].
    pub async fn delete_model_version_artifact_link(
        &self,
        model_version_id: &str,
        model_version_artifact_link_name_or_id: &str,
    ) -> ZenMLClientResult<serde_json::Value> {
        workspace_apis::model_versions_api::delete_model_version_artifact_link_api_v1_model_versions_model_version_id_artifacts_model_version_artifact_link_name_or_id_delete(&self.configuration, model_version_id, model_version_artifact_link_name_or_id)
            .await
            .map_err(|error| ZenMlClientError::Api(format!("{:?}", error)))
    }

    /// Calls [`workspace_apis::model_versions_api::delete_model_version_pipeline_run_link_api_v1_model_versions_model_version_id_runs_model_version_pipeline_run_link_name_or_id_delete`].
    pub async fn delete_model_version_pipeline_run_link(
        &self,
        model_version_id: &str,
        model_version_pipeline_run_link_name_or_id: &str,
    ) -> ZenMLClientResult<serde_json::Value> {
        workspace_apis::model_versions_api::delete_model_version_pipeline_run_link_api_v1_model_versions_model_version_id_runs_model_version_pipeline_run_link_name_or_id_delete(&self.configuration, model_version_id, model_version_pipeline_run_link_name_or_id)
            .await
            .map_err(|error| ZenMlClientError::Api(format!("{:?}", error)))
    }

    /// Calls [`workspace_apis::model_versions_api::get_model_version_api_v1_model_versions_model_version_id_get`].
    pub async fn get_model_version(
        &self,
        model_version_id: &str,
        options: workspace_apis::model_versions_api::GetModelVersionOptions,
    ) -> ZenMLClientResult<workspace_models::ModelVersionResponse> {
        workspace_apis::model_versions_api::get_model_version_api_v1_model_versions_model_version_id_get(&self.configuration, model_version_id, options)
            .await
            .map_err(|error| ZenMlClientError::Api(format!("{:?}", error)))
    }

    /// Calls [`workspace_apis::model_versions_api::list_model_versions_api_v1_model_versions_get`].
    pub async fn list_model_versions(
        &self,
        options: workspace_apis::model_versions_api::ListModelVersionsOptions,
    ) -> ZenMLClientResult<workspace_models::PageModelVersionResponse> {
        workspace_apis::model_versions_api::list_model_versions_api_v1_model_versions_get(
            &self.configuration,
            options,
        )
        .await
        .map_err(|error| ZenMlClientError::Api(format!("{:?}", error)))
    }

    /// Calls [`workspace_apis::model_versions_api::update_model_version_api_v1_model_versions_model_version_id_put`].
    pub async fn update_model_version(
        &self,
        model_version_id: &str,
        model_version_update: workspace_models::ModelVersionUpdate,
    ) -> ZenMLClientResult<workspace_models::ModelVersionResponse> {
        workspace_apis::model_versions_api::update_model_version_api_v1_model_versions_model_version_id_put(&self.configuration, model_version_id, model_version_update)
            .await
            .map_err(|error| ZenMlClientError::Api(format!("{:?}", error)))
    }

    /// Calls [`workspace_apis::models_api::create_model_api_v1_models_post`].
    pub async fn create_model(
        &self,
        model_request: workspace_models::ModelRequest,
        options: workspace_apis::models_api::CreateModelOptions,
    ) -> ZenMLClientResult<workspace_models::ModelResponse> {
        workspace_apis::models_api::create_model_api_v1_models_post(
            &self.configuration,
            model_request,
            options,
        )
        .await
        .map_err(|error| ZenMlClientError::Api(format!("{:?}", error)))
    }

    /// Calls [`workspace_apis::models_api::delete_model_api_v1_models_model_id_delete`].
    pub async fn delete_model(&self, model_id: &str) -> ZenMLClientResult<serde_json::Value> {
        workspace_apis::models_api::delete_model_api_v1_models_model_id_delete(
            &self.configuration,
            model_id,
        )
        .await
        .map_err(|error| ZenMlClientError::Api(format!("{:?}", error)))
    }

    /// Calls [`workspace_apis::models_api::get_model_api_v1_models_model_id_get`].
    pub async fn get_model(
        &self,
        model_id: &str,
        options: workspace_apis::models_api::GetModelOptions,
    ) -> ZenMLClientResult<workspace_models::ModelResponse> {
        workspace_apis::models_api::get_model_api_v1_models_model_id_get(
            &self.configuration,
            model_id,
            options,
        )
        .await
        .map_err(|error| ZenMlClientError::Api(format!("{:?}", error)))
    }

    /// Calls [`workspace_apis::models_api::list_models_api_v1_models_get`].
    pub async fn list_models(
        &self,
        options: workspace_apis::models_api::ListModelsOptions,
    ) -> ZenMLClientResult<workspace_models::PageModelResponse> {
        workspace_apis::models_api::list_models_api_v1_models_get(&self.configuration, options)
            .await
            .map_err(|error| ZenMlClientError::Api(format!("{:?}", error)))
    }

    /// Calls [`workspace_apis::models_api::update_model_api_v1_models_model_id_put`].
    pub async fn update_model(
        &self,
        model_id: &str,
        model_update: workspace_models::ModelUpdate,
    ) -> ZenMLClientResult<workspace_models::ModelResponse> {
        workspace_apis::models_api::update_model_api_v1_models_model_id_put(
            &self.configuration,
            model_id,
            model_update,
        )
        .await
        .map_err(|error| ZenMlClientError::Api(format!("{:?}", error)))
    }

    /// Calls [`workspace_apis::pipelines_api::create_pipeline_api_v1_pipelines_post`].
    pub async fn create_pipeline(
        &self,
        pipeline_request: workspace_models::PipelineRequest,
        options: workspace_apis::pipelines_api::CreatePipelineOptions,
    ) -> ZenMLClientResult<workspace_models::PipelineResponse> {
        workspace_apis::pipelines_api::create_pipeline_api_v1_pipelines_post(
            &self.configuration,
            pipeline_request,
            options,
        )
        .await
        .map_err(|error| ZenMlClientError::Api(format!("{:?}", error)))
    }

    /// Calls [`workspace_apis::pipelines_api::delete_pipeline_api_v1_pipelines_pipeline_id_delete`].
    pub async fn delete_pipeline(&self, pipeline_id: &str) -> ZenMLClientResult<serde_json::Value> {
        workspace_apis::pipelines_api::delete_pipeline_api_v1_pipelines_pipeline_id_delete(
            &self.configuration,
            pipeline_id,
        )
        .await
        .map_err(|error| ZenMlClientError::Api(format!("{:?}", error)))
    }

    /// Calls [`workspace_apis::pipelines_api::get_pipeline_api_v1_pipelines_pipeline_id_get`].
    pub async fn get_pipeline(
        &self,
        pipeline_id: &str,
        options: workspace_apis::pipelines_api::GetPipelineOptions,
    ) -> ZenMLClientResult<workspace_models::PipelineResponse> {
        workspace_apis::pipelines_api::get_pipeline_api_v1_pipelines_pipeline_id_get(
            &self.configuration,
            pipeline_id,
            options,
        )
        .await
        .map_err(|error| ZenMlClientError::Api(format!("{:?}", error)))
    }

    /// Calls [`workspace_apis::pipelines_api::list_pipelines_api_v1_pipelines_get`].
    pub async fn list_pipelines(
        &self,
        options: workspace_apis::pipelines_api::ListPipelinesOptions,
    ) -> ZenMLClientResult<workspace_models::PagePipelineResponse> {
        workspace_apis::pipelines_api::list_pipelines_api_v1_pipelines_get(
            &self.configuration,
            options,
        )
        .await
        .map_err(|error| ZenMlClientError::Api(format!("{:?}", error)))
    }

    /// Calls [`workspace_apis::pipelines_api::update_pipeline_api_v1_pipelines_pipeline_id_put`].
    pub async fn update_pipeline(
        &self,
        pipeline_id: &str,
        pipeline_update: workspace_models::PipelineUpdate,
    ) -> ZenMLClientResult<workspace_models::PipelineResponse> {
        workspace_apis::pipelines_api::update_pipeline_api_v1_pipelines_pipeline_id_put(
            &self.configuration,
            pipeline_id,
            pipeline_update,
        )
        .await
        .map_err(|error| ZenMlClientError::Api(format!("{:?}", error)))
    }

    /// Calls [`workspace_apis::projects_api::create_project_api_v1_projects_post`].
    pub async fn create_project(
        &self,
        project_request: workspace_models::ProjectRequest,
    ) -> ZenMLClientResult<workspace_models::ProjectResponse> {
        workspace_apis::projects_api::create_project_api_v1_projects_post(
            &self.configuration,
            project_request,
        )
        .await
        .map_err(|error| ZenMlClientError::Api(format!("{:?}", error)))
    }

    /// Calls [`workspace_apis::projects_api::delete_project_api_v1_projects_project_name_or_id_delete`].
    pub async fn delete_project(
        &self,
        project_name_or_id: &str,
    ) -> ZenMLClientResult<serde_json::Value> {
        workspace_apis::projects_api::delete_project_api_v1_projects_project_name_or_id_delete(
            &self.configuration,
            project_name_or_id,
        )
        .await
        .map_err(|error| ZenMlClientError::Api(format!("{:?}", error)))
    }

    /// Calls [`workspace_apis::projects_api::get_project_api_v1_projects_project_name_or_id_get`].
    pub async fn get_project(
        &self,
        project_name_or_id: &str,
        options: workspace_apis::projects_api::GetProjectOptions,
    ) -> ZenMLClientResult<workspace_models::ProjectResponse> {
        workspace_apis::projects_api::get_project_api_v1_projects_project_name_or_id_get(
            &self.configuration,
            project_name_or_id,
            options,
        )
        .await
        .map_err(|error| ZenMlClientError::Api(format!("{:?}", error)))
    }

    /// Calls [`workspace_apis::projects_api::get_project_statistics_api_v1_projects_project_name_or_id_statistics_get`].
    pub async fn get_project_statistics(
        &self,
        project_name_or_id: &str,
    ) -> ZenMLClientResult<workspace_models::ProjectStatistics> {
        workspace_apis::projects_api::get_project_statistics_api_v1_projects_project_name_or_id_statistics_get(&self.configuration, project_name_or_id)
            .await
            .map_err(|error| ZenMlClientError::Api(format!("{:?}", error)))
    }

    /// Calls [`workspace_apis::projects_api::list_projects_api_v1_projects_get`].
    pub async fn list_projects(
        &self,
        options: workspace_apis::projects_api::ListProjectsOptions,
    ) -> ZenMLClientResult<workspace_models::PageProjectResponse> {
        workspace_apis::projects_api::list_projects_api_v1_projects_get(
            &self.configuration,
            options,
        )
        .await
        .map_err(|error| ZenMlClientError::Api(format!("{:?}", error)))
    }

    /// Calls [`workspace_apis::projects_api::update_project_api_v1_projects_project_name_or_id_put`].
    pub async fn update_project(
        &self,
        project_name_or_id: &str,
        project_update: workspace_models::ProjectUpdate,
    ) -> ZenMLClientResult<workspace_models::ProjectResponse> {
        workspace_apis::projects_api::update_project_api_v1_projects_project_name_or_id_put(
            &self.configuration,
            project_name_or_id,
            project_update,
        )
        .await
        .map_err(|error| ZenMlClientError::Api(format!("{:?}", error)))
    }

    /// Calls [`workspace_apis::resource_pool_subject_policies_api::create_resource_pool_subject_policy_api_v1_resource_pool_subject_policies_post`].
    pub async fn create_resource_pool_subject_policy(
        &self,
        resource_pool_subject_policy_request: workspace_models::ResourcePoolSubjectPolicyRequest,
    ) -> ZenMLClientResult<workspace_models::ResourcePoolSubjectPolicyResponse> {
        workspace_apis::resource_pool_subject_policies_api::create_resource_pool_subject_policy_api_v1_resource_pool_subject_policies_post(&self.configuration, resource_pool_subject_policy_request)
            .await
            .map_err(|error| ZenMlClientError::Api(format!("{:?}", error)))
    }

    /// Calls [`workspace_apis::resource_pool_subject_policies_api::delete_resource_pool_subject_policy_api_v1_resource_pool_subject_policies_policy_id_delete`].
    pub async fn delete_resource_pool_subject_policy(
        &self,
        policy_id: &str,
    ) -> ZenMLClientResult<serde_json::Value> {
        workspace_apis::resource_pool_subject_policies_api::delete_resource_pool_subject_policy_api_v1_resource_pool_subject_policies_policy_id_delete(&self.configuration, policy_id)
            .await
            .map_err(|error| ZenMlClientError::Api(format!("{:?}", error)))
    }

    /// Calls [`workspace_apis::resource_pool_subject_policies_api::get_resource_pool_subject_policy_api_v1_resource_pool_subject_policies_policy_id_get`].
    pub async fn get_resource_pool_subject_policy(
        &self,
        policy_id: &str,
        options: workspace_apis::resource_pool_subject_policies_api::GetResourcePoolSubjectPolicyOptions,
    ) -> ZenMLClientResult<workspace_models::ResourcePoolSubjectPolicyResponse> {
        workspace_apis::resource_pool_subject_policies_api::get_resource_pool_subject_policy_api_v1_resource_pool_subject_policies_policy_id_get(&self.configuration, policy_id, options)
            .await
            .map_err(|error| ZenMlClientError::Api(format!("{:?}", error)))
    }

    /// Calls [`workspace_apis::resource_pool_subject_policies_api::list_resource_pool_subject_policies_api_v1_resource_pool_subject_policies_get`].
    pub async fn list_resource_pool_subject_policies(
        &self,
        options: workspace_apis::resource_pool_subject_policies_api::ListResourcePoolSubjectPoliciesOptions,
    ) -> ZenMLClientResult<workspace_models::PageResourcePoolSubjectPolicyResponse> {
        workspace_apis::resource_pool_subject_policies_api::list_resource_pool_subject_policies_api_v1_resource_pool_subject_policies_get(&self.configuration, options)
            .await
            .map_err(|error| ZenMlClientError::Api(format!("{:?}", error)))
    }

    /// Calls [`workspace_apis::resource_pool_subject_policies_api::update_resource_pool_subject_policy_api_v1_resource_pool_subject_policies_policy_id_put`].
    pub async fn update_resource_pool_subject_policy(
        &self,
        policy_id: &str,
        resource_pool_subject_policy_update: workspace_models::ResourcePoolSubjectPolicyUpdate,
    ) -> ZenMLClientResult<workspace_models::ResourcePoolSubjectPolicyResponse> {
        workspace_apis::resource_pool_subject_policies_api::update_resource_pool_subject_policy_api_v1_resource_pool_subject_policies_policy_id_put(&self.configuration, policy_id, resource_pool_subject_policy_update)
            .await
            .map_err(|error| ZenMlClientError::Api(format!("{:?}", error)))
    }

    /// Calls [`workspace_apis::resource_pools_api::create_resource_pool_api_v1_resource_pools_post`].
    pub async fn create_resource_pool(
        &self,
        resource_pool_request: workspace_models::ResourcePoolRequest,
    ) -> ZenMLClientResult<workspace_models::ResourcePoolResponse> {
        workspace_apis::resource_pools_api::create_resource_pool_api_v1_resource_pools_post(
            &self.configuration,
            resource_pool_request,
        )
        .await
        .map_err(|error| ZenMlClientError::Api(format!("{:?}", error)))
    }

    /// Calls [`workspace_apis::resource_pools_api::delete_resource_pool_api_v1_resource_pools_resource_pool_id_delete`].
    pub async fn delete_resource_pool(
        &self,
        resource_pool_id: &str,
    ) -> ZenMLClientResult<serde_json::Value> {
        workspace_apis::resource_pools_api::delete_resource_pool_api_v1_resource_pools_resource_pool_id_delete(&self.configuration, resource_pool_id)
            .await
            .map_err(|error| ZenMlClientError::Api(format!("{:?}", error)))
    }

    /// Calls [`workspace_apis::resource_pools_api::get_resource_pool_api_v1_resource_pools_resource_pool_id_get`].
    pub async fn get_resource_pool(
        &self,
        resource_pool_id: &str,
        options: workspace_apis::resource_pools_api::GetResourcePoolOptions,
    ) -> ZenMLClientResult<workspace_models::ResourcePoolResponse> {
        workspace_apis::resource_pools_api::get_resource_pool_api_v1_resource_pools_resource_pool_id_get(&self.configuration, resource_pool_id, options)
            .await
            .map_err(|error| ZenMlClientError::Api(format!("{:?}", error)))
    }

    /// Calls [`workspace_apis::resource_pools_api::list_resource_pools_api_v1_resource_pools_get`].
    pub async fn list_resource_pools(
        &self,
        options: workspace_apis::resource_pools_api::ListResourcePoolsOptions,
    ) -> ZenMLClientResult<workspace_models::PageResourcePoolResponse> {
        workspace_apis::resource_pools_api::list_resource_pools_api_v1_resource_pools_get(
            &self.configuration,
            options,
        )
        .await
        .map_err(|error| ZenMlClientError::Api(format!("{:?}", error)))
    }

    /// Calls [`workspace_apis::resource_pools_api::update_resource_pool_api_v1_resource_pools_resource_pool_id_put`].
    pub async fn update_resource_pool(
        &self,
        resource_pool_id: &str,
        resource_pool_update: workspace_models::ResourcePoolUpdate,
    ) -> ZenMLClientResult<workspace_models::ResourcePoolResponse> {
        workspace_apis::resource_pools_api::update_resource_pool_api_v1_resource_pools_resource_pool_id_put(&self.configuration, resource_pool_id, resource_pool_update)
            .await
            .map_err(|error| ZenMlClientError::Api(format!("{:?}", error)))
    }

    /// Calls [`workspace_apis::resource_requests_api::delete_resource_request_api_v1_resource_requests_resource_request_id_delete`].
    pub async fn delete_resource_request(
        &self,
        resource_request_id: &str,
    ) -> ZenMLClientResult<serde_json::Value> {
        workspace_apis::resource_requests_api::delete_resource_request_api_v1_resource_requests_resource_request_id_delete(&self.configuration, resource_request_id)
            .await
            .map_err(|error| ZenMlClientError::Api(format!("{:?}", error)))
    }

    /// Calls [`workspace_apis::resource_requests_api::get_resource_request_api_v1_resource_requests_resource_request_id_get`].
    pub async fn get_resource_request(
        &self,
        resource_request_id: &str,
        options: workspace_apis::resource_requests_api::GetResourceRequestOptions,
    ) -> ZenMLClientResult<workspace_models::ResourceRequestResponse> {
        workspace_apis::resource_requests_api::get_resource_request_api_v1_resource_requests_resource_request_id_get(&self.configuration, resource_request_id, options)
            .await
            .map_err(|error| ZenMlClientError::Api(format!("{:?}", error)))
    }

    /// Calls [`workspace_apis::resource_requests_api::list_resource_requests_api_v1_resource_requests_get`].
    pub async fn list_resource_requests(
        &self,
        options: workspace_apis::resource_requests_api::ListResourceRequestsOptions,
    ) -> ZenMLClientResult<workspace_models::PageResourceRequestResponse> {
        workspace_apis::resource_requests_api::list_resource_requests_api_v1_resource_requests_get(
            &self.configuration,
            options,
        )
        .await
        .map_err(|error| ZenMlClientError::Api(format!("{:?}", error)))
    }

    /// Calls [`workspace_apis::run_metadata_api::create_run_metadata_api_v1_run_metadata_post`].
    pub async fn create_run_metadata(
        &self,
        run_metadata_request: workspace_models::RunMetadataRequest,
        options: workspace_apis::run_metadata_api::CreateRunMetadataOptions,
    ) -> ZenMLClientResult<serde_json::Value> {
        workspace_apis::run_metadata_api::create_run_metadata_api_v1_run_metadata_post(
            &self.configuration,
            run_metadata_request,
            options,
        )
        .await
        .map_err(|error| ZenMlClientError::Api(format!("{:?}", error)))
    }

    /// Calls [`workspace_apis::run_wait_conditions_api::create_run_wait_condition_api_v1_run_wait_conditions_post`].
    pub async fn create_run_wait_condition(
        &self,
        run_wait_condition_request: workspace_models::RunWaitConditionRequest,
    ) -> ZenMLClientResult<workspace_models::RunWaitConditionResponse> {
        workspace_apis::run_wait_conditions_api::create_run_wait_condition_api_v1_run_wait_conditions_post(&self.configuration, run_wait_condition_request)
            .await
            .map_err(|error| ZenMlClientError::Api(format!("{:?}", error)))
    }

    /// Calls [`workspace_apis::run_wait_conditions_api::get_run_wait_condition_api_v1_run_wait_conditions_run_wait_condition_id_get`].
    pub async fn get_run_wait_condition(
        &self,
        run_wait_condition_id: &str,
        options: workspace_apis::run_wait_conditions_api::GetRunWaitConditionOptions,
    ) -> ZenMLClientResult<workspace_models::RunWaitConditionResponse> {
        workspace_apis::run_wait_conditions_api::get_run_wait_condition_api_v1_run_wait_conditions_run_wait_condition_id_get(&self.configuration, run_wait_condition_id, options)
            .await
            .map_err(|error| ZenMlClientError::Api(format!("{:?}", error)))
    }

    /// Calls [`workspace_apis::run_wait_conditions_api::list_wait_conditions_api_v1_run_wait_conditions_get`].
    pub async fn list_wait_conditions(
        &self,
        options: workspace_apis::run_wait_conditions_api::ListWaitConditionsOptions,
    ) -> ZenMLClientResult<workspace_models::PageRunWaitConditionResponse> {
        workspace_apis::run_wait_conditions_api::list_wait_conditions_api_v1_run_wait_conditions_get(&self.configuration, options)
            .await
            .map_err(|error| ZenMlClientError::Api(format!("{:?}", error)))
    }

    /// Calls [`workspace_apis::run_wait_conditions_api::resolve_run_wait_condition_api_v1_run_wait_conditions_run_wait_condition_id_resolve_put`].
    pub async fn resolve_run_wait_condition(
        &self,
        run_wait_condition_id: &str,
        run_wait_condition_resolve_request: workspace_models::RunWaitConditionResolveRequest,
    ) -> ZenMLClientResult<workspace_models::RunWaitConditionResponse> {
        workspace_apis::run_wait_conditions_api::resolve_run_wait_condition_api_v1_run_wait_conditions_run_wait_condition_id_resolve_put(&self.configuration, run_wait_condition_id, run_wait_condition_resolve_request)
            .await
            .map_err(|error| ZenMlClientError::Api(format!("{:?}", error)))
    }

    /// Calls [`workspace_apis::run_wait_conditions_api::update_run_wait_condition_lease_api_v1_run_wait_conditions_run_wait_condition_id_put`].
    pub async fn update_run_wait_condition_lease(
        &self,
        run_wait_condition_id: &str,
        run_wait_condition_lease_update: workspace_models::RunWaitConditionLeaseUpdate,
    ) -> ZenMLClientResult<workspace_models::RunWaitConditionStatus> {
        workspace_apis::run_wait_conditions_api::update_run_wait_condition_lease_api_v1_run_wait_conditions_run_wait_condition_id_put(&self.configuration, run_wait_condition_id, run_wait_condition_lease_update)
            .await
            .map_err(|error| ZenMlClientError::Api(format!("{:?}", error)))
    }

    /// Calls [`workspace_apis::runs_api::delete_run_api_v1_runs_run_id_delete`].
    pub async fn delete_run(&self, run_id: &str) -> ZenMLClientResult<serde_json::Value> {
        workspace_apis::runs_api::delete_run_api_v1_runs_run_id_delete(&self.configuration, run_id)
            .await
            .map_err(|error| ZenMlClientError::Api(format!("{:?}", error)))
    }

    /// Calls [`workspace_apis::runs_api::disable_run_heartbeat_api_v1_runs_run_id_disable_heartbeat_put`].
    pub async fn disable_run_heartbeat(
        &self,
        run_id: &str,
    ) -> ZenMLClientResult<serde_json::Value> {
        workspace_apis::runs_api::disable_run_heartbeat_api_v1_runs_run_id_disable_heartbeat_put(
            &self.configuration,
            run_id,
        )
        .await
        .map_err(|error| ZenMlClientError::Api(format!("{:?}", error)))
    }

    /// Calls [`workspace_apis::runs_api::get_or_create_pipeline_run_api_v1_runs_post`].
    pub async fn get_or_create_pipeline_run(
        &self,
        pipeline_run_request: workspace_models::PipelineRunRequest,
        options: workspace_apis::runs_api::GetOrCreatePipelineRunOptions,
    ) -> ZenMLClientResult<Vec<serde_json::Value>> {
        workspace_apis::runs_api::get_or_create_pipeline_run_api_v1_runs_post(
            &self.configuration,
            pipeline_run_request,
            options,
        )
        .await
        .map_err(|error| ZenMlClientError::Api(format!("{:?}", error)))
    }

    /// Calls [`workspace_apis::runs_api::get_pipeline_configuration_api_v1_runs_run_id_pipeline_configuration_get`].
    pub async fn get_pipeline_configuration(
        &self,
        run_id: &str,
    ) -> ZenMLClientResult<std::collections::HashMap<String, serde_json::Value>> {
        workspace_apis::runs_api::get_pipeline_configuration_api_v1_runs_run_id_pipeline_configuration_get(&self.configuration, run_id)
            .await
            .map_err(|error| ZenMlClientError::Api(format!("{:?}", error)))
    }

    /// Calls [`workspace_apis::runs_api::get_run_api_v1_runs_run_id_get`].
    pub async fn get_run(
        &self,
        run_id: &str,
        options: workspace_apis::runs_api::GetRunOptions,
    ) -> ZenMLClientResult<workspace_models::PipelineRunResponse> {
        workspace_apis::runs_api::get_run_api_v1_runs_run_id_get(
            &self.configuration,
            run_id,
            options,
        )
        .await
        .map_err(|error| ZenMlClientError::Api(format!("{:?}", error)))
    }

    /// Calls [`workspace_apis::runs_api::get_run_dag_api_v1_runs_run_id_dag_get`].
    pub async fn get_run_dag(
        &self,
        run_id: &str,
        options: workspace_apis::runs_api::GetRunDagOptions,
    ) -> ZenMLClientResult<workspace_models::PipelineRunDag> {
        workspace_apis::runs_api::get_run_dag_api_v1_runs_run_id_dag_get(
            &self.configuration,
            run_id,
            options,
        )
        .await
        .map_err(|error| ZenMlClientError::Api(format!("{:?}", error)))
    }

    /// Calls [`workspace_apis::runs_api::get_run_statistics_api_v1_runs_statistics_post`].
    pub async fn get_run_statistics(
        &self,
        run_statistics_request: workspace_models::RunStatisticsRequest,
    ) -> ZenMLClientResult<workspace_models::RunStatisticsResponse> {
        workspace_apis::runs_api::get_run_statistics_api_v1_runs_statistics_post(
            &self.configuration,
            run_statistics_request,
        )
        .await
        .map_err(|error| ZenMlClientError::Api(format!("{:?}", error)))
    }

    /// Calls [`workspace_apis::runs_api::get_run_status_api_v1_runs_run_id_status_get`].
    pub async fn get_run_status(
        &self,
        run_id: &str,
    ) -> ZenMLClientResult<workspace_models::ExecutionStatus> {
        workspace_apis::runs_api::get_run_status_api_v1_runs_run_id_status_get(
            &self.configuration,
            run_id,
        )
        .await
        .map_err(|error| ZenMlClientError::Api(format!("{:?}", error)))
    }

    /// Calls [`workspace_apis::runs_api::get_run_steps_api_v1_runs_run_id_steps_get`].
    pub async fn get_run_steps(
        &self,
        run_id: &str,
        options: workspace_apis::runs_api::GetRunStepsOptions,
    ) -> ZenMLClientResult<workspace_models::PageStepRunResponse> {
        workspace_apis::runs_api::get_run_steps_api_v1_runs_run_id_steps_get(
            &self.configuration,
            run_id,
            options,
        )
        .await
        .map_err(|error| ZenMlClientError::Api(format!("{:?}", error)))
    }

    /// Calls [`workspace_apis::runs_api::list_runs_api_v1_runs_get`].
    pub async fn list_runs(
        &self,
        options: workspace_apis::runs_api::ListRunsOptions,
    ) -> ZenMLClientResult<workspace_models::PagePipelineRunResponse> {
        workspace_apis::runs_api::list_runs_api_v1_runs_get(&self.configuration, options)
            .await
            .map_err(|error| ZenMlClientError::Api(format!("{:?}", error)))
    }

    /// Calls [`workspace_apis::runs_api::publish_run_events_api_v1_runs_pipeline_run_id_events_post`].
    pub async fn publish_run_events(
        &self,
        pipeline_run_id: &str,
        stream_batch_request: workspace_models::StreamBatchRequest,
    ) -> ZenMLClientResult<workspace_models::StreamBatchResponse> {
        workspace_apis::runs_api::publish_run_events_api_v1_runs_pipeline_run_id_events_post(
            &self.configuration,
            pipeline_run_id,
            stream_batch_request,
        )
        .await
        .map_err(|error| ZenMlClientError::Api(format!("{:?}", error)))
    }

    /// Calls [`workspace_apis::runs_api::refresh_run_status_api_v1_runs_run_id_refresh_post`].
    pub async fn refresh_run_status(
        &self,
        run_id: &str,
        options: workspace_apis::runs_api::RefreshRunStatusOptions,
    ) -> ZenMLClientResult<serde_json::Value> {
        workspace_apis::runs_api::refresh_run_status_api_v1_runs_run_id_refresh_post(
            &self.configuration,
            run_id,
            options,
        )
        .await
        .map_err(|error| ZenMlClientError::Api(format!("{:?}", error)))
    }

    /// Calls [`workspace_apis::runs_api::replay_run_api_v1_runs_run_id_replay_post`].
    pub async fn replay_run(
        &self,
        run_id: &str,
        options: workspace_apis::runs_api::ReplayRunOptions,
    ) -> ZenMLClientResult<workspace_models::PipelineRunResponse> {
        workspace_apis::runs_api::replay_run_api_v1_runs_run_id_replay_post(
            &self.configuration,
            run_id,
            options,
        )
        .await
        .map_err(|error| ZenMlClientError::Api(format!("{:?}", error)))
    }

    /// Calls [`workspace_apis::runs_api::run_logs_api_v1_runs_run_id_logs_get`].
    pub async fn run_logs(
        &self,
        run_id: &str,
        options: workspace_apis::runs_api::RunLogsOptions,
    ) -> ZenMLClientResult<Vec<workspace_models::LogEntry>> {
        workspace_apis::runs_api::run_logs_api_v1_runs_run_id_logs_get(
            &self.configuration,
            run_id,
            options,
        )
        .await
        .map_err(|error| ZenMlClientError::Api(format!("{:?}", error)))
    }

    /// Calls [`workspace_apis::runs_api::stop_run_api_v1_runs_run_id_stop_post`].
    pub async fn stop_run(
        &self,
        run_id: &str,
        options: workspace_apis::runs_api::StopRunOptions,
    ) -> ZenMLClientResult<serde_json::Value> {
        workspace_apis::runs_api::stop_run_api_v1_runs_run_id_stop_post(
            &self.configuration,
            run_id,
            options,
        )
        .await
        .map_err(|error| ZenMlClientError::Api(format!("{:?}", error)))
    }

    /// Calls [`workspace_apis::runs_api::stream_run_events_api_v1_runs_pipeline_run_id_events_stream_get`].
    pub async fn stream_run_events(
        &self,
        pipeline_run_id: &str,
        options: workspace_apis::runs_api::StreamRunEventsOptions,
    ) -> ZenMLClientResult<serde_json::Value> {
        workspace_apis::runs_api::stream_run_events_api_v1_runs_pipeline_run_id_events_stream_get(
            &self.configuration,
            pipeline_run_id,
            options,
        )
        .await
        .map_err(|error| ZenMlClientError::Api(format!("{:?}", error)))
    }

    /// Calls [`workspace_apis::runs_api::update_run_api_v1_runs_run_id_put`].
    pub async fn update_run(
        &self,
        run_id: &str,
        pipeline_run_update: workspace_models::PipelineRunUpdate,
    ) -> ZenMLClientResult<workspace_models::PipelineRunResponse> {
        workspace_apis::runs_api::update_run_api_v1_runs_run_id_put(
            &self.configuration,
            run_id,
            pipeline_run_update,
        )
        .await
        .map_err(|error| ZenMlClientError::Api(format!("{:?}", error)))
    }

    /// Calls [`workspace_apis::schedules_api::create_schedule_api_v1_schedules_post`].
    pub async fn create_schedule(
        &self,
        schedule_request: workspace_models::ScheduleRequest,
        options: workspace_apis::schedules_api::CreateScheduleOptions,
    ) -> ZenMLClientResult<workspace_models::ScheduleResponse> {
        workspace_apis::schedules_api::create_schedule_api_v1_schedules_post(
            &self.configuration,
            schedule_request,
            options,
        )
        .await
        .map_err(|error| ZenMlClientError::Api(format!("{:?}", error)))
    }

    /// Calls [`workspace_apis::schedules_api::delete_schedule_api_v1_schedules_schedule_id_delete`].
    pub async fn delete_schedule(
        &self,
        schedule_id: &str,
        soft: bool,
    ) -> ZenMLClientResult<serde_json::Value> {
        workspace_apis::schedules_api::delete_schedule_api_v1_schedules_schedule_id_delete(
            &self.configuration,
            schedule_id,
            soft,
        )
        .await
        .map_err(|error| ZenMlClientError::Api(format!("{:?}", error)))
    }

    /// Calls [`workspace_apis::schedules_api::get_schedule_api_v1_schedules_schedule_id_get`].
    pub async fn get_schedule(
        &self,
        schedule_id: &str,
        options: workspace_apis::schedules_api::GetScheduleOptions,
    ) -> ZenMLClientResult<workspace_models::ScheduleResponse> {
        workspace_apis::schedules_api::get_schedule_api_v1_schedules_schedule_id_get(
            &self.configuration,
            schedule_id,
            options,
        )
        .await
        .map_err(|error| ZenMlClientError::Api(format!("{:?}", error)))
    }

    /// Calls [`workspace_apis::schedules_api::list_schedules_api_v1_schedules_get`].
    pub async fn list_schedules(
        &self,
        options: workspace_apis::schedules_api::ListSchedulesOptions,
    ) -> ZenMLClientResult<workspace_models::PageScheduleResponse> {
        workspace_apis::schedules_api::list_schedules_api_v1_schedules_get(
            &self.configuration,
            options,
        )
        .await
        .map_err(|error| ZenMlClientError::Api(format!("{:?}", error)))
    }

    /// Calls [`workspace_apis::schedules_api::update_schedule_api_v1_schedules_schedule_id_put`].
    pub async fn update_schedule(
        &self,
        schedule_id: &str,
        schedule_update: workspace_models::ScheduleUpdate,
    ) -> ZenMLClientResult<workspace_models::ScheduleResponse> {
        workspace_apis::schedules_api::update_schedule_api_v1_schedules_schedule_id_put(
            &self.configuration,
            schedule_id,
            schedule_update,
        )
        .await
        .map_err(|error| ZenMlClientError::Api(format!("{:?}", error)))
    }

    /// Calls [`workspace_apis::secrets_api::backup_secrets_api_v1_secrets_operations_backup_put`].
    pub async fn backup_secrets(
        &self,
        options: workspace_apis::secrets_api::BackupSecretsOptions,
    ) -> ZenMLClientResult<serde_json::Value> {
        workspace_apis::secrets_api::backup_secrets_api_v1_secrets_operations_backup_put(
            &self.configuration,
            options,
        )
        .await
        .map_err(|error| ZenMlClientError::Api(format!("{:?}", error)))
    }

    /// Calls [`workspace_apis::secrets_api::create_secret_api_v1_secrets_post`].
    pub async fn create_secret(
        &self,
        secret_request: workspace_models::SecretRequest,
        options: workspace_apis::secrets_api::CreateSecretOptions,
    ) -> ZenMLClientResult<workspace_models::SecretResponse> {
        workspace_apis::secrets_api::create_secret_api_v1_secrets_post(
            &self.configuration,
            secret_request,
            options,
        )
        .await
        .map_err(|error| ZenMlClientError::Api(format!("{:?}", error)))
    }

    /// Calls [`workspace_apis::secrets_api::delete_secret_api_v1_secrets_secret_id_delete`].
    pub async fn delete_secret(&self, secret_id: &str) -> ZenMLClientResult<serde_json::Value> {
        workspace_apis::secrets_api::delete_secret_api_v1_secrets_secret_id_delete(
            &self.configuration,
            secret_id,
        )
        .await
        .map_err(|error| ZenMlClientError::Api(format!("{:?}", error)))
    }

    /// Calls [`workspace_apis::secrets_api::get_secret_api_v1_secrets_secret_id_get`].
    pub async fn get_secret(
        &self,
        secret_id: &str,
        options: workspace_apis::secrets_api::GetSecretOptions,
    ) -> ZenMLClientResult<workspace_models::SecretResponse> {
        workspace_apis::secrets_api::get_secret_api_v1_secrets_secret_id_get(
            &self.configuration,
            secret_id,
            options,
        )
        .await
        .map_err(|error| ZenMlClientError::Api(format!("{:?}", error)))
    }

    /// Calls [`workspace_apis::secrets_api::list_secrets_api_v1_secrets_get`].
    pub async fn list_secrets(
        &self,
        options: workspace_apis::secrets_api::ListSecretsOptions,
    ) -> ZenMLClientResult<workspace_models::PageSecretResponse> {
        workspace_apis::secrets_api::list_secrets_api_v1_secrets_get(&self.configuration, options)
            .await
            .map_err(|error| ZenMlClientError::Api(format!("{:?}", error)))
    }

    /// Calls [`workspace_apis::secrets_api::restore_secrets_api_v1_secrets_operations_restore_put`].
    pub async fn restore_secrets(
        &self,
        options: workspace_apis::secrets_api::RestoreSecretsOptions,
    ) -> ZenMLClientResult<serde_json::Value> {
        workspace_apis::secrets_api::restore_secrets_api_v1_secrets_operations_restore_put(
            &self.configuration,
            options,
        )
        .await
        .map_err(|error| ZenMlClientError::Api(format!("{:?}", error)))
    }

    /// Calls [`workspace_apis::secrets_api::update_secret_api_v1_secrets_secret_id_put`].
    pub async fn update_secret(
        &self,
        secret_id: &str,
        secret_update: workspace_models::SecretUpdate,
        options: workspace_apis::secrets_api::UpdateSecretOptions,
    ) -> ZenMLClientResult<workspace_models::SecretResponse> {
        workspace_apis::secrets_api::update_secret_api_v1_secrets_secret_id_put(
            &self.configuration,
            secret_id,
            secret_update,
            options,
        )
        .await
        .map_err(|error| ZenMlClientError::Api(format!("{:?}", error)))
    }

    /// Calls [`workspace_apis::server_api::get_onboarding_state_api_v1_onboarding_state_get`].
    pub async fn get_onboarding_state(&self) -> ZenMLClientResult<Vec<String>> {
        workspace_apis::server_api::get_onboarding_state_api_v1_onboarding_state_get(
            &self.configuration,
        )
        .await
        .map_err(|error| ZenMlClientError::Api(format!("{:?}", error)))
    }

    /// Calls [`workspace_apis::server_api::get_server_statistics_api_v1_statistics_get`].
    pub async fn get_server_statistics(
        &self,
    ) -> ZenMLClientResult<workspace_models::ServerStatistics> {
        workspace_apis::server_api::get_server_statistics_api_v1_statistics_get(&self.configuration)
            .await
            .map_err(|error| ZenMlClientError::Api(format!("{:?}", error)))
    }

    /// Calls [`workspace_apis::server_api::server_info_api_v1_info_get`].
    pub async fn server_info(&self) -> ZenMLClientResult<workspace_models::ServerModel> {
        workspace_apis::server_api::server_info_api_v1_info_get(&self.configuration)
            .await
            .map_err(|error| ZenMlClientError::Api(format!("{:?}", error)))
    }

    /// Calls [`workspace_apis::server_api::server_load_info_api_v1_load_info_get`].
    pub async fn server_load_info(&self) -> ZenMLClientResult<workspace_models::ServerLoadInfo> {
        workspace_apis::server_api::server_load_info_api_v1_load_info_get(&self.configuration)
            .await
            .map_err(|error| ZenMlClientError::Api(format!("{:?}", error)))
    }

    /// Calls [`workspace_apis::server_api::version_api_v1_version_get`].
    pub async fn version(&self) -> ZenMLClientResult<String> {
        workspace_apis::server_api::version_api_v1_version_get(&self.configuration)
            .await
            .map_err(|error| ZenMlClientError::Api(format!("{:?}", error)))
    }

    /// Calls [`workspace_apis::service_connectors_api::create_service_connector_api_v1_service_connectors_post`].
    pub async fn create_service_connector(
        &self,
        service_connector_request: workspace_models::ServiceConnectorRequest,
        options: workspace_apis::service_connectors_api::CreateServiceConnectorOptions,
    ) -> ZenMLClientResult<workspace_models::ServiceConnectorResponse> {
        workspace_apis::service_connectors_api::create_service_connector_api_v1_service_connectors_post(&self.configuration, service_connector_request, options)
            .await
            .map_err(|error| ZenMlClientError::Api(format!("{:?}", error)))
    }

    /// Calls [`workspace_apis::service_connectors_api::delete_service_connector_api_v1_service_connectors_connector_id_delete`].
    pub async fn delete_service_connector(
        &self,
        connector_id: &str,
    ) -> ZenMLClientResult<serde_json::Value> {
        workspace_apis::service_connectors_api::delete_service_connector_api_v1_service_connectors_connector_id_delete(&self.configuration, connector_id)
            .await
            .map_err(|error| ZenMlClientError::Api(format!("{:?}", error)))
    }

    /// Calls [`workspace_apis::service_connectors_api::get_resources_based_on_service_connector_info_api_v1_service_connectors_full_stack_resources_post`].
    pub async fn get_resources_based_on_service_connector_info(
        &self,
        options: workspace_apis::service_connectors_api::GetResourcesBasedOnServiceConnectorInfoOptions,
    ) -> ZenMLClientResult<workspace_models::ServiceConnectorResourcesInfo> {
        workspace_apis::service_connectors_api::get_resources_based_on_service_connector_info_api_v1_service_connectors_full_stack_resources_post(&self.configuration, options)
            .await
            .map_err(|error| ZenMlClientError::Api(format!("{:?}", error)))
    }

    /// Calls [`workspace_apis::service_connectors_api::get_service_connector_api_v1_service_connectors_connector_id_get`].
    pub async fn get_service_connector(
        &self,
        connector_id: &str,
        options: workspace_apis::service_connectors_api::GetServiceConnectorOptions,
    ) -> ZenMLClientResult<workspace_models::ServiceConnectorResponse> {
        workspace_apis::service_connectors_api::get_service_connector_api_v1_service_connectors_connector_id_get(&self.configuration, connector_id, options)
            .await
            .map_err(|error| ZenMlClientError::Api(format!("{:?}", error)))
    }

    /// Calls [`workspace_apis::service_connectors_api::get_service_connector_client_api_v1_service_connectors_connector_id_client_get`].
    pub async fn get_service_connector_client(
        &self,
        connector_id: &str,
        options: workspace_apis::service_connectors_api::GetServiceConnectorClientOptions,
    ) -> ZenMLClientResult<workspace_models::ServiceConnectorResponse> {
        workspace_apis::service_connectors_api::get_service_connector_client_api_v1_service_connectors_connector_id_client_get(&self.configuration, connector_id, options)
            .await
            .map_err(|error| ZenMlClientError::Api(format!("{:?}", error)))
    }

    /// Calls [`workspace_apis::service_connectors_api::get_service_connector_type_api_v1_service_connector_types_connector_type_get`].
    pub async fn get_service_connector_type(
        &self,
        connector_type: &str,
    ) -> ZenMLClientResult<workspace_models::ServiceConnectorTypeModel> {
        workspace_apis::service_connectors_api::get_service_connector_type_api_v1_service_connector_types_connector_type_get(&self.configuration, connector_type)
            .await
            .map_err(|error| ZenMlClientError::Api(format!("{:?}", error)))
    }

    /// Calls [`workspace_apis::service_connectors_api::list_service_connector_resources_api_v1_service_connectors_resources_get`].
    pub async fn list_service_connector_resources(
        &self,
        options: workspace_apis::service_connectors_api::ListServiceConnectorResourcesOptions,
    ) -> ZenMLClientResult<Vec<workspace_models::ServiceConnectorResourcesModel>> {
        workspace_apis::service_connectors_api::list_service_connector_resources_api_v1_service_connectors_resources_get(&self.configuration, options)
            .await
            .map_err(|error| ZenMlClientError::Api(format!("{:?}", error)))
    }

    /// Calls [`workspace_apis::service_connectors_api::list_service_connector_types_api_v1_service_connector_types_get`].
    pub async fn list_service_connector_types(
        &self,
        options: workspace_apis::service_connectors_api::ListServiceConnectorTypesOptions,
    ) -> ZenMLClientResult<Vec<workspace_models::ServiceConnectorTypeModel>> {
        workspace_apis::service_connectors_api::list_service_connector_types_api_v1_service_connector_types_get(&self.configuration, options)
            .await
            .map_err(|error| ZenMlClientError::Api(format!("{:?}", error)))
    }

    /// Calls [`workspace_apis::service_connectors_api::list_service_connectors_api_v1_service_connectors_get`].
    pub async fn list_service_connectors(
        &self,
        options: workspace_apis::service_connectors_api::ListServiceConnectorsOptions,
    ) -> ZenMLClientResult<workspace_models::PageServiceConnectorResponse> {
        workspace_apis::service_connectors_api::list_service_connectors_api_v1_service_connectors_get(&self.configuration, options)
            .await
            .map_err(|error| ZenMlClientError::Api(format!("{:?}", error)))
    }

    /// Calls [`workspace_apis::service_connectors_api::update_service_connector_api_v1_service_connectors_connector_id_put`].
    pub async fn update_service_connector(
        &self,
        connector_id: &str,
        service_connector_update: workspace_models::ServiceConnectorUpdate,
    ) -> ZenMLClientResult<workspace_models::ServiceConnectorResponse> {
        workspace_apis::service_connectors_api::update_service_connector_api_v1_service_connectors_connector_id_put(&self.configuration, connector_id, service_connector_update)
            .await
            .map_err(|error| ZenMlClientError::Api(format!("{:?}", error)))
    }

    /// Calls [`workspace_apis::service_connectors_api::validate_and_verify_service_connector_api_v1_service_connectors_connector_id_verify_put`].
    pub async fn validate_and_verify_service_connector(
        &self,
        connector_id: &str,
        options: workspace_apis::service_connectors_api::ValidateAndVerifyServiceConnectorOptions,
    ) -> ZenMLClientResult<workspace_models::ServiceConnectorResourcesModel> {
        workspace_apis::service_connectors_api::validate_and_verify_service_connector_api_v1_service_connectors_connector_id_verify_put(&self.configuration, connector_id, options)
            .await
            .map_err(|error| ZenMlClientError::Api(format!("{:?}", error)))
    }

    /// Calls [`workspace_apis::service_connectors_api::validate_and_verify_service_connector_config_api_v1_service_connectors_verify_post`].
    pub async fn validate_and_verify_service_connector_config(
        &self,
        service_connector_request: workspace_models::ServiceConnectorRequest,
        options: workspace_apis::service_connectors_api::ValidateAndVerifyServiceConnectorConfigOptions,
    ) -> ZenMLClientResult<workspace_models::ServiceConnectorResourcesModel> {
        workspace_apis::service_connectors_api::validate_and_verify_service_connector_config_api_v1_service_connectors_verify_post(&self.configuration, service_connector_request, options)
            .await
            .map_err(|error| ZenMlClientError::Api(format!("{:?}", error)))
    }

    /// Calls [`workspace_apis::services_api::create_service_api_v1_services_post`].
    pub async fn create_service(
        &self,
        service_request: workspace_models::ServiceRequest,
        options: workspace_apis::services_api::CreateServiceOptions,
    ) -> ZenMLClientResult<workspace_models::ServiceResponse> {
        workspace_apis::services_api::create_service_api_v1_services_post(
            &self.configuration,
            service_request,
            options,
        )
        .await
        .map_err(|error| ZenMlClientError::Api(format!("{:?}", error)))
    }

    /// Calls [`workspace_apis::services_api::delete_service_api_v1_services_service_id_delete`].
    pub async fn delete_service(&self, service_id: &str) -> ZenMLClientResult<serde_json::Value> {
        workspace_apis::services_api::delete_service_api_v1_services_service_id_delete(
            &self.configuration,
            service_id,
        )
        .await
        .map_err(|error| ZenMlClientError::Api(format!("{:?}", error)))
    }

    /// Calls [`workspace_apis::services_api::get_service_api_v1_services_service_id_get`].
    pub async fn get_service(
        &self,
        service_id: &str,
        options: workspace_apis::services_api::GetServiceOptions,
    ) -> ZenMLClientResult<workspace_models::ServiceResponse> {
        workspace_apis::services_api::get_service_api_v1_services_service_id_get(
            &self.configuration,
            service_id,
            options,
        )
        .await
        .map_err(|error| ZenMlClientError::Api(format!("{:?}", error)))
    }

    /// Calls [`workspace_apis::services_api::list_services_api_v1_services_get`].
    pub async fn list_services(
        &self,
        options: workspace_apis::services_api::ListServicesOptions,
    ) -> ZenMLClientResult<workspace_models::PageServiceResponse> {
        workspace_apis::services_api::list_services_api_v1_services_get(
            &self.configuration,
            options,
        )
        .await
        .map_err(|error| ZenMlClientError::Api(format!("{:?}", error)))
    }

    /// Calls [`workspace_apis::services_api::update_service_api_v1_services_service_id_put`].
    pub async fn update_service(
        &self,
        service_id: &str,
        service_update: workspace_models::ServiceUpdate,
    ) -> ZenMLClientResult<workspace_models::ServiceResponse> {
        workspace_apis::services_api::update_service_api_v1_services_service_id_put(
            &self.configuration,
            service_id,
            service_update,
        )
        .await
        .map_err(|error| ZenMlClientError::Api(format!("{:?}", error)))
    }

    /// Calls [`workspace_apis::snapshots_api::create_pipeline_snapshot_api_v1_pipeline_snapshots_post`].
    pub async fn create_pipeline_snapshot(
        &self,
        pipeline_snapshot_request: workspace_models::PipelineSnapshotRequest,
        options: workspace_apis::snapshots_api::CreatePipelineSnapshotOptions,
    ) -> ZenMLClientResult<workspace_models::PipelineSnapshotResponse> {
        workspace_apis::snapshots_api::create_pipeline_snapshot_api_v1_pipeline_snapshots_post(
            &self.configuration,
            pipeline_snapshot_request,
            options,
        )
        .await
        .map_err(|error| ZenMlClientError::Api(format!("{:?}", error)))
    }

    /// Calls [`workspace_apis::snapshots_api::create_snapshot_run_api_v1_pipeline_snapshots_snapshot_id_runs_post`].
    pub async fn create_snapshot_run(
        &self,
        snapshot_id: &str,
        pipeline_snapshot_run_request: workspace_models::PipelineSnapshotRunRequest,
    ) -> ZenMLClientResult<workspace_models::PipelineRunResponse> {
        workspace_apis::snapshots_api::create_snapshot_run_api_v1_pipeline_snapshots_snapshot_id_runs_post(&self.configuration, snapshot_id, pipeline_snapshot_run_request)
            .await
            .map_err(|error| ZenMlClientError::Api(format!("{:?}", error)))
    }

    /// Calls [`workspace_apis::snapshots_api::delete_pipeline_snapshot_api_v1_pipeline_snapshots_snapshot_id_delete`].
    pub async fn delete_pipeline_snapshot(
        &self,
        snapshot_id: &str,
    ) -> ZenMLClientResult<serde_json::Value> {
        workspace_apis::snapshots_api::delete_pipeline_snapshot_api_v1_pipeline_snapshots_snapshot_id_delete(&self.configuration, snapshot_id)
            .await
            .map_err(|error| ZenMlClientError::Api(format!("{:?}", error)))
    }

    /// Calls [`workspace_apis::snapshots_api::download_snapshot_code_api_v1_pipeline_snapshots_snapshot_id_code_get`].
    pub async fn download_snapshot_code(
        &self,
        snapshot_id: &str,
        token: &str,
    ) -> ZenMLClientResult<serde_json::Value> {
        workspace_apis::snapshots_api::download_snapshot_code_api_v1_pipeline_snapshots_snapshot_id_code_get(&self.configuration, snapshot_id, token)
            .await
            .map_err(|error| ZenMlClientError::Api(format!("{:?}", error)))
    }

    /// Calls [`workspace_apis::snapshots_api::get_pipeline_snapshot_api_v1_pipeline_snapshots_snapshot_id_get`].
    pub async fn get_pipeline_snapshot(
        &self,
        snapshot_id: &str,
        options: workspace_apis::snapshots_api::GetPipelineSnapshotOptions,
    ) -> ZenMLClientResult<workspace_models::PipelineSnapshotResponse> {
        workspace_apis::snapshots_api::get_pipeline_snapshot_api_v1_pipeline_snapshots_snapshot_id_get(&self.configuration, snapshot_id, options)
            .await
            .map_err(|error| ZenMlClientError::Api(format!("{:?}", error)))
    }

    /// Calls [`workspace_apis::snapshots_api::get_snapshot_code_download_token_api_v1_pipeline_snapshots_snapshot_id_download_token_get`].
    pub async fn get_snapshot_code_download_token(
        &self,
        snapshot_id: &str,
    ) -> ZenMLClientResult<String> {
        workspace_apis::snapshots_api::get_snapshot_code_download_token_api_v1_pipeline_snapshots_snapshot_id_download_token_get(&self.configuration, snapshot_id)
            .await
            .map_err(|error| ZenMlClientError::Api(format!("{:?}", error)))
    }

    /// Calls [`workspace_apis::snapshots_api::list_pipeline_snapshots_api_v1_pipeline_snapshots_get`].
    pub async fn list_pipeline_snapshots(
        &self,
        options: workspace_apis::snapshots_api::ListPipelineSnapshotsOptions,
    ) -> ZenMLClientResult<workspace_models::PagePipelineSnapshotResponse> {
        workspace_apis::snapshots_api::list_pipeline_snapshots_api_v1_pipeline_snapshots_get(
            &self.configuration,
            options,
        )
        .await
        .map_err(|error| ZenMlClientError::Api(format!("{:?}", error)))
    }

    /// Calls [`workspace_apis::snapshots_api::update_pipeline_snapshot_api_v1_pipeline_snapshots_snapshot_id_put`].
    pub async fn update_pipeline_snapshot(
        &self,
        snapshot_id: &str,
        pipeline_snapshot_update: workspace_models::PipelineSnapshotUpdate,
    ) -> ZenMLClientResult<serde_json::Value> {
        workspace_apis::snapshots_api::update_pipeline_snapshot_api_v1_pipeline_snapshots_snapshot_id_put(&self.configuration, snapshot_id, pipeline_snapshot_update)
            .await
            .map_err(|error| ZenMlClientError::Api(format!("{:?}", error)))
    }

    /// Calls [`workspace_apis::stack_components_api::create_stack_component_api_v1_components_post`].
    pub async fn create_stack_component(
        &self,
        component_request: workspace_models::ComponentRequest,
        options: workspace_apis::stack_components_api::CreateStackComponentOptions,
    ) -> ZenMLClientResult<workspace_models::ComponentResponse> {
        workspace_apis::stack_components_api::create_stack_component_api_v1_components_post(
            &self.configuration,
            component_request,
            options,
        )
        .await
        .map_err(|error| ZenMlClientError::Api(format!("{:?}", error)))
    }

    /// Calls [`workspace_apis::stack_components_api::deregister_stack_component_api_v1_components_component_id_delete`].
    pub async fn deregister_stack_component(
        &self,
        component_id: &str,
    ) -> ZenMLClientResult<serde_json::Value> {
        workspace_apis::stack_components_api::deregister_stack_component_api_v1_components_component_id_delete(&self.configuration, component_id)
            .await
            .map_err(|error| ZenMlClientError::Api(format!("{:?}", error)))
    }

    /// Calls [`workspace_apis::stack_components_api::get_stack_component_api_v1_components_component_id_get`].
    pub async fn get_stack_component(
        &self,
        component_id: &str,
        options: workspace_apis::stack_components_api::GetStackComponentOptions,
    ) -> ZenMLClientResult<workspace_models::ComponentResponse> {
        workspace_apis::stack_components_api::get_stack_component_api_v1_components_component_id_get(&self.configuration, component_id, options)
            .await
            .map_err(|error| ZenMlClientError::Api(format!("{:?}", error)))
    }

    /// Calls [`workspace_apis::stack_components_api::get_stack_component_types_api_v1_component_types_get`].
    pub async fn get_stack_component_types(&self) -> ZenMLClientResult<Vec<String>> {
        workspace_apis::stack_components_api::get_stack_component_types_api_v1_component_types_get(
            &self.configuration,
        )
        .await
        .map_err(|error| ZenMlClientError::Api(format!("{:?}", error)))
    }

    /// Calls [`workspace_apis::stack_components_api::list_stack_components_api_v1_components_get`].
    pub async fn list_stack_components(
        &self,
        options: workspace_apis::stack_components_api::ListStackComponentsOptions,
    ) -> ZenMLClientResult<workspace_models::PageComponentResponse> {
        workspace_apis::stack_components_api::list_stack_components_api_v1_components_get(
            &self.configuration,
            options,
        )
        .await
        .map_err(|error| ZenMlClientError::Api(format!("{:?}", error)))
    }

    /// Calls [`workspace_apis::stack_components_api::update_stack_component_api_v1_components_component_id_put`].
    pub async fn update_stack_component(
        &self,
        component_id: &str,
        component_update: workspace_models::ComponentUpdate,
    ) -> ZenMLClientResult<workspace_models::ComponentResponse> {
        workspace_apis::stack_components_api::update_stack_component_api_v1_components_component_id_put(&self.configuration, component_id, component_update)
            .await
            .map_err(|error| ZenMlClientError::Api(format!("{:?}", error)))
    }

    /// Calls [`workspace_apis::stacks_api::create_stack_api_v1_stacks_post`].
    pub async fn create_stack(
        &self,
        stack_request: workspace_models::StackRequest,
        options: workspace_apis::stacks_api::CreateStackOptions,
    ) -> ZenMLClientResult<workspace_models::StackResponse> {
        workspace_apis::stacks_api::create_stack_api_v1_stacks_post(
            &self.configuration,
            stack_request,
            options,
        )
        .await
        .map_err(|error| ZenMlClientError::Api(format!("{:?}", error)))
    }

    /// Calls [`workspace_apis::stacks_api::delete_stack_api_v1_stacks_stack_id_delete`].
    pub async fn delete_stack(&self, stack_id: &str) -> ZenMLClientResult<serde_json::Value> {
        workspace_apis::stacks_api::delete_stack_api_v1_stacks_stack_id_delete(
            &self.configuration,
            stack_id,
        )
        .await
        .map_err(|error| ZenMlClientError::Api(format!("{:?}", error)))
    }

    /// Calls [`workspace_apis::stacks_api::get_deployed_stack_api_v1_stack_deployment_stack_get`].
    pub async fn get_deployed_stack(
        &self,
        provider: workspace_models::StackDeploymentProvider,
        stack_name: &str,
        options: workspace_apis::stacks_api::GetDeployedStackOptions,
    ) -> ZenMLClientResult<workspace_models::DeployedStack> {
        workspace_apis::stacks_api::get_deployed_stack_api_v1_stack_deployment_stack_get(
            &self.configuration,
            provider,
            stack_name,
            options,
        )
        .await
        .map_err(|error| ZenMlClientError::Api(format!("{:?}", error)))
    }

    /// Calls [`workspace_apis::stacks_api::get_stack_api_v1_stacks_stack_id_get`].
    pub async fn get_stack(
        &self,
        stack_id: &str,
        options: workspace_apis::stacks_api::GetStackOptions,
    ) -> ZenMLClientResult<workspace_models::StackResponse> {
        workspace_apis::stacks_api::get_stack_api_v1_stacks_stack_id_get(
            &self.configuration,
            stack_id,
            options,
        )
        .await
        .map_err(|error| ZenMlClientError::Api(format!("{:?}", error)))
    }

    /// Calls [`workspace_apis::stacks_api::get_stack_deployment_config_api_v1_stack_deployment_config_get`].
    pub async fn get_stack_deployment_config(
        &self,
        provider: workspace_models::StackDeploymentProvider,
        stack_name: &str,
        options: workspace_apis::stacks_api::GetStackDeploymentConfigOptions,
    ) -> ZenMLClientResult<workspace_models::StackDeploymentConfig> {
        workspace_apis::stacks_api::get_stack_deployment_config_api_v1_stack_deployment_config_get(
            &self.configuration,
            provider,
            stack_name,
            options,
        )
        .await
        .map_err(|error| ZenMlClientError::Api(format!("{:?}", error)))
    }

    /// Calls [`workspace_apis::stacks_api::get_stack_deployment_info_api_v1_stack_deployment_info_get`].
    pub async fn get_stack_deployment_info(
        &self,
        provider: workspace_models::StackDeploymentProvider,
    ) -> ZenMLClientResult<workspace_models::StackDeploymentInfo> {
        workspace_apis::stacks_api::get_stack_deployment_info_api_v1_stack_deployment_info_get(
            &self.configuration,
            provider,
        )
        .await
        .map_err(|error| ZenMlClientError::Api(format!("{:?}", error)))
    }

    /// Calls [`workspace_apis::stacks_api::list_stacks_api_v1_stacks_get`].
    pub async fn list_stacks(
        &self,
        options: workspace_apis::stacks_api::ListStacksOptions,
    ) -> ZenMLClientResult<workspace_models::PageStackResponse> {
        workspace_apis::stacks_api::list_stacks_api_v1_stacks_get(&self.configuration, options)
            .await
            .map_err(|error| ZenMlClientError::Api(format!("{:?}", error)))
    }

    /// Calls [`workspace_apis::stacks_api::update_stack_api_v1_stacks_stack_id_put`].
    pub async fn update_stack(
        &self,
        stack_id: &str,
        stack_update: workspace_models::StackUpdate,
    ) -> ZenMLClientResult<workspace_models::StackResponse> {
        workspace_apis::stacks_api::update_stack_api_v1_stacks_stack_id_put(
            &self.configuration,
            stack_id,
            stack_update,
        )
        .await
        .map_err(|error| ZenMlClientError::Api(format!("{:?}", error)))
    }

    /// Calls [`workspace_apis::steps_api::create_run_step_api_v1_steps_post`].
    pub async fn create_run_step(
        &self,
        step_run_request: workspace_models::StepRunRequest,
    ) -> ZenMLClientResult<workspace_models::StepRunResponse> {
        workspace_apis::steps_api::create_run_step_api_v1_steps_post(
            &self.configuration,
            step_run_request,
        )
        .await
        .map_err(|error| ZenMlClientError::Api(format!("{:?}", error)))
    }

    /// Calls [`workspace_apis::steps_api::get_step_api_v1_steps_step_id_get`].
    pub async fn get_step(
        &self,
        step_id: &str,
        options: workspace_apis::steps_api::GetStepOptions,
    ) -> ZenMLClientResult<workspace_models::StepRunResponse> {
        workspace_apis::steps_api::get_step_api_v1_steps_step_id_get(
            &self.configuration,
            step_id,
            options,
        )
        .await
        .map_err(|error| ZenMlClientError::Api(format!("{:?}", error)))
    }

    /// Calls [`workspace_apis::steps_api::get_step_configuration_api_v1_steps_step_id_step_configuration_get`].
    pub async fn get_step_configuration(
        &self,
        step_id: &str,
    ) -> ZenMLClientResult<std::collections::HashMap<String, serde_json::Value>> {
        workspace_apis::steps_api::get_step_configuration_api_v1_steps_step_id_step_configuration_get(&self.configuration, step_id)
            .await
            .map_err(|error| ZenMlClientError::Api(format!("{:?}", error)))
    }

    /// Calls [`workspace_apis::steps_api::get_step_logs_api_v1_steps_step_id_logs_get`].
    pub async fn get_step_logs(
        &self,
        step_id: &str,
        options: workspace_apis::steps_api::GetStepLogsOptions,
    ) -> ZenMLClientResult<Vec<workspace_models::LogEntry>> {
        workspace_apis::steps_api::get_step_logs_api_v1_steps_step_id_logs_get(
            &self.configuration,
            step_id,
            options,
        )
        .await
        .map_err(|error| ZenMlClientError::Api(format!("{:?}", error)))
    }

    /// Calls [`workspace_apis::steps_api::get_step_status_api_v1_steps_step_id_status_get`].
    pub async fn get_step_status(
        &self,
        step_id: &str,
    ) -> ZenMLClientResult<workspace_models::ExecutionStatus> {
        workspace_apis::steps_api::get_step_status_api_v1_steps_step_id_status_get(
            &self.configuration,
            step_id,
        )
        .await
        .map_err(|error| ZenMlClientError::Api(format!("{:?}", error)))
    }

    /// Calls [`workspace_apis::steps_api::list_run_steps_api_v1_steps_get`].
    pub async fn list_run_steps(
        &self,
        options: workspace_apis::steps_api::ListRunStepsOptions,
    ) -> ZenMLClientResult<workspace_models::PageStepRunResponse> {
        workspace_apis::steps_api::list_run_steps_api_v1_steps_get(&self.configuration, options)
            .await
            .map_err(|error| ZenMlClientError::Api(format!("{:?}", error)))
    }

    /// Calls [`workspace_apis::steps_api::update_heartbeat_api_v1_steps_step_run_id_heartbeat_put`].
    pub async fn update_heartbeat(
        &self,
        step_run_id: &str,
    ) -> ZenMLClientResult<workspace_models::StepHeartbeatResponse> {
        workspace_apis::steps_api::update_heartbeat_api_v1_steps_step_run_id_heartbeat_put(
            &self.configuration,
            step_run_id,
        )
        .await
        .map_err(|error| ZenMlClientError::Api(format!("{:?}", error)))
    }

    /// Calls [`workspace_apis::steps_api::update_step_api_v1_steps_step_id_put`].
    pub async fn update_step(
        &self,
        step_id: &str,
        step_run_update: workspace_models::StepRunUpdate,
    ) -> ZenMLClientResult<workspace_models::StepRunResponse> {
        workspace_apis::steps_api::update_step_api_v1_steps_step_id_put(
            &self.configuration,
            step_id,
            step_run_update,
        )
        .await
        .map_err(|error| ZenMlClientError::Api(format!("{:?}", error)))
    }

    /// Calls [`workspace_apis::tag_resources_api::batch_create_tag_resource_api_v1_tag_resources_batch_post`].
    pub async fn batch_create_tag_resource(
        &self,
        tag_resource_request: Vec<workspace_models::TagResourceRequest>,
    ) -> ZenMLClientResult<Vec<workspace_models::TagResourceResponse>> {
        workspace_apis::tag_resources_api::batch_create_tag_resource_api_v1_tag_resources_batch_post(&self.configuration, tag_resource_request)
            .await
            .map_err(|error| ZenMlClientError::Api(format!("{:?}", error)))
    }

    /// Calls [`workspace_apis::tag_resources_api::batch_delete_tag_resource_api_v1_tag_resources_batch_delete`].
    pub async fn batch_delete_tag_resource(
        &self,
        tag_resource_request: Vec<workspace_models::TagResourceRequest>,
    ) -> ZenMLClientResult<serde_json::Value> {
        workspace_apis::tag_resources_api::batch_delete_tag_resource_api_v1_tag_resources_batch_delete(&self.configuration, tag_resource_request)
            .await
            .map_err(|error| ZenMlClientError::Api(format!("{:?}", error)))
    }

    /// Calls [`workspace_apis::tag_resources_api::create_tag_resource_api_v1_tag_resources_post`].
    pub async fn create_tag_resource(
        &self,
        tag_resource_request: workspace_models::TagResourceRequest,
    ) -> ZenMLClientResult<workspace_models::TagResourceResponse> {
        workspace_apis::tag_resources_api::create_tag_resource_api_v1_tag_resources_post(
            &self.configuration,
            tag_resource_request,
        )
        .await
        .map_err(|error| ZenMlClientError::Api(format!("{:?}", error)))
    }

    /// Calls [`workspace_apis::tag_resources_api::delete_tag_resource_api_v1_tag_resources_delete`].
    pub async fn delete_tag_resource(
        &self,
        tag_resource_request: workspace_models::TagResourceRequest,
    ) -> ZenMLClientResult<serde_json::Value> {
        workspace_apis::tag_resources_api::delete_tag_resource_api_v1_tag_resources_delete(
            &self.configuration,
            tag_resource_request,
        )
        .await
        .map_err(|error| ZenMlClientError::Api(format!("{:?}", error)))
    }

    /// Calls [`workspace_apis::tags_api::create_tag_api_v1_tags_post`].
    pub async fn create_tag(
        &self,
        tag_request: workspace_models::TagRequest,
    ) -> ZenMLClientResult<workspace_models::TagResponse> {
        workspace_apis::tags_api::create_tag_api_v1_tags_post(&self.configuration, tag_request)
            .await
            .map_err(|error| ZenMlClientError::Api(format!("{:?}", error)))
    }

    /// Calls [`workspace_apis::tags_api::delete_tag_api_v1_tags_tag_id_delete`].
    pub async fn delete_tag(&self, tag_id: &str) -> ZenMLClientResult<serde_json::Value> {
        workspace_apis::tags_api::delete_tag_api_v1_tags_tag_id_delete(&self.configuration, tag_id)
            .await
            .map_err(|error| ZenMlClientError::Api(format!("{:?}", error)))
    }

    /// Calls [`workspace_apis::tags_api::get_tag_api_v1_tags_tag_id_get`].
    pub async fn get_tag(
        &self,
        tag_id: &str,
        options: workspace_apis::tags_api::GetTagOptions,
    ) -> ZenMLClientResult<workspace_models::TagResponse> {
        workspace_apis::tags_api::get_tag_api_v1_tags_tag_id_get(
            &self.configuration,
            tag_id,
            options,
        )
        .await
        .map_err(|error| ZenMlClientError::Api(format!("{:?}", error)))
    }

    /// Calls [`workspace_apis::tags_api::list_tags_api_v1_tags_get`].
    pub async fn list_tags(
        &self,
        options: workspace_apis::tags_api::ListTagsOptions,
    ) -> ZenMLClientResult<workspace_models::PageTagResponse> {
        workspace_apis::tags_api::list_tags_api_v1_tags_get(&self.configuration, options)
            .await
            .map_err(|error| ZenMlClientError::Api(format!("{:?}", error)))
    }

    /// Calls [`workspace_apis::tags_api::update_tag_api_v1_tags_tag_id_put`].
    pub async fn update_tag(
        &self,
        tag_id: &str,
        tag_update: workspace_models::TagUpdate,
    ) -> ZenMLClientResult<workspace_models::TagResponse> {
        workspace_apis::tags_api::update_tag_api_v1_tags_tag_id_put(
            &self.configuration,
            tag_id,
            tag_update,
        )
        .await
        .map_err(|error| ZenMlClientError::Api(format!("{:?}", error)))
    }

    /// Calls [`workspace_apis::triggers_api::attach_trigger_to_snapshot_api_v1_triggers_trigger_id_pipeline_snapshots_snapshot_id_put`].
    pub async fn attach_trigger_to_snapshot(
        &self,
        trigger_id: &str,
        snapshot_id: &str,
        options: workspace_apis::triggers_api::AttachTriggerToSnapshotOptions,
    ) -> ZenMLClientResult<serde_json::Value> {
        workspace_apis::triggers_api::attach_trigger_to_snapshot_api_v1_triggers_trigger_id_pipeline_snapshots_snapshot_id_put(&self.configuration, trigger_id, snapshot_id, options)
            .await
            .map_err(|error| ZenMlClientError::Api(format!("{:?}", error)))
    }

    /// Calls [`workspace_apis::triggers_api::clear_trigger_dispatch_error_api_v1_triggers_trigger_id_dispatch_state_delete`].
    pub async fn clear_trigger_dispatch_error(
        &self,
        trigger_id: &str,
        options: workspace_apis::triggers_api::ClearTriggerDispatchErrorOptions,
    ) -> ZenMLClientResult<serde_json::Value> {
        workspace_apis::triggers_api::clear_trigger_dispatch_error_api_v1_triggers_trigger_id_dispatch_state_delete(&self.configuration, trigger_id, options)
            .await
            .map_err(|error| ZenMlClientError::Api(format!("{:?}", error)))
    }

    /// Calls [`workspace_apis::triggers_api::create_trigger_api_v1_triggers_post`].
    pub async fn create_trigger(
        &self,
        trigger: workspace_models::Trigger,
    ) -> ZenMLClientResult<workspace_models::ResponseCreateTriggerApiV1TriggersPost> {
        workspace_apis::triggers_api::create_trigger_api_v1_triggers_post(
            &self.configuration,
            trigger,
        )
        .await
        .map_err(|error| ZenMlClientError::Api(format!("{:?}", error)))
    }

    /// Calls [`workspace_apis::triggers_api::delete_trigger_api_v1_triggers_trigger_id_delete`].
    pub async fn delete_trigger(
        &self,
        trigger_id: &str,
        options: workspace_apis::triggers_api::DeleteTriggerOptions,
    ) -> ZenMLClientResult<serde_json::Value> {
        workspace_apis::triggers_api::delete_trigger_api_v1_triggers_trigger_id_delete(
            &self.configuration,
            trigger_id,
            options,
        )
        .await
        .map_err(|error| ZenMlClientError::Api(format!("{:?}", error)))
    }

    /// Calls [`workspace_apis::triggers_api::detach_trigger_from_snapshot_api_v1_triggers_trigger_id_pipeline_snapshots_snapshot_id_delete`].
    pub async fn detach_trigger_from_snapshot(
        &self,
        trigger_id: &str,
        snapshot_id: &str,
    ) -> ZenMLClientResult<serde_json::Value> {
        workspace_apis::triggers_api::detach_trigger_from_snapshot_api_v1_triggers_trigger_id_pipeline_snapshots_snapshot_id_delete(&self.configuration, trigger_id, snapshot_id)
            .await
            .map_err(|error| ZenMlClientError::Api(format!("{:?}", error)))
    }

    /// Calls [`workspace_apis::triggers_api::get_trigger_api_v1_triggers_trigger_id_get`].
    pub async fn get_trigger(
        &self,
        trigger_id: &str,
        options: workspace_apis::triggers_api::GetTriggerOptions,
    ) -> ZenMLClientResult<workspace_models::ResponseGetTriggerApiV1TriggersTriggerIdGet> {
        workspace_apis::triggers_api::get_trigger_api_v1_triggers_trigger_id_get(
            &self.configuration,
            trigger_id,
            options,
        )
        .await
        .map_err(|error| ZenMlClientError::Api(format!("{:?}", error)))
    }

    /// Calls [`workspace_apis::triggers_api::list_supported_events_api_v1_supported_events_get`].
    pub async fn list_supported_events(
        &self,
        source_type: workspace_models::ZenmlEnumsSourceType,
    ) -> ZenMLClientResult<
        Vec<
            std::collections::HashMap<
                String,
                workspace_models::ListServiceConnectorsApiV1ServiceConnectorsGetRequestValue,
            >,
        >,
    > {
        workspace_apis::triggers_api::list_supported_events_api_v1_supported_events_get(
            &self.configuration,
            source_type,
        )
        .await
        .map_err(|error| ZenMlClientError::Api(format!("{:?}", error)))
    }

    /// Calls [`workspace_apis::triggers_api::list_triggers_api_v1_triggers_get`].
    pub async fn list_triggers(
        &self,
        options: workspace_apis::triggers_api::ListTriggersOptions,
    ) -> ZenMLClientResult<
        workspace_models::PageUnionScheduleTriggerResponsePlatformEventTriggerResponse,
    > {
        workspace_apis::triggers_api::list_triggers_api_v1_triggers_get(
            &self.configuration,
            options,
        )
        .await
        .map_err(|error| ZenMlClientError::Api(format!("{:?}", error)))
    }

    /// Calls [`workspace_apis::triggers_api::update_trigger_api_v1_triggers_trigger_id_put`].
    pub async fn update_trigger(
        &self,
        trigger_id: &str,
        trigger_update: workspace_models::TriggerUpdate,
    ) -> ZenMLClientResult<workspace_models::ResponseUpdateTriggerApiV1TriggersTriggerIdPut> {
        workspace_apis::triggers_api::update_trigger_api_v1_triggers_trigger_id_put(
            &self.configuration,
            trigger_id,
            trigger_update,
        )
        .await
        .map_err(|error| ZenMlClientError::Api(format!("{:?}", error)))
    }

    /// Calls [`workspace_apis::users_api::get_current_user_api_v1_current_user_get`].
    pub async fn get_current_user(&self) -> ZenMLClientResult<workspace_models::UserResponse> {
        workspace_apis::users_api::get_current_user_api_v1_current_user_get(&self.configuration)
            .await
            .map_err(|error| ZenMlClientError::Api(format!("{:?}", error)))
    }

    /// Calls [`workspace_apis::users_api::get_user_api_v1_users_user_name_or_id_get`].
    pub async fn get_user(
        &self,
        user_name_or_id: &str,
        options: workspace_apis::users_api::GetUserOptions,
    ) -> ZenMLClientResult<workspace_models::UserResponse> {
        workspace_apis::users_api::get_user_api_v1_users_user_name_or_id_get(
            &self.configuration,
            user_name_or_id,
            options,
        )
        .await
        .map_err(|error| ZenMlClientError::Api(format!("{:?}", error)))
    }

    /// Calls [`workspace_apis::users_api::list_users_api_v1_users_get`].
    pub async fn list_users(
        &self,
        options: workspace_apis::users_api::ListUsersOptions,
    ) -> ZenMLClientResult<workspace_models::PageUserResponse> {
        workspace_apis::users_api::list_users_api_v1_users_get(&self.configuration, options)
            .await
            .map_err(|error| ZenMlClientError::Api(format!("{:?}", error)))
    }

    /// Calls [`workspace_apis::users_api::update_user_api_v1_users_user_name_or_id_put`].
    pub async fn update_user(
        &self,
        user_name_or_id: &str,
        user_update: workspace_models::UserUpdate,
    ) -> ZenMLClientResult<workspace_models::UserResponse> {
        workspace_apis::users_api::update_user_api_v1_users_user_name_or_id_put(
            &self.configuration,
            user_name_or_id,
            user_update,
        )
        .await
        .map_err(|error| ZenMlClientError::Api(format!("{:?}", error)))
    }

    /// Calls [`workspace_apis::users_api::update_user_resource_membership_api_v1_users_resource_membership_post`].
    pub async fn update_user_resource_membership(
        &self,
        resource_type: &str,
        resource_id: &str,
        request_body: Vec<String>,
        options: workspace_apis::users_api::UpdateUserResourceMembershipOptions,
    ) -> ZenMLClientResult<serde_json::Value> {
        workspace_apis::users_api::update_user_resource_membership_api_v1_users_resource_membership_post(&self.configuration, resource_type, resource_id, request_body, options)
            .await
            .map_err(|error| ZenMlClientError::Api(format!("{:?}", error)))
    }
}

#[derive(Debug, Clone)]
pub struct ZenMLAdminClient {
    pub configuration: AdminConfiguration,
}

impl ZenMLAdminClient {
    pub fn new(configuration: AdminConfiguration) -> Self {
        Self { configuration }
    }

    /// Client for a server at `base_path` with a bearer token already
    /// in hand.
    pub fn from_url_and_token(base_path: String, bearer_access_token: String) -> Self {
        let mut configuration = AdminConfiguration::new();
        configuration.base_path = base_path;
        configuration.user_agent = Some("ZenML Pro Rust Client".to_string());
        configuration.bearer_access_token = Some(bearer_access_token);
        Self { configuration }
    }

    /// Calls [`admin_apis::auth_api::api_token_auth_api_token_get`].
    pub async fn api_token_auth_api_token_get(&self) -> ZenMLClientResult<String> {
        admin_apis::auth_api::api_token_auth_api_token_get(&self.configuration)
            .await
            .map_err(|error| ZenMlClientError::Api(format!("{:?}", error)))
    }

    /// Calls [`admin_apis::auth_api::connections_auth_connections_get`].
    pub async fn connections_auth_connections_get(
        &self,
    ) -> ZenMLClientResult<Vec<admin_models::Auth0Connection>> {
        admin_apis::auth_api::connections_auth_connections_get(&self.configuration)
            .await
            .map_err(|error| ZenMlClientError::Api(format!("{:?}", error)))
    }

    /// Calls [`admin_apis::auth_api::delete_authorized_device_devices_device_id_delete`].
    pub async fn delete_authorized_device_devices_device_id_delete(
        &self,
        device_id: &str,
    ) -> ZenMLClientResult<serde_json::Value> {
        admin_apis::auth_api::delete_authorized_device_devices_device_id_delete(
            &self.configuration,
            device_id,
        )
        .await
        .map_err(|error| ZenMlClientError::Api(format!("{:?}", error)))
    }

    /// Calls [`admin_apis::auth_api::device_authorization_auth_device_authorization_post`].
    pub async fn device_authorization_auth_device_authorization_post(
        &self,
        client_id: &str,
        options: admin_apis::auth_api::DeviceAuthorizationAuthDeviceAuthorizationPostOptions,
    ) -> ZenMLClientResult<admin_models::OAuthDeviceAuthorizationResponse> {
        admin_apis::auth_api::device_authorization_auth_device_authorization_post(
            &self.configuration,
            client_id,
            options,
        )
        .await
        .map_err(|error| ZenMlClientError::Api(format!("{:?}", error)))
    }

    /// Calls [`admin_apis::auth_api::get_authorization_device_devices_device_id_or_user_code_get`].
    pub async fn get_authorization_device_devices_device_id_or_user_code_get(
        &self,
        device_id_or_user_code: &str,
    ) -> ZenMLClientResult<admin_models::OAuthDeviceRead> {
        admin_apis::auth_api::get_authorization_device_devices_device_id_or_user_code_get(
            &self.configuration,
            device_id_or_user_code,
        )
        .await
        .map_err(|error| ZenMlClientError::Api(format!("{:?}", error)))
    }

    /// Calls [`admin_apis::auth_api::list_authorized_devices_devices_get`].
    pub async fn list_authorized_devices_devices_get(
        &self,
        options: admin_apis::auth_api::ListAuthorizedDevicesDevicesGetOptions,
    ) -> ZenMLClientResult<Vec<admin_models::OAuthDeviceRead>> {
        admin_apis::auth_api::list_authorized_devices_devices_get(&self.configuration, options)
            .await
            .map_err(|error| ZenMlClientError::Api(format!("{:?}", error)))
    }

    /// Calls [`admin_apis::auth_api::oauth_login_auth_login_post`].
    pub async fn oauth_login_auth_login_post(
        &self,
        options: admin_apis::auth_api::OauthLoginAuthLoginPostOptions,
    ) -> ZenMLClientResult<admin_models::OAuth2LoginResponse> {
        admin_apis::auth_api::oauth_login_auth_login_post(&self.configuration, options)
            .await
            .map_err(|error| ZenMlClientError::Api(format!("{:?}", error)))
    }

    /// Calls [`admin_apis::auth_api::oauth_logout_auth_logout_post`].
    pub async fn oauth_logout_auth_logout_post(
        &self,
    ) -> ZenMLClientResult<admin_models::OAuth2LogoutResponse> {
        admin_apis::auth_api::oauth_logout_auth_logout_post(&self.configuration)
            .await
            .map_err(|error| ZenMlClientError::Api(format!("{:?}", error)))
    }

    /// Calls [`admin_apis::auth_api::oauth_openid_authorize_auth_authorize_get`].
    pub async fn oauth_openid_authorize_auth_authorize_get(
        &self,
        options: admin_apis::auth_api::OauthOpenidAuthorizeAuthAuthorizeGetOptions,
    ) -> ZenMLClientResult<admin_models::OAuth2AuthorizeResponse> {
        admin_apis::auth_api::oauth_openid_authorize_auth_authorize_get(
            &self.configuration,
            options,
        )
        .await
        .map_err(|error| ZenMlClientError::Api(format!("{:?}", error)))
    }

    /// Calls [`admin_apis::auth_api::oauth_openid_callback_auth_callback_get`].
    pub async fn oauth_openid_callback_auth_callback_get(
        &self,
        options: admin_apis::auth_api::OauthOpenidCallbackAuthCallbackGetOptions,
    ) -> ZenMLClientResult<admin_models::OAuth2LoginResponse> {
        admin_apis::auth_api::oauth_openid_callback_auth_callback_get(&self.configuration, options)
            .await
            .map_err(|error| ZenMlClientError::Api(format!("{:?}", error)))
    }

    /// Calls [`admin_apis::auth_api::update_authorized_device_devices_device_id_put`].
    pub async fn update_authorized_device_devices_device_id_put(
        &self,
        device_id: &str,
        o_auth_device_update: admin_models::OAuthDeviceUpdate,
    ) -> ZenMLClientResult<admin_models::OAuthDeviceRead> {
        admin_apis::auth_api::update_authorized_device_devices_device_id_put(
            &self.configuration,
            device_id,
            o_auth_device_update,
        )
        .await
        .map_err(|error| ZenMlClientError::Api(format!("{:?}", error)))
    }

    /// Calls [`admin_apis::auth_api::verify_authorized_device_devices_verify_put`].
    pub async fn verify_authorized_device_devices_verify_put(
        &self,
        o_auth_device_verification_request: admin_models::OAuthDeviceVerificationRequest,
    ) -> ZenMLClientResult<admin_models::OAuthDeviceRead> {
        admin_apis::auth_api::verify_authorized_device_devices_verify_put(
            &self.configuration,
            o_auth_device_verification_request,
        )
        .await
        .map_err(|error| ZenMlClientError::Api(format!("{:?}", error)))
    }

    /// Calls [`admin_apis::auth_api::workspace_authorization_auth_workspace_authorization_workspace_id_post`].
    pub async fn workspace_authorization_auth_workspace_authorization_workspace_id_post(
        &self,
        workspace_id: &str,
    ) -> ZenMLClientResult<admin_models::OAuth2LoginResponse> {
        admin_apis::auth_api::workspace_authorization_auth_workspace_authorization_workspace_id_post(&self.configuration, workspace_id)
            .await
            .map_err(|error| ZenMlClientError::Api(format!("{:?}", error)))
    }

    /// Calls [`admin_apis::codespaces_api::create_codespace_codespaces_post`].
    pub async fn create_codespace_codespaces_post(
        &self,
        codespace_create: admin_models::CodespaceCreate,
    ) -> ZenMLClientResult<admin_models::CodespaceRead> {
        admin_apis::codespaces_api::create_codespace_codespaces_post(
            &self.configuration,
            codespace_create,
        )
        .await
        .map_err(|error| ZenMlClientError::Api(format!("{:?}", error)))
    }

    /// Calls [`admin_apis::codespaces_api::create_codespace_codespaces_post_0`].
    pub async fn create_codespace_codespaces_post_0(
        &self,
        codespace_create: admin_models::CodespaceCreate,
    ) -> ZenMLClientResult<admin_models::CodespaceRead> {
        admin_apis::codespaces_api::create_codespace_codespaces_post_0(
            &self.configuration,
            codespace_create,
        )
        .await
        .map_err(|error| ZenMlClientError::Api(format!("{:?}", error)))
    }

    /// Calls [`admin_apis::codespaces_api::delete_codespace_codespaces_codespace_id_delete`].
    pub async fn delete_codespace_codespaces_codespace_id_delete(
        &self,
        codespace_id: &str,
    ) -> ZenMLClientResult<serde_json::Value> {
        admin_apis::codespaces_api::delete_codespace_codespaces_codespace_id_delete(
            &self.configuration,
            codespace_id,
        )
        .await
        .map_err(|error| ZenMlClientError::Api(format!("{:?}", error)))
    }

    /// Calls [`admin_apis::codespaces_api::delete_codespace_codespaces_codespace_id_delete_0`].
    pub async fn delete_codespace_codespaces_codespace_id_delete_0(
        &self,
        codespace_id: &str,
    ) -> ZenMLClientResult<serde_json::Value> {
        admin_apis::codespaces_api::delete_codespace_codespaces_codespace_id_delete_0(
            &self.configuration,
            codespace_id,
        )
        .await
        .map_err(|error| ZenMlClientError::Api(format!("{:?}", error)))
    }

    /// Calls [`admin_apis::codespaces_api::get_codespace_codespaces_codespace_id_get`].
    pub async fn get_codespace_codespaces_codespace_id_get(
        &self,
        codespace_id: &str,
    ) -> ZenMLClientResult<admin_models::CodespaceRead> {
        admin_apis::codespaces_api::get_codespace_codespaces_codespace_id_get(
            &self.configuration,
            codespace_id,
        )
        .await
        .map_err(|error| ZenMlClientError::Api(format!("{:?}", error)))
    }

    /// Calls [`admin_apis::codespaces_api::get_codespace_codespaces_codespace_id_get_0`].
    pub async fn get_codespace_codespaces_codespace_id_get_0(
        &self,
        codespace_id: &str,
    ) -> ZenMLClientResult<admin_models::CodespaceRead> {
        admin_apis::codespaces_api::get_codespace_codespaces_codespace_id_get_0(
            &self.configuration,
            codespace_id,
        )
        .await
        .map_err(|error| ZenMlClientError::Api(format!("{:?}", error)))
    }

    /// Calls [`admin_apis::codespaces_api::get_codespace_status_codespaces_codespace_id_status_get`].
    pub async fn get_codespace_status_codespaces_codespace_id_status_get(
        &self,
        codespace_id: &str,
    ) -> ZenMLClientResult<admin_models::CodespaceRead> {
        admin_apis::codespaces_api::get_codespace_status_codespaces_codespace_id_status_get(
            &self.configuration,
            codespace_id,
        )
        .await
        .map_err(|error| ZenMlClientError::Api(format!("{:?}", error)))
    }

    /// Calls [`admin_apis::codespaces_api::get_codespace_status_codespaces_codespace_id_status_get_0`].
    pub async fn get_codespace_status_codespaces_codespace_id_status_get_0(
        &self,
        codespace_id: &str,
    ) -> ZenMLClientResult<admin_models::CodespaceRead> {
        admin_apis::codespaces_api::get_codespace_status_codespaces_codespace_id_status_get_0(
            &self.configuration,
            codespace_id,
        )
        .await
        .map_err(|error| ZenMlClientError::Api(format!("{:?}", error)))
    }

    /// Calls [`admin_apis::codespaces_api::list_codespaces_codespaces_get`].
    pub async fn list_codespaces_codespaces_get(
        &self,
        options: admin_apis::codespaces_api::ListCodespacesCodespacesGetOptions,
    ) -> ZenMLClientResult<Vec<admin_models::CodespaceRead>> {
        admin_apis::codespaces_api::list_codespaces_codespaces_get(&self.configuration, options)
            .await
            .map_err(|error| ZenMlClientError::Api(format!("{:?}", error)))
    }

    /// Calls [`admin_apis::codespaces_api::list_codespaces_codespaces_get_0`].
    pub async fn list_codespaces_codespaces_get_0(
        &self,
        options: admin_apis::codespaces_api::ListCodespacesCodespacesGet0Options,
    ) -> ZenMLClientResult<Vec<admin_models::CodespaceRead>> {
        admin_apis::codespaces_api::list_codespaces_codespaces_get_0(&self.configuration, options)
            .await
            .map_err(|error| ZenMlClientError::Api(format!("{:?}", error)))
    }

    /// Calls [`admin_apis::health_api::health_health_get`].
    pub async fn health_health_get(
        &self,
    ) -> ZenMLClientResult<std::collections::HashMap<String, String>> {
        admin_apis::health_api::health_health_get(&self.configuration)
            .await
            .map_err(|error| ZenMlClientError::Api(format!("{:?}", error)))
    }

    /// Calls [`admin_apis::invitations_api::get_invitation_endpoint_invitations_invitation_id_get`].
    pub async fn get_invitation(
        &self,
        invitation_id: &str,
    ) -> ZenMLClientResult<admin_models::PendingInvitation> {
        admin_apis::invitations_api::get_invitation_endpoint_invitations_invitation_id_get(
            &self.configuration,
            invitation_id,
        )
        .await
        .map_err(|error| ZenMlClientError::Api(format!("{:?}", error)))
    }

    /// Calls [`admin_apis::invitations_api::list_pending_invitations_endpoint_invitations_get`].
    pub async fn list_pending_invitations(
        &self,
        options: admin_apis::invitations_api::ListPendingInvitationsOptions,
    ) -> ZenMLClientResult<Vec<admin_models::PendingInvitation>> {
        admin_apis::invitations_api::list_pending_invitations_endpoint_invitations_get(
            &self.configuration,
            options,
        )
        .await
        .map_err(|error| ZenMlClientError::Api(format!("{:?}", error)))
    }

    /// Calls [`admin_apis::invitations_api::respond_to_invitation_endpoint_invitations_invitation_id_post`].
    pub async fn respond_to_invitation(
        &self,
        invitation_id: &str,
        accept: bool,
    ) -> ZenMLClientResult<uuid::Uuid> {
        admin_apis::invitations_api::respond_to_invitation_endpoint_invitations_invitation_id_post(
            &self.configuration,
            invitation_id,
            accept,
        )
        .await
        .map_err(|error| ZenMlClientError::Api(format!("{:?}", error)))
    }

    /// Calls [`admin_apis::organizations_api::create_organization_endpoint_organizations_post`].
    pub async fn create_organization(
        &self,
        organization_create: admin_models::OrganizationCreate,
    ) -> ZenMLClientResult<admin_models::OrganizationRead> {
        admin_apis::organizations_api::create_organization_endpoint_organizations_post(
            &self.configuration,
            organization_create,
        )
        .await
        .map_err(|error| ZenMlClientError::Api(format!("{:?}", error)))
    }

    /// Calls [`admin_apis::organizations_api::create_organization_invitation_endpoint_organizations_organization_id_invitations_post`].
    pub async fn create_organization_invitation(
        &self,
        organization_id: &str,
        invitation_create: admin_models::InvitationCreate,
    ) -> ZenMLClientResult<admin_models::InvitationRead> {
        admin_apis::organizations_api::create_organization_invitation_endpoint_organizations_organization_id_invitations_post(&self.configuration, organization_id, invitation_create)
            .await
            .map_err(|error| ZenMlClientError::Api(format!("{:?}", error)))
    }

    /// Calls [`admin_apis::organizations_api::create_service_account_api_key_endpoint_organizations_organization_id_service_accounts_service_account_id_or_username_api_keys_post`].
    pub async fn create_service_account_api_key(
        &self,
        organization_id: &str,
        service_account_id_or_username: &str,
        api_key_create: admin_models::ApiKeyCreate,
    ) -> ZenMLClientResult<admin_models::ApiKeyRead> {
        admin_apis::organizations_api::create_service_account_api_key_endpoint_organizations_organization_id_service_accounts_service_account_id_or_username_api_keys_post(&self.configuration, organization_id, service_account_id_or_username, api_key_create)
            .await
            .map_err(|error| ZenMlClientError::Api(format!("{:?}", error)))
    }

    /// Calls [`admin_apis::organizations_api::create_service_account_endpoint_organizations_organization_id_service_accounts_post`].
    pub async fn create_service_account(
        &self,
        organization_id: &str,
        service_account_create: admin_models::ServiceAccountCreate,
    ) -> ZenMLClientResult<admin_models::ServiceAccountRead> {
        admin_apis::organizations_api::create_service_account_endpoint_organizations_organization_id_service_accounts_post(&self.configuration, organization_id, service_account_create)
            .await
            .map_err(|error| ZenMlClientError::Api(format!("{:?}", error)))
    }

    /// Calls [`admin_apis::organizations_api::delete_organization_endpoint_organizations_organization_id_delete`].
    pub async fn delete_organization(
        &self,
        organization_id: &str,
    ) -> ZenMLClientResult<serde_json::Value> {
        admin_apis::organizations_api::delete_organization_endpoint_organizations_organization_id_delete(&self.configuration, organization_id)
            .await
            .map_err(|error| ZenMlClientError::Api(format!("{:?}", error)))
    }

    /// Calls [`admin_apis::organizations_api::delete_organization_invitation_endpoint_organizations_organization_id_invitations_invitation_id_delete`].
    pub async fn delete_organization_invitation(
        &self,
        organization_id: &str,
        invitation_id: &str,
    ) -> ZenMLClientResult<serde_json::Value> {
        admin_apis::organizations_api::delete_organization_invitation_endpoint_organizations_organization_id_invitations_invitation_id_delete(&self.configuration, organization_id, invitation_id)
            .await
            .map_err(|error| ZenMlClientError::Api(format!("{:?}", error)))
    }

    /// Calls [`admin_apis::organizations_api::delete_service_account_api_key_endpoint_organizations_organization_id_service_accounts_service_account_id_or_username_api_keys_api_key_name_or_id_delete`].
    pub async fn delete_service_account_api_key(
        &self,
        organization_id: &str,
        service_account_id_or_username: &str,
        api_key_name_or_id: &str,
    ) -> ZenMLClientResult<serde_json::Value> {
        admin_apis::organizations_api::delete_service_account_api_key_endpoint_organizations_organization_id_service_accounts_service_account_id_or_username_api_keys_api_key_name_or_id_delete(&self.configuration, organization_id, service_account_id_or_username, api_key_name_or_id)
            .await
            .map_err(|error| ZenMlClientError::Api(format!("{:?}", error)))
    }

    /// Calls [`admin_apis::organizations_api::delete_service_account_endpoint_organizations_organization_id_service_accounts_service_account_id_or_username_delete`].
    pub async fn delete_service_account(
        &self,
        organization_id: &str,
        service_account_id_or_username: &str,
    ) -> ZenMLClientResult<serde_json::Value> {
        admin_apis::organizations_api::delete_service_account_endpoint_organizations_organization_id_service_accounts_service_account_id_or_username_delete(&self.configuration, organization_id, service_account_id_or_username)
            .await
            .map_err(|error| ZenMlClientError::Api(format!("{:?}", error)))
    }

    /// Calls [`admin_apis::organizations_api::get_organization_endpoint_organizations_organization_id_or_name_get`].
    pub async fn get_organization(
        &self,
        organization_id_or_name: &str,
        options: admin_apis::organizations_api::GetOrganizationOptions,
    ) -> ZenMLClientResult<admin_models::OrganizationRead> {
        admin_apis::organizations_api::get_organization_endpoint_organizations_organization_id_or_name_get(&self.configuration, organization_id_or_name, options)
            .await
            .map_err(|error| ZenMlClientError::Api(format!("{:?}", error)))
    }

    /// Calls [`admin_apis::organizations_api::get_organization_workspace_endpoint_organizations_organization_id_workspaces_workspace_name_get`].
    pub async fn get_organization_workspace(
        &self,
        organization_id: &str,
        workspace_name: &str,
    ) -> ZenMLClientResult<admin_models::WorkspaceRead> {
        admin_apis::organizations_api::get_organization_workspace_endpoint_organizations_organization_id_workspaces_workspace_name_get(&self.configuration, organization_id, workspace_name)
            .await
            .map_err(|error| ZenMlClientError::Api(format!("{:?}", error)))
    }

    /// Calls [`admin_apis::organizations_api::get_service_account_api_key_endpoint_organizations_organization_id_service_accounts_service_account_id_or_username_api_keys_api_key_name_or_id_get`].
    pub async fn get_service_account_api_key(
        &self,
        organization_id: &str,
        service_account_id_or_username: &str,
        api_key_name_or_id: &str,
    ) -> ZenMLClientResult<admin_models::ApiKeyRead> {
        admin_apis::organizations_api::get_service_account_api_key_endpoint_organizations_organization_id_service_accounts_service_account_id_or_username_api_keys_api_key_name_or_id_get(&self.configuration, organization_id, service_account_id_or_username, api_key_name_or_id)
            .await
            .map_err(|error| ZenMlClientError::Api(format!("{:?}", error)))
    }

    /// Calls [`admin_apis::organizations_api::get_service_account_endpoint_organizations_organization_id_service_accounts_service_account_id_or_username_get`].
    pub async fn get_service_account(
        &self,
        organization_id: &str,
        service_account_id_or_username: &str,
    ) -> ZenMLClientResult<admin_models::ServiceAccountRead> {
        admin_apis::organizations_api::get_service_account_endpoint_organizations_organization_id_service_accounts_service_account_id_or_username_get(&self.configuration, organization_id, service_account_id_or_username)
            .await
            .map_err(|error| ZenMlClientError::Api(format!("{:?}", error)))
    }

    /// Calls [`admin_apis::organizations_api::is_org_on_trial_endpoint_organizations_organization_id_trial_get`].
    pub async fn is_org_on_trial(&self, organization_id: &str) -> ZenMLClientResult<bool> {
        admin_apis::organizations_api::is_org_on_trial_endpoint_organizations_organization_id_trial_get(&self.configuration, organization_id)
            .await
            .map_err(|error| ZenMlClientError::Api(format!("{:?}", error)))
    }

    /// Calls [`admin_apis::organizations_api::list_organization_invitations_endpoint_organizations_organization_id_invitations_get`].
    pub async fn list_organization_invitations(
        &self,
        organization_id: &str,
        options: admin_apis::organizations_api::ListOrganizationInvitationsOptions,
    ) -> ZenMLClientResult<Vec<admin_models::InvitationRead>> {
        admin_apis::organizations_api::list_organization_invitations_endpoint_organizations_organization_id_invitations_get(&self.configuration, organization_id, options)
            .await
            .map_err(|error| ZenMlClientError::Api(format!("{:?}", error)))
    }

    /// Calls [`admin_apis::organizations_api::list_organization_members_endpoint_organizations_organization_id_members_get`].
    pub async fn list_organization_members(
        &self,
        organization_id: &str,
        options: admin_apis::organizations_api::ListOrganizationMembersOptions,
    ) -> ZenMLClientResult<Vec<admin_models::MemberRead>> {
        admin_apis::organizations_api::list_organization_members_endpoint_organizations_organization_id_members_get(&self.configuration, organization_id, options)
            .await
            .map_err(|error| ZenMlClientError::Api(format!("{:?}", error)))
    }

    /// Calls [`admin_apis::organizations_api::list_organization_roles_endpoint_organizations_organization_id_roles_get`].
    pub async fn list_organization_roles(
        &self,
        organization_id: &str,
        options: admin_apis::organizations_api::ListOrganizationRolesOptions,
    ) -> ZenMLClientResult<Vec<admin_models::RoleRead>> {
        admin_apis::organizations_api::list_organization_roles_endpoint_organizations_organization_id_roles_get(&self.configuration, organization_id, options)
            .await
            .map_err(|error| ZenMlClientError::Api(format!("{:?}", error)))
    }

    /// Calls [`admin_apis::organizations_api::list_organization_teams_endpoint_organizations_organization_id_teams_get`].
    pub async fn list_organization_teams(
        &self,
        organization_id: &str,
        options: admin_apis::organizations_api::ListOrganizationTeamsOptions,
    ) -> ZenMLClientResult<Vec<admin_models::TeamRead>> {
        admin_apis::organizations_api::list_organization_teams_endpoint_organizations_organization_id_teams_get(&self.configuration, organization_id, options)
            .await
            .map_err(|error| ZenMlClientError::Api(format!("{:?}", error)))
    }

    /// Calls [`admin_apis::organizations_api::list_organization_workspaces_endpoint_organizations_organization_id_workspaces_get`].
    pub async fn list_organization_workspaces(
        &self,
        organization_id: &str,
        options: admin_apis::organizations_api::ListOrganizationWorkspacesOptions,
    ) -> ZenMLClientResult<Vec<admin_models::WorkspaceRead>> {
        admin_apis::organizations_api::list_organization_workspaces_endpoint_organizations_organization_id_workspaces_get(&self.configuration, organization_id, options)
            .await
            .map_err(|error| ZenMlClientError::Api(format!("{:?}", error)))
    }

    /// Calls [`admin_apis::organizations_api::list_organizations_endpoint_organizations_get`].
    pub async fn list_organizations(
        &self,
        options: admin_apis::organizations_api::ListOrganizationsOptions,
    ) -> ZenMLClientResult<Vec<admin_models::OrganizationRead>> {
        admin_apis::organizations_api::list_organizations_endpoint_organizations_get(
            &self.configuration,
            options,
        )
        .await
        .map_err(|error| ZenMlClientError::Api(format!("{:?}", error)))
    }

    /// Calls [`admin_apis::organizations_api::list_service_account_api_keys_endpoint_organizations_organization_id_service_accounts_service_account_id_or_username_api_keys_get`].
    pub async fn list_service_account_api_keys(
        &self,
        organization_id: &str,
        service_account_id_or_username: &str,
        options: admin_apis::organizations_api::ListServiceAccountApiKeysOptions,
    ) -> ZenMLClientResult<Vec<admin_models::ApiKeyRead>> {
        admin_apis::organizations_api::list_service_account_api_keys_endpoint_organizations_organization_id_service_accounts_service_account_id_or_username_api_keys_get(&self.configuration, organization_id, service_account_id_or_username, options)
            .await
            .map_err(|error| ZenMlClientError::Api(format!("{:?}", error)))
    }

    /// Calls [`admin_apis::organizations_api::list_service_accounts_endpoint_organizations_organization_id_service_accounts_get`].
    pub async fn list_service_accounts(
        &self,
        organization_id: &str,
        options: admin_apis::organizations_api::ListServiceAccountsOptions,
    ) -> ZenMLClientResult<Vec<admin_models::ServiceAccountRead>> {
        admin_apis::organizations_api::list_service_accounts_endpoint_organizations_organization_id_service_accounts_get(&self.configuration, organization_id, options)
            .await
            .map_err(|error| ZenMlClientError::Api(format!("{:?}", error)))
    }

    /// Calls [`admin_apis::organizations_api::remove_organization_member_endpoint_organizations_organization_id_members_delete`].
    pub async fn remove_organization_member(
        &self,
        organization_id: &str,
        user_id: &str,
    ) -> ZenMLClientResult<serde_json::Value> {
        admin_apis::organizations_api::remove_organization_member_endpoint_organizations_organization_id_members_delete(&self.configuration, organization_id, user_id)
            .await
            .map_err(|error| ZenMlClientError::Api(format!("{:?}", error)))
    }

    /// Calls [`admin_apis::organizations_api::rotate_service_account_api_key_endpoint_organizations_organization_id_service_accounts_service_account_id_or_username_api_keys_api_key_name_or_id_rotate_put`].
    pub async fn rotate_service_account_api_key(
        &self,
        organization_id: &str,
        service_account_id_or_username: &str,
        api_key_name_or_id: &str,
        api_key_rotate: admin_models::ApiKeyRotate,
    ) -> ZenMLClientResult<admin_models::ApiKeyRead> {
        admin_apis::organizations_api::rotate_service_account_api_key_endpoint_organizations_organization_id_service_accounts_service_account_id_or_username_api_keys_api_key_name_or_id_rotate_put(&self.configuration, organization_id, service_account_id_or_username, api_key_name_or_id, api_key_rotate)
            .await
            .map_err(|error| ZenMlClientError::Api(format!("{:?}", error)))
    }

    /// Calls [`admin_apis::organizations_api::update_organization_endpoint_organizations_organization_id_patch`].
    pub async fn update_organization(
        &self,
        organization_id: &str,
        organization_update: admin_models::OrganizationUpdate,
    ) -> ZenMLClientResult<admin_models::OrganizationRead> {
        admin_apis::organizations_api::update_organization_endpoint_organizations_organization_id_patch(&self.configuration, organization_id, organization_update)
            .await
            .map_err(|error| ZenMlClientError::Api(format!("{:?}", error)))
    }

    /// Calls [`admin_apis::organizations_api::update_service_account_api_key_endpoint_organizations_organization_id_service_accounts_service_account_id_or_username_api_keys_api_key_name_or_id_patch`].
    pub async fn update_service_account_api_key(
        &self,
        organization_id: &str,
        service_account_id_or_username: &str,
        api_key_name_or_id: &str,
        api_key_update: admin_models::ApiKeyUpdate,
    ) -> ZenMLClientResult<admin_models::ApiKeyRead> {
        admin_apis::organizations_api::update_service_account_api_key_endpoint_organizations_organization_id_service_accounts_service_account_id_or_username_api_keys_api_key_name_or_id_patch(&self.configuration, organization_id, service_account_id_or_username, api_key_name_or_id, api_key_update)
            .await
            .map_err(|error| ZenMlClientError::Api(format!("{:?}", error)))
    }

    /// Calls [`admin_apis::organizations_api::update_service_account_endpoint_organizations_organization_id_service_accounts_service_account_id_or_username_patch`].
    pub async fn update_service_account(
        &self,
        organization_id: &str,
        service_account_id_or_username: &str,
        service_account_update: admin_models::ServiceAccountUpdate,
    ) -> ZenMLClientResult<admin_models::ServiceAccountRead> {
        admin_apis::organizations_api::update_service_account_endpoint_organizations_organization_id_service_accounts_service_account_id_or_username_patch(&self.configuration, organization_id, service_account_id_or_username, service_account_update)
            .await
            .map_err(|error| ZenMlClientError::Api(format!("{:?}", error)))
    }

    /// Calls [`admin_apis::organizations_api::validate_organization_name_endpoint_organizations_validation_name_organization_name_get`].
    pub async fn validate_organization_name(
        &self,
        organization_name: &str,
    ) -> ZenMLClientResult<bool> {
        admin_apis::organizations_api::validate_organization_name_endpoint_organizations_validation_name_organization_name_get(&self.configuration, organization_name)
            .await
            .map_err(|error| ZenMlClientError::Api(format!("{:?}", error)))
    }

    /// Calls [`admin_apis::permissions_api::public_has_permission_endpoint_permissions_get`].
    pub async fn public_has_permission(
        &self,
        resource: &str,
        action: &str,
    ) -> ZenMLClientResult<bool> {
        admin_apis::permissions_api::public_has_permission_endpoint_permissions_get(
            &self.configuration,
            resource,
            action,
        )
        .await
        .map_err(|error| ZenMlClientError::Api(format!("{:?}", error)))
    }

    /// Calls [`admin_apis::pricing_api::batch_usage_endpoint_usage_batch_post`].
    pub async fn batch_usage(
        &self,
        request_body: std::collections::HashMap<String, std::collections::HashMap<String, i32>>,
    ) -> ZenMLClientResult<serde_json::Value> {
        admin_apis::pricing_api::batch_usage_endpoint_usage_batch_post(
            &self.configuration,
            request_body,
        )
        .await
        .map_err(|error| ZenMlClientError::Api(format!("{:?}", error)))
    }

    /// Calls [`admin_apis::pricing_api::get_entitlement_organizations_organization_id_entitlement_feature_get`].
    pub async fn get_entitlement_organizations_organization_id_entitlement_feature_get(
        &self,
        organization_id: &str,
        feature: &str,
        options: admin_apis::pricing_api::GetEntitlementOrganizationsOrganizationIdEntitlementFeatureGetOptions,
    ) -> ZenMLClientResult<serde_json::Value> {
        admin_apis::pricing_api::get_entitlement_organizations_organization_id_entitlement_feature_get(&self.configuration, organization_id, feature, options)
            .await
            .map_err(|error| ZenMlClientError::Api(format!("{:?}", error)))
    }

    /// Calls [`admin_apis::pricing_api::report_usage_increment_usage_event_post`].
    pub async fn report_usage_increment_usage_event_post(
        &self,
        raw_usage_event: admin_models::RawUsageEvent,
    ) -> ZenMLClientResult<serde_json::Value> {
        admin_apis::pricing_api::report_usage_increment_usage_event_post(
            &self.configuration,
            raw_usage_event,
        )
        .await
        .map_err(|error| ZenMlClientError::Api(format!("{:?}", error)))
    }

    /// Calls [`admin_apis::pricing_api::stigg_webhook_stigg_webhook_post`].
    pub async fn stigg_webhook_stigg_webhook_post(
        &self,
        options: admin_apis::pricing_api::StiggWebhookStiggWebhookPostOptions,
    ) -> ZenMLClientResult<serde_json::Value> {
        admin_apis::pricing_api::stigg_webhook_stigg_webhook_post(&self.configuration, options)
            .await
            .map_err(|error| ZenMlClientError::Api(format!("{:?}", error)))
    }

    /// Calls [`admin_apis::rbac_api::allowed_resource_ids_endpoint_rbac_allowed_resource_ids_get`].
    pub async fn allowed_resource_ids(
        &self,
        user_id: &str,
        resource: &str,
        action: &str,
    ) -> ZenMLClientResult<std::collections::HashMap<String, serde_json::Value>> {
        admin_apis::rbac_api::allowed_resource_ids_endpoint_rbac_allowed_resource_ids_get(
            &self.configuration,
            user_id,
            resource,
            action,
        )
        .await
        .map_err(|error| ZenMlClientError::Api(format!("{:?}", error)))
    }

    /// Calls [`admin_apis::rbac_api::delete_resources_endpoint_rbac_resources_delete`].
    pub async fn delete_resources(
        &self,
        options: admin_apis::rbac_api::DeleteResourcesOptions,
    ) -> ZenMLClientResult<serde_json::Value> {
        admin_apis::rbac_api::delete_resources_endpoint_rbac_resources_delete(
            &self.configuration,
            options,
        )
        .await
        .map_err(|error| ZenMlClientError::Api(format!("{:?}", error)))
    }

    /// Calls [`admin_apis::rbac_api::has_permission_endpoint_rbac_check_permissions_get`].
    pub async fn has_permission(
        &self,
        user_id: &str,
        action: &str,
        options: admin_apis::rbac_api::HasPermissionOptions,
    ) -> ZenMLClientResult<std::collections::HashMap<String, bool>> {
        admin_apis::rbac_api::has_permission_endpoint_rbac_check_permissions_get(
            &self.configuration,
            user_id,
            action,
            options,
        )
        .await
        .map_err(|error| ZenMlClientError::Api(format!("{:?}", error)))
    }

    /// Calls [`admin_apis::rbac_api::has_permission_endpoint_v2_rbac_check_permissions_post`].
    pub async fn has_permission_2(
        &self,
        user_id: &str,
        action: &str,
        request_body: Vec<String>,
    ) -> ZenMLClientResult<std::collections::HashMap<String, bool>> {
        admin_apis::rbac_api::has_permission_endpoint_v2_rbac_check_permissions_post(
            &self.configuration,
            user_id,
            action,
            request_body,
        )
        .await
        .map_err(|error| ZenMlClientError::Api(format!("{:?}", error)))
    }

    /// Calls [`admin_apis::rbac_api::list_resource_members_endpoint_rbac_resource_members_get`].
    pub async fn list_resource_members(
        &self,
        resource: &str,
    ) -> ZenMLClientResult<Vec<admin_models::ResourceMemberRead>> {
        admin_apis::rbac_api::list_resource_members_endpoint_rbac_resource_members_get(
            &self.configuration,
            resource,
        )
        .await
        .map_err(|error| ZenMlClientError::Api(format!("{:?}", error)))
    }

    /// Calls [`admin_apis::rbac_api::update_resource_membership_endpoint_rbac_resource_members_post`].
    pub async fn update_resource_membership(
        &self,
        options: admin_apis::rbac_api::UpdateResourceMembershipOptions,
    ) -> ZenMLClientResult<serde_json::Value> {
        admin_apis::rbac_api::update_resource_membership_endpoint_rbac_resource_members_post(
            &self.configuration,
            options,
        )
        .await
        .map_err(|error| ZenMlClientError::Api(format!("{:?}", error)))
    }

    /// Calls [`admin_apis::release_api::get_release_endpoint_releases_release_service_get`].
    pub async fn get_release(
        &self,
        release_service: admin_models::ReleaseService,
        options: admin_apis::release_api::GetReleaseOptions,
    ) -> ZenMLClientResult<admin_models::ReleaseBase> {
        admin_apis::release_api::get_release_endpoint_releases_release_service_get(
            &self.configuration,
            release_service,
            options,
        )
        .await
        .map_err(|error| ZenMlClientError::Api(format!("{:?}", error)))
    }

    /// Calls [`admin_apis::release_api::list_releases_endpoint_releases_get`].
    pub async fn list_releases(
        &self,
        release_service: admin_models::ReleaseService,
    ) -> ZenMLClientResult<Vec<admin_models::ReleaseBase>> {
        admin_apis::release_api::list_releases_endpoint_releases_get(
            &self.configuration,
            release_service,
        )
        .await
        .map_err(|error| ZenMlClientError::Api(format!("{:?}", error)))
    }

    /// Calls [`admin_apis::roles_api::assign_role_endpoint_roles_role_id_assignments_post`].
    pub async fn assign_role(
        &self,
        role_id: &str,
        options: admin_apis::roles_api::AssignRoleOptions,
    ) -> ZenMLClientResult<admin_models::RoleAssignmentRead> {
        admin_apis::roles_api::assign_role_endpoint_roles_role_id_assignments_post(
            &self.configuration,
            role_id,
            options,
        )
        .await
        .map_err(|error| ZenMlClientError::Api(format!("{:?}", error)))
    }

    /// Calls [`admin_apis::roles_api::create_role_endpoint_roles_post`].
    pub async fn create_role(
        &self,
        role_create: admin_models::RoleCreate,
    ) -> ZenMLClientResult<admin_models::RoleRead> {
        admin_apis::roles_api::create_role_endpoint_roles_post(&self.configuration, role_create)
            .await
            .map_err(|error| ZenMlClientError::Api(format!("{:?}", error)))
    }

    /// Calls [`admin_apis::roles_api::delete_role_endpoint_roles_role_id_delete`].
    pub async fn delete_role(&self, role_id: &str) -> ZenMLClientResult<serde_json::Value> {
        admin_apis::roles_api::delete_role_endpoint_roles_role_id_delete(
            &self.configuration,
            role_id,
        )
        .await
        .map_err(|error| ZenMlClientError::Api(format!("{:?}", error)))
    }

    /// Calls [`admin_apis::roles_api::get_role_endpoint_roles_role_id_get`].
    pub async fn get_role(&self, role_id: &str) -> ZenMLClientResult<admin_models::RoleRead> {
        admin_apis::roles_api::get_role_endpoint_roles_role_id_get(&self.configuration, role_id)
            .await
            .map_err(|error| ZenMlClientError::Api(format!("{:?}", error)))
    }

    /// Calls [`admin_apis::roles_api::list_role_assignments_endpoint_roles_role_id_assignments_get`].
    pub async fn list_role_assignments(
        &self,
        role_id: &str,
        options: admin_apis::roles_api::ListRoleAssignmentsOptions,
    ) -> ZenMLClientResult<Vec<admin_models::RoleAssignmentRead>> {
        admin_apis::roles_api::list_role_assignments_endpoint_roles_role_id_assignments_get(
            &self.configuration,
            role_id,
            options,
        )
        .await
        .map_err(|error| ZenMlClientError::Api(format!("{:?}", error)))
    }

    /// Calls [`admin_apis::roles_api::list_role_permissions_endpoint_roles_role_id_permissions_get`].
    pub async fn list_role_permissions(
        &self,
        role_id: &str,
    ) -> ZenMLClientResult<Vec<admin_models::PermissionInput>> {
        admin_apis::roles_api::list_role_permissions_endpoint_roles_role_id_permissions_get(
            &self.configuration,
            role_id,
        )
        .await
        .map_err(|error| ZenMlClientError::Api(format!("{:?}", error)))
    }

    /// Calls [`admin_apis::roles_api::revoke_role_endpoint_roles_role_id_assignments_delete`].
    pub async fn revoke_role(
        &self,
        role_id: &str,
        options: admin_apis::roles_api::RevokeRoleOptions,
    ) -> ZenMLClientResult<serde_json::Value> {
        admin_apis::roles_api::revoke_role_endpoint_roles_role_id_assignments_delete(
            &self.configuration,
            role_id,
            options,
        )
        .await
        .map_err(|error| ZenMlClientError::Api(format!("{:?}", error)))
    }

    /// Calls [`admin_apis::roles_api::update_role_endpoint_roles_role_id_patch`].
    pub async fn update_role(
        &self,
        role_id: &str,
        role_update: admin_models::RoleUpdate,
    ) -> ZenMLClientResult<admin_models::RoleRead> {
        admin_apis::roles_api::update_role_endpoint_roles_role_id_patch(
            &self.configuration,
            role_id,
            role_update,
        )
        .await
        .map_err(|error| ZenMlClientError::Api(format!("{:?}", error)))
    }

    /// Calls [`admin_apis::server_api::server_info_server_info_get`].
    pub async fn server_info_server_info_get(
        &self,
    ) -> ZenMLClientResult<admin_models::ServerModel> {
        admin_apis::server_api::server_info_server_info_get(&self.configuration)
            .await
            .map_err(|error| ZenMlClientError::Api(format!("{:?}", error)))
    }

    /// Calls [`admin_apis::teams_api::add_team_member_endpoint_teams_team_id_members_post`].
    pub async fn add_team_member(
        &self,
        team_id: &str,
        options: admin_apis::teams_api::AddTeamMemberOptions,
    ) -> ZenMLClientResult<serde_json::Value> {
        admin_apis::teams_api::add_team_member_endpoint_teams_team_id_members_post(
            &self.configuration,
            team_id,
            options,
        )
        .await
        .map_err(|error| ZenMlClientError::Api(format!("{:?}", error)))
    }

    /// Calls [`admin_apis::teams_api::create_team_endpoint_teams_post`].
    pub async fn create_team(
        &self,
        team_create: admin_models::TeamCreate,
    ) -> ZenMLClientResult<admin_models::TeamRead> {
        admin_apis::teams_api::create_team_endpoint_teams_post(&self.configuration, team_create)
            .await
            .map_err(|error| ZenMlClientError::Api(format!("{:?}", error)))
    }

    /// Calls [`admin_apis::teams_api::delete_team_endpoint_teams_team_id_delete`].
    pub async fn delete_team(&self, team_id: &str) -> ZenMLClientResult<serde_json::Value> {
        admin_apis::teams_api::delete_team_endpoint_teams_team_id_delete(
            &self.configuration,
            team_id,
        )
        .await
        .map_err(|error| ZenMlClientError::Api(format!("{:?}", error)))
    }

    /// Calls [`admin_apis::teams_api::get_team_endpoint_teams_team_id_get`].
    pub async fn get_team(&self, team_id: &str) -> ZenMLClientResult<admin_models::TeamRead> {
        admin_apis::teams_api::get_team_endpoint_teams_team_id_get(&self.configuration, team_id)
            .await
            .map_err(|error| ZenMlClientError::Api(format!("{:?}", error)))
    }

    /// Calls [`admin_apis::teams_api::list_team_members_endpoint_teams_team_id_members_get`].
    pub async fn list_team_members(
        &self,
        team_id: &str,
    ) -> ZenMLClientResult<Vec<admin_models::TeamAssignmentRead>> {
        admin_apis::teams_api::list_team_members_endpoint_teams_team_id_members_get(
            &self.configuration,
            team_id,
        )
        .await
        .map_err(|error| ZenMlClientError::Api(format!("{:?}", error)))
    }

    /// Calls [`admin_apis::teams_api::remove_team_member_endpoint_teams_team_id_members_delete`].
    pub async fn remove_team_member(
        &self,
        team_id: &str,
        options: admin_apis::teams_api::RemoveTeamMemberOptions,
    ) -> ZenMLClientResult<serde_json::Value> {
        admin_apis::teams_api::remove_team_member_endpoint_teams_team_id_members_delete(
            &self.configuration,
            team_id,
            options,
        )
        .await
        .map_err(|error| ZenMlClientError::Api(format!("{:?}", error)))
    }

    /// Calls [`admin_apis::teams_api::update_team_endpoint_teams_team_id_patch`].
    pub async fn update_team(
        &self,
        team_id: &str,
        team_update: admin_models::TeamUpdate,
    ) -> ZenMLClientResult<admin_models::TeamRead> {
        admin_apis::teams_api::update_team_endpoint_teams_team_id_patch(
            &self.configuration,
            team_id,
            team_update,
        )
        .await
        .map_err(|error| ZenMlClientError::Api(format!("{:?}", error)))
    }

    /// Calls [`admin_apis::users_api::authorize_server_user_users_authorize_server_get`].
    pub async fn authorize_server_user_users_authorize_server_get(
        &self,
        server_id: &str,
    ) -> ZenMLClientResult<admin_models::UserRead> {
        admin_apis::users_api::authorize_server_user_users_authorize_server_get(
            &self.configuration,
            server_id,
        )
        .await
        .map_err(|error| ZenMlClientError::Api(format!("{:?}", error)))
    }

    /// Calls [`admin_apis::users_api::create_user_api_key_endpoint_users_me_api_keys_post`].
    pub async fn create_user_api_key(
        &self,
        api_key_create: admin_models::ApiKeyCreate,
    ) -> ZenMLClientResult<admin_models::ApiKeyRead> {
        admin_apis::users_api::create_user_api_key_endpoint_users_me_api_keys_post(
            &self.configuration,
            api_key_create,
        )
        .await
        .map_err(|error| ZenMlClientError::Api(format!("{:?}", error)))
    }

    /// Calls [`admin_apis::users_api::delete_user_api_key_endpoint_users_me_api_keys_api_key_name_or_id_delete`].
    pub async fn delete_user_api_key(
        &self,
        api_key_name_or_id: &str,
    ) -> ZenMLClientResult<serde_json::Value> {
        admin_apis::users_api::delete_user_api_key_endpoint_users_me_api_keys_api_key_name_or_id_delete(&self.configuration, api_key_name_or_id)
            .await
            .map_err(|error| ZenMlClientError::Api(format!("{:?}", error)))
    }

    /// Calls [`admin_apis::users_api::delete_user_endpoint_users_user_id_delete`].
    pub async fn delete_user(&self, user_id: &str) -> ZenMLClientResult<serde_json::Value> {
        admin_apis::users_api::delete_user_endpoint_users_user_id_delete(
            &self.configuration,
            user_id,
        )
        .await
        .map_err(|error| ZenMlClientError::Api(format!("{:?}", error)))
    }

    /// Calls [`admin_apis::users_api::get_current_user_endpoint_users_me_get`].
    pub async fn get_current_user(&self) -> ZenMLClientResult<admin_models::UserRead> {
        admin_apis::users_api::get_current_user_endpoint_users_me_get(&self.configuration)
            .await
            .map_err(|error| ZenMlClientError::Api(format!("{:?}", error)))
    }

    /// Calls [`admin_apis::users_api::get_user_api_key_endpoint_users_me_api_keys_api_key_name_or_id_get`].
    pub async fn get_user_api_key(
        &self,
        api_key_name_or_id: &str,
    ) -> ZenMLClientResult<admin_models::ApiKeyRead> {
        admin_apis::users_api::get_user_api_key_endpoint_users_me_api_keys_api_key_name_or_id_get(
            &self.configuration,
            api_key_name_or_id,
        )
        .await
        .map_err(|error| ZenMlClientError::Api(format!("{:?}", error)))
    }

    /// Calls [`admin_apis::users_api::get_user_endpoint_users_user_id_or_username_get`].
    pub async fn get_user(
        &self,
        user_id_or_username: &str,
    ) -> ZenMLClientResult<admin_models::UserRead> {
        admin_apis::users_api::get_user_endpoint_users_user_id_or_username_get(
            &self.configuration,
            user_id_or_username,
        )
        .await
        .map_err(|error| ZenMlClientError::Api(format!("{:?}", error)))
    }

    /// Calls [`admin_apis::users_api::list_user_api_keys_endpoint_users_me_api_keys_get`].
    pub async fn list_user_api_keys(
        &self,
        options: admin_apis::users_api::ListUserApiKeysOptions,
    ) -> ZenMLClientResult<Vec<admin_models::ApiKeyRead>> {
        admin_apis::users_api::list_user_api_keys_endpoint_users_me_api_keys_get(
            &self.configuration,
            options,
        )
        .await
        .map_err(|error| ZenMlClientError::Api(format!("{:?}", error)))
    }

    /// Calls [`admin_apis::users_api::list_users_endpoint_users_get`].
    pub async fn list_users(
        &self,
        options: admin_apis::users_api::ListUsersOptions,
    ) -> ZenMLClientResult<Vec<admin_models::UserRead>> {
        admin_apis::users_api::list_users_endpoint_users_get(&self.configuration, options)
            .await
            .map_err(|error| ZenMlClientError::Api(format!("{:?}", error)))
    }

    /// Calls [`admin_apis::users_api::rotate_user_api_key_endpoint_users_me_api_keys_api_key_name_or_id_rotate_put`].
    pub async fn rotate_user_api_key(
        &self,
        api_key_name_or_id: &str,
        api_key_rotate: admin_models::ApiKeyRotate,
    ) -> ZenMLClientResult<admin_models::ApiKeyRead> {
        admin_apis::users_api::rotate_user_api_key_endpoint_users_me_api_keys_api_key_name_or_id_rotate_put(&self.configuration, api_key_name_or_id, api_key_rotate)
            .await
            .map_err(|error| ZenMlClientError::Api(format!("{:?}", error)))
    }

    /// Calls [`admin_apis::users_api::update_current_user_endpoint_users_me_patch`].
    pub async fn update_current_user(
        &self,
        user_update: admin_models::UserUpdate,
    ) -> ZenMLClientResult<admin_models::UserRead> {
        admin_apis::users_api::update_current_user_endpoint_users_me_patch(
            &self.configuration,
            user_update,
        )
        .await
        .map_err(|error| ZenMlClientError::Api(format!("{:?}", error)))
    }

    /// Calls [`admin_apis::users_api::update_user_api_key_endpoint_users_me_api_keys_api_key_name_or_id_patch`].
    pub async fn update_user_api_key(
        &self,
        api_key_name_or_id: &str,
        api_key_update: admin_models::ApiKeyUpdate,
    ) -> ZenMLClientResult<admin_models::ApiKeyRead> {
        admin_apis::users_api::update_user_api_key_endpoint_users_me_api_keys_api_key_name_or_id_patch(&self.configuration, api_key_name_or_id, api_key_update)
            .await
            .map_err(|error| ZenMlClientError::Api(format!("{:?}", error)))
    }

    /// Calls [`admin_apis::users_api::update_user_endpoint_users_user_id_patch`].
    pub async fn update_user(
        &self,
        user_id: &str,
        user_update: admin_models::UserUpdate,
    ) -> ZenMLClientResult<admin_models::UserRead> {
        admin_apis::users_api::update_user_endpoint_users_user_id_patch(
            &self.configuration,
            user_id,
            user_update,
        )
        .await
        .map_err(|error| ZenMlClientError::Api(format!("{:?}", error)))
    }

    /// Calls [`admin_apis::workspaces_api::create_workspace_endpoint_workspaces_post`].
    pub async fn create_workspace(
        &self,
        options: admin_apis::workspaces_api::CreateWorkspaceOptions,
    ) -> ZenMLClientResult<admin_models::WorkspaceRead> {
        admin_apis::workspaces_api::create_workspace_endpoint_workspaces_post(
            &self.configuration,
            options,
        )
        .await
        .map_err(|error| ZenMlClientError::Api(format!("{:?}", error)))
    }

    /// Calls [`admin_apis::workspaces_api::deactivate_workspace_endpoint_workspaces_workspace_id_deactivate_patch`].
    pub async fn deactivate_workspace(
        &self,
        workspace_id: &str,
    ) -> ZenMLClientResult<admin_models::WorkspaceRead> {
        admin_apis::workspaces_api::deactivate_workspace_endpoint_workspaces_workspace_id_deactivate_patch(&self.configuration, workspace_id)
            .await
            .map_err(|error| ZenMlClientError::Api(format!("{:?}", error)))
    }

    /// Calls [`admin_apis::workspaces_api::delete_all_workspaces_endpoint_workspaces_delete`].
    pub async fn delete_all_workspaces(&self) -> ZenMLClientResult<serde_json::Value> {
        admin_apis::workspaces_api::delete_all_workspaces_endpoint_workspaces_delete(
            &self.configuration,
        )
        .await
        .map_err(|error| ZenMlClientError::Api(format!("{:?}", error)))
    }

    /// Calls [`admin_apis::workspaces_api::delete_workspace_endpoint_workspaces_workspace_id_delete`].
    pub async fn delete_workspace(
        &self,
        workspace_id: &str,
        options: admin_apis::workspaces_api::DeleteWorkspaceOptions,
    ) -> ZenMLClientResult<admin_models::WorkspaceRead> {
        admin_apis::workspaces_api::delete_workspace_endpoint_workspaces_workspace_id_delete(
            &self.configuration,
            workspace_id,
            options,
        )
        .await
        .map_err(|error| ZenMlClientError::Api(format!("{:?}", error)))
    }

    /// Calls [`admin_apis::workspaces_api::deploy_workspace_endpoint_workspaces_workspace_id_deploy_patch`].
    pub async fn deploy_workspace(
        &self,
        workspace_id: &str,
    ) -> ZenMLClientResult<admin_models::WorkspaceRead> {
        admin_apis::workspaces_api::deploy_workspace_endpoint_workspaces_workspace_id_deploy_patch(
            &self.configuration,
            workspace_id,
        )
        .await
        .map_err(|error| ZenMlClientError::Api(format!("{:?}", error)))
    }

    /// Calls [`admin_apis::workspaces_api::get_workspace_endpoint_workspaces_workspace_id_or_name_get`].
    pub async fn get_workspace(
        &self,
        workspace_id_or_name: &str,
    ) -> ZenMLClientResult<admin_models::WorkspaceRead> {
        admin_apis::workspaces_api::get_workspace_endpoint_workspaces_workspace_id_or_name_get(
            &self.configuration,
            workspace_id_or_name,
        )
        .await
        .map_err(|error| ZenMlClientError::Api(format!("{:?}", error)))
    }

    /// Calls [`admin_apis::workspaces_api::list_project_members_endpoint_workspaces_workspace_id_or_name_projects_project_id_members_get`].
    pub async fn list_project_members(
        &self,
        workspace_id_or_name: &str,
        project_id: &str,
        options: admin_apis::workspaces_api::ListProjectMembersOptions,
    ) -> ZenMLClientResult<Vec<admin_models::MemberRead>> {
        admin_apis::workspaces_api::list_project_members_endpoint_workspaces_workspace_id_or_name_projects_project_id_members_get(&self.configuration, workspace_id_or_name, project_id, options)
            .await
            .map_err(|error| ZenMlClientError::Api(format!("{:?}", error)))
    }

    /// Calls [`admin_apis::workspaces_api::list_workspace_members_endpoint_workspaces_workspace_id_or_name_members_get`].
    pub async fn list_workspace_members(
        &self,
        workspace_id_or_name: &str,
        options: admin_apis::workspaces_api::ListWorkspaceMembersOptions,
    ) -> ZenMLClientResult<Vec<admin_models::MemberRead>> {
        admin_apis::workspaces_api::list_workspace_members_endpoint_workspaces_workspace_id_or_name_members_get(&self.configuration, workspace_id_or_name, options)
            .await
            .map_err(|error| ZenMlClientError::Api(format!("{:?}", error)))
    }

    /// Calls [`admin_apis::workspaces_api::list_workspaces_endpoint_workspaces_get`].
    pub async fn list_workspaces(
        &self,
        options: admin_apis::workspaces_api::ListWorkspacesOptions,
    ) -> ZenMLClientResult<Vec<admin_models::WorkspaceRead>> {
        admin_apis::workspaces_api::list_workspaces_endpoint_workspaces_get(
            &self.configuration,
            options,
        )
        .await
        .map_err(|error| ZenMlClientError::Api(format!("{:?}", error)))
    }

    /// Calls [`admin_apis::workspaces_api::remove_project_member_endpoint_workspaces_workspace_id_or_name_projects_project_id_members_delete`].
    pub async fn remove_project_member(
        &self,
        workspace_id_or_name: &str,
        project_id: &str,
        options: admin_apis::workspaces_api::RemoveProjectMemberOptions,
    ) -> ZenMLClientResult<serde_json::Value> {
        admin_apis::workspaces_api::remove_project_member_endpoint_workspaces_workspace_id_or_name_projects_project_id_members_delete(&self.configuration, workspace_id_or_name, project_id, options)
            .await
            .map_err(|error| ZenMlClientError::Api(format!("{:?}", error)))
    }

    /// Calls [`admin_apis::workspaces_api::remove_workspace_member_endpoint_workspaces_workspace_id_members_delete`].
    pub async fn remove_workspace_member(
        &self,
        workspace_id: &str,
        options: admin_apis::workspaces_api::RemoveWorkspaceMemberOptions,
    ) -> ZenMLClientResult<serde_json::Value> {
        admin_apis::workspaces_api::remove_workspace_member_endpoint_workspaces_workspace_id_members_delete(&self.configuration, workspace_id, options)
            .await
            .map_err(|error| ZenMlClientError::Api(format!("{:?}", error)))
    }

    /// Calls [`admin_apis::workspaces_api::update_workspace_endpoint_workspaces_workspace_id_patch`].
    pub async fn update_workspace(
        &self,
        workspace_id: &str,
        workspace_update: admin_models::WorkspaceUpdate,
        options: admin_apis::workspaces_api::UpdateWorkspaceOptions,
    ) -> ZenMLClientResult<admin_models::WorkspaceRead> {
        admin_apis::workspaces_api::update_workspace_endpoint_workspaces_workspace_id_patch(
            &self.configuration,
            workspace_id,
            workspace_update,
            options,
        )
        .await
        .map_err(|error| ZenMlClientError::Api(format!("{:?}", error)))
    }

    /// Calls [`admin_apis::workspaces_api::validate_workspace_name_endpoint_workspaces_validation_workspace_name_workspace_name_get`].
    pub async fn validate_workspace_name(&self, workspace_name: &str) -> ZenMLClientResult<bool> {
        admin_apis::workspaces_api::validate_workspace_name_endpoint_workspaces_validation_workspace_name_workspace_name_get(&self.configuration, workspace_name)
            .await
            .map_err(|error| ZenMlClientError::Api(format!("{:?}", error)))
    }

    /// Calls [`admin_apis::workspaces_api::workspace_status_update_endpoint_workspace_status_patch`].
    pub async fn workspace_status_update(
        &self,
        options: admin_apis::workspaces_api::WorkspaceStatusUpdateOptions,
    ) -> ZenMLClientResult<admin_models::WorkspaceRead> {
        admin_apis::workspaces_api::workspace_status_update_endpoint_workspace_status_patch(
            &self.configuration,
            options,
        )
        .await
        .map_err(|error| ZenMlClientError::Api(format!("{:?}", error)))
    }
}

#[derive(Debug, Clone)]
pub struct ZenMLProClient {
    configuration: AdminConfiguration,
    api_key: String,
    organization_id: Option<String>,
}

impl ZenMLProClient {
    pub fn new(api_key: String) -> Self {
        let mut configuration = AdminConfiguration::new();
        configuration.base_path = "https://cloudapi.zenml.io".to_string();
        configuration.user_agent = Some("ZenML Pro Rust Client".to_string());
        Self {
            configuration,
            api_key,
            organization_id: None,
        }
    }

    async fn get_current_user(&self) -> ZenMLClientResult<admin_models::UserRead> {
        admin_apis::users_api::get_current_user_endpoint_users_me_get(&self.configuration)
            .await
            .map_err(|error| ZenMlClientError::Api(format!("{:?}", error)))
    }

    pub async fn list_workspaces(&self) -> ZenMLClientResult<Vec<admin_models::WorkspaceRead>> {
        match &self.organization_id {
            Some(organization_id) => {
                admin_apis::organizations_api::list_organization_workspaces_endpoint_organizations_organization_id_workspaces_get(
                    &self.configuration,
                    organization_id,
                    Default::default(),
                )
                .await
                .map_err(|error| ZenMlClientError::Api(format!("{:?}", error)))
            }
            None => Err(ZenMlClientError::Api(
                "Organization ID not set in client".to_string(),
            )),
        }
    }

    /// Override the admin API base path (defaults to https://cloudapi.zenml.io).
    pub fn with_base_path(mut self, base_path: String) -> Self {
        self.configuration.base_path = base_path;
        self
    }

    /// An admin API client sharing this client's authenticated session.
    pub fn admin_client(&self) -> ZenMLAdminClient {
        ZenMLAdminClient::new(self.configuration.clone())
    }

    pub async fn login(&mut self) -> ZenMLClientResult<()> {
        let options = admin_apis::auth_api::OauthLoginAuthLoginPostOptions {
            password: Some(self.api_key.clone()),
            ..Default::default()
        };
        let response =
            admin_apis::auth_api::oauth_login_auth_login_post(&self.configuration, options)
                .await
                .map_err(|error| ZenMlClientError::Api(format!("{:?}", error)))?;
        self.configuration.bearer_access_token = Some(response.access_token);
        let current_user = self.get_current_user().await?;
        if let Some(organization_id) = current_user.organization_id.flatten() {
            self.organization_id = Some(organization_id.to_string());
        }
        Ok(())
    }

    /// Exchange the admin session for a workspace session and return a client
    /// for that workspace.
    pub async fn workspace_login(
        &self,
        workspace_url: String,
    ) -> ZenMLClientResult<ZenMLWorkspaceClient> {
        let response = admin_apis::auth_api::workspace_login(&self.configuration, &workspace_url)
            .await
            .map_err(|error| ZenMlClientError::Api(format!("{:?}", error)))?;
        let client = ZenMLWorkspaceClient::from_url_and_token(workspace_url, response.access_token);
        let info = client.server_info().await?;
        if info.pro_workspace_id.flatten().is_none() {
            return Err(ZenMlClientError::Api("Workspace ID not found".to_string()));
        }
        Ok(client)
    }
}
