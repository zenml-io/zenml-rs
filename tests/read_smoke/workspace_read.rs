//! Generated read-only smoke tests for the workspace API.
//!
//! Regenerate with: cargo run --manifest-path generator/Cargo.toml --bin generate_tests
//! Do not edit by hand.

use crate::common;
use zenml_client::workspace::models as workspace_models;

/// Calls [`zenml_client::ZenMLWorkspaceClient::get_api_key`] ([`get_api_key_api_v1_service_accounts_service_account_id_api_keys_api_key_name_or_id_get`]).
#[test]
fn get_api_key() {
    common::run(async {
        let ctx = common::context().await;
        let service_account_id = common::require("ZENML_TEST_SERVICE_ACCOUNT_ID");
        let api_key_name_or_id = common::require("ZENML_TEST_API_KEY_ID");
        common::throttle().await;
        ctx.workspace
            .get_api_key(&service_account_id, &api_key_name_or_id, Default::default())
            .await
            .expect("get_api_key failed");
    });
}

/// Calls [`zenml_client::ZenMLWorkspaceClient::get_service_account`] ([`get_service_account_api_v1_service_accounts_service_account_name_or_id_get`]).
#[test]
fn get_service_account() {
    common::run(async {
        let ctx = common::context().await;
        let service_account_name_or_id = common::require("ZENML_TEST_SERVICE_ACCOUNT_ID");
        common::throttle().await;
        ctx.workspace
            .get_service_account(&service_account_name_or_id, Default::default())
            .await
            .expect("get_service_account failed");
    });
}

/// Calls [`zenml_client::ZenMLWorkspaceClient::list_api_keys`] ([`list_api_keys_api_v1_service_accounts_service_account_id_api_keys_get`]).
#[test]
fn list_api_keys() {
    common::run(async {
        let ctx = common::context().await;
        let service_account_id = common::require("ZENML_TEST_SERVICE_ACCOUNT_ID");
        common::throttle().await;
        ctx.workspace
            .list_api_keys(&service_account_id, Default::default())
            .await
            .expect("list_api_keys failed");
    });
}

/// Calls [`zenml_client::ZenMLWorkspaceClient::list_service_accounts`] ([`list_service_accounts_api_v1_service_accounts_get`]).
#[test]
fn list_service_accounts() {
    common::run(async {
        let ctx = common::context().await;
        common::throttle().await;
        ctx.workspace
            .list_service_accounts(Default::default())
            .await
            .expect("list_service_accounts failed");
    });
}

/// Calls [`zenml_client::ZenMLWorkspaceClient::download_artifact_data`] ([`download_artifact_data_api_v1_artifact_versions_artifact_version_id_data_get`]).
#[test]
fn download_artifact_data() {
    common::run(async {
        let ctx = common::context().await;
        let artifact_version_id = common::require("ZENML_TEST_ARTIFACT_VERSION_ID");
        let token = common::require("ZENML_TEST_TOKEN");
        common::throttle().await;
        ctx.workspace
            .download_artifact_data(&artifact_version_id, &token)
            .await
            .expect("download_artifact_data failed");
    });
}

/// Calls [`zenml_client::ZenMLWorkspaceClient::get_artifact_download_token`] ([`get_artifact_download_token_api_v1_artifact_versions_artifact_version_id_download_token_get`]).
#[test]
fn get_artifact_download_token() {
    common::run(async {
        let ctx = common::context().await;
        let artifact_version_id = common::require("ZENML_TEST_ARTIFACT_VERSION_ID");
        common::throttle().await;
        ctx.workspace
            .get_artifact_download_token(&artifact_version_id)
            .await
            .expect("get_artifact_download_token failed");
    });
}

/// Calls [`zenml_client::ZenMLWorkspaceClient::get_artifact_version`] ([`get_artifact_version_api_v1_artifact_versions_artifact_version_id_get`]).
#[test]
fn get_artifact_version() {
    common::run(async {
        let ctx = common::context().await;
        let artifact_version_id = common::require("ZENML_TEST_ARTIFACT_VERSION_ID");
        common::throttle().await;
        ctx.workspace
            .get_artifact_version(&artifact_version_id, Default::default())
            .await
            .expect("get_artifact_version failed");
    });
}

/// Calls [`zenml_client::ZenMLWorkspaceClient::get_artifact_visualization`] ([`get_artifact_visualization_api_v1_artifact_versions_artifact_version_id_visualize_get`]).
#[test]
fn get_artifact_visualization() {
    common::run(async {
        let ctx = common::context().await;
        let artifact_version_id = common::require("ZENML_TEST_ARTIFACT_VERSION_ID");
        common::throttle().await;
        ctx.workspace
            .get_artifact_visualization(&artifact_version_id, Default::default())
            .await
            .expect("get_artifact_visualization failed");
    });
}

/// Calls [`zenml_client::ZenMLWorkspaceClient::list_artifact_versions`] ([`list_artifact_versions_api_v1_artifact_versions_get`]).
#[test]
fn list_artifact_versions() {
    common::run(async {
        let ctx = common::context().await;
        let project = common::require("ZENML_TEST_PROJECT");
        common::throttle().await;
        ctx.workspace
            .list_artifact_versions(zenml_client::workspace::ListArtifactVersionsOptions {
                project: Some(workspace_models::Project::new(project)),
                ..Default::default()
            })
            .await
            .expect("list_artifact_versions failed");
    });
}

/// Calls [`zenml_client::ZenMLWorkspaceClient::get_artifact`] ([`get_artifact_api_v1_artifacts_artifact_id_get`]).
#[test]
fn get_artifact() {
    common::run(async {
        let ctx = common::context().await;
        let artifact_id = common::require("ZENML_TEST_ARTIFACT_ID");
        common::throttle().await;
        ctx.workspace
            .get_artifact(&artifact_id, Default::default())
            .await
            .expect("get_artifact failed");
    });
}

/// Calls [`zenml_client::ZenMLWorkspaceClient::list_artifacts`] ([`list_artifacts_api_v1_artifacts_get`]).
#[test]
fn list_artifacts() {
    common::run(async {
        let ctx = common::context().await;
        let project = common::require("ZENML_TEST_PROJECT");
        common::throttle().await;
        ctx.workspace
            .list_artifacts(zenml_client::workspace::ListArtifactsOptions {
                project: Some(workspace_models::Project::new(project)),
                ..Default::default()
            })
            .await
            .expect("list_artifacts failed");
    });
}

/// Calls [`zenml_client::ZenMLWorkspaceClient::api_token`] ([`api_token_api_v1_api_token_get`]).
#[test]
fn api_token() {
    common::run(async {
        let ctx = common::context().await;
        let schedule_id = common::require("ZENML_TEST_SCHEDULE_ID");
        let pipeline_run_id = common::require("ZENML_TEST_PIPELINE_RUN_ID");
        let deployment_id = common::require("ZENML_TEST_DEPLOYMENT_ID");
        common::throttle().await;
        ctx.workspace
            .api_token(zenml_client::workspace::ApiTokenOptions {
                schedule_id: Some(schedule_id),
                pipeline_run_id: Some(pipeline_run_id),
                deployment_id: Some(deployment_id),
                ..Default::default()
            })
            .await
            .expect("api_token failed");
    });
}

/// Calls [`zenml_client::ZenMLWorkspaceClient::logout`] ([`logout_api_v1_logout_get`]).
#[test]
fn logout() {
    common::run(async {
        let ctx = common::context().await;
        common::throttle().await;
        ctx.workspace.logout().await.expect("logout failed");
    });
}

/// Calls [`zenml_client::ZenMLWorkspaceClient::get_authorization_device`] ([`get_authorization_device_api_v1_devices_device_id_get`]).
#[test]
fn get_authorization_device() {
    common::run(async {
        let ctx = common::context().await;
        let device_id = common::require("ZENML_TEST_DEVICE_ID");
        common::throttle().await;
        ctx.workspace
            .get_authorization_device(&device_id, Default::default())
            .await
            .expect("get_authorization_device failed");
    });
}

/// Calls [`zenml_client::ZenMLWorkspaceClient::list_authorized_devices`] ([`list_authorized_devices_api_v1_devices_get`]).
#[test]
fn list_authorized_devices() {
    common::run(async {
        let ctx = common::context().await;
        common::throttle().await;
        ctx.workspace
            .list_authorized_devices(Default::default())
            .await
            .expect("list_authorized_devices failed");
    });
}

/// Calls [`zenml_client::ZenMLWorkspaceClient::get_build`] ([`get_build_api_v1_pipeline_builds_build_id_get`]).
#[test]
fn get_build() {
    common::run(async {
        let ctx = common::context().await;
        let build_id = common::require("ZENML_TEST_BUILD_ID");
        common::throttle().await;
        ctx.workspace
            .get_build(&build_id, Default::default())
            .await
            .expect("get_build failed");
    });
}

/// Calls [`zenml_client::ZenMLWorkspaceClient::list_builds`] ([`list_builds_api_v1_pipeline_builds_get`]).
#[test]
fn list_builds() {
    common::run(async {
        let ctx = common::context().await;
        let project = common::require("ZENML_TEST_PROJECT");
        common::throttle().await;
        ctx.workspace
            .list_builds(zenml_client::workspace::ListBuildsOptions {
                project: Some(workspace_models::Project::new(project)),
                ..Default::default()
            })
            .await
            .expect("list_builds failed");
    });
}

/// Calls [`zenml_client::ZenMLWorkspaceClient::get_code_repository`] ([`get_code_repository_api_v1_code_repositories_code_repository_id_get`]).
#[test]
fn get_code_repository() {
    common::run(async {
        let ctx = common::context().await;
        let code_repository_id = common::require("ZENML_TEST_CODE_REPOSITORY_ID");
        common::throttle().await;
        ctx.workspace
            .get_code_repository(&code_repository_id, Default::default())
            .await
            .expect("get_code_repository failed");
    });
}

/// Calls [`zenml_client::ZenMLWorkspaceClient::list_code_repositories`] ([`list_code_repositories_api_v1_code_repositories_get`]).
#[test]
fn list_code_repositories() {
    common::run(async {
        let ctx = common::context().await;
        let project = common::require("ZENML_TEST_PROJECT");
        common::throttle().await;
        ctx.workspace
            .list_code_repositories(zenml_client::workspace::ListCodeRepositoriesOptions {
                project: Some(workspace_models::Project::new(project)),
                ..Default::default()
            })
            .await
            .expect("list_code_repositories failed");
    });
}

/// Calls [`zenml_client::ZenMLWorkspaceClient::get_curated_visualization`] ([`get_curated_visualization_api_v1_curated_visualizations_visualization_id_get`]).
#[test]
fn get_curated_visualization() {
    common::run(async {
        let ctx = common::context().await;
        let visualization_id = common::require("ZENML_TEST_VISUALIZATION_ID");
        common::throttle().await;
        ctx.workspace
            .get_curated_visualization(&visualization_id, Default::default())
            .await
            .expect("get_curated_visualization failed");
    });
}

/// Calls [`zenml_client::ZenMLWorkspaceClient::health_health_get`] ([`health_health_get`]).
#[test]
fn health_health_get() {
    common::run(async {
        let ctx = common::context().await;
        common::throttle().await;
        ctx.workspace
            .health_health_get()
            .await
            .expect("health_health_get failed");
    });
}

/// Calls [`zenml_client::ZenMLWorkspaceClient::ready_ready_get`] ([`ready_ready_get`]).
#[test]
fn ready_ready_get() {
    common::run(async {
        let ctx = common::context().await;
        common::throttle().await;
        ctx.workspace
            .ready_ready_get()
            .await
            .expect("ready_ready_get failed");
    });
}

/// Calls [`zenml_client::ZenMLWorkspaceClient::get_deployment`] ([`get_deployment_api_v1_deployments_deployment_id_get`]).
#[test]
fn get_deployment() {
    common::run(async {
        let ctx = common::context().await;
        let deployment_id = common::require("ZENML_TEST_DEPLOYMENT_ID");
        common::throttle().await;
        ctx.workspace
            .get_deployment(&deployment_id, Default::default())
            .await
            .expect("get_deployment failed");
    });
}

/// Calls [`zenml_client::ZenMLWorkspaceClient::list_deployments`] ([`list_deployments_api_v1_deployments_get`]).
#[test]
fn list_deployments() {
    common::run(async {
        let ctx = common::context().await;
        let project = common::require("ZENML_TEST_PROJECT");
        common::throttle().await;
        ctx.workspace
            .list_deployments(zenml_client::workspace::ListDeploymentsOptions {
                project: Some(workspace_models::Project::new(project)),
                ..Default::default()
            })
            .await
            .expect("list_deployments failed");
    });
}

/// Calls [`zenml_client::ZenMLWorkspaceClient::get_flavor`] ([`get_flavor_api_v1_flavors_flavor_id_get`]).
#[test]
fn get_flavor() {
    common::run(async {
        let ctx = common::context().await;
        let flavor_id = common::require("ZENML_TEST_FLAVOR_ID");
        common::throttle().await;
        ctx.workspace
            .get_flavor(&flavor_id, Default::default())
            .await
            .expect("get_flavor failed");
    });
}

/// Calls [`zenml_client::ZenMLWorkspaceClient::list_flavors`] ([`list_flavors_api_v1_flavors_get`]).
#[test]
fn list_flavors() {
    common::run(async {
        let ctx = common::context().await;
        common::throttle().await;
        ctx.workspace
            .list_flavors(Default::default())
            .await
            .expect("list_flavors failed");
    });
}

/// Calls [`zenml_client::ZenMLWorkspaceClient::get_hook_invocation`] ([`get_hook_invocation_api_v1_hook_invocations_hook_invocation_id_get`]).
#[test]
fn get_hook_invocation() {
    common::run(async {
        let ctx = common::context().await;
        let hook_invocation_id = common::require("ZENML_TEST_HOOK_INVOCATION_ID");
        common::throttle().await;
        ctx.workspace
            .get_hook_invocation(&hook_invocation_id, Default::default())
            .await
            .expect("get_hook_invocation failed");
    });
}

/// Calls [`zenml_client::ZenMLWorkspaceClient::list_hook_invocations`] ([`list_hook_invocations_api_v1_hook_invocations_get`]).
#[test]
fn list_hook_invocations() {
    common::run(async {
        let ctx = common::context().await;
        let project = common::require("ZENML_TEST_PROJECT");
        common::throttle().await;
        ctx.workspace
            .list_hook_invocations(zenml_client::workspace::ListHookInvocationsOptions {
                project: Some(workspace_models::Project::new(project)),
                ..Default::default()
            })
            .await
            .expect("list_hook_invocations failed");
    });
}

/// Calls [`zenml_client::ZenMLWorkspaceClient::get_logs`] ([`get_logs_api_v1_logs_logs_id_get`]).
#[test]
fn get_logs() {
    common::run(async {
        let ctx = common::context().await;
        let logs_id = common::require("ZENML_TEST_LOGS_ID");
        common::throttle().await;
        ctx.workspace
            .get_logs(&logs_id, Default::default())
            .await
            .expect("get_logs failed");
    });
}

/// Calls [`zenml_client::ZenMLWorkspaceClient::list_model_version_artifact_links`] ([`list_model_version_artifact_links_api_v1_model_version_artifacts_get`]).
#[test]
fn list_model_version_artifact_links() {
    common::run(async {
        let ctx = common::context().await;
        common::throttle().await;
        ctx.workspace
            .list_model_version_artifact_links(Default::default())
            .await
            .expect("list_model_version_artifact_links failed");
    });
}

/// Calls [`zenml_client::ZenMLWorkspaceClient::list_model_version_pipeline_run_links`] ([`list_model_version_pipeline_run_links_api_v1_model_version_pipeline_runs_get`]).
#[test]
fn list_model_version_pipeline_run_links() {
    common::run(async {
        let ctx = common::context().await;
        common::throttle().await;
        ctx.workspace
            .list_model_version_pipeline_run_links(Default::default())
            .await
            .expect("list_model_version_pipeline_run_links failed");
    });
}

/// Calls [`zenml_client::ZenMLWorkspaceClient::get_model_version`] ([`get_model_version_api_v1_model_versions_model_version_id_get`]).
#[test]
fn get_model_version() {
    common::run(async {
        let ctx = common::context().await;
        let model_version_id = common::require("ZENML_TEST_MODEL_VERSION_ID");
        common::throttle().await;
        ctx.workspace
            .get_model_version(&model_version_id, Default::default())
            .await
            .expect("get_model_version failed");
    });
}

/// Calls [`zenml_client::ZenMLWorkspaceClient::list_model_versions`] ([`list_model_versions_api_v1_model_versions_get`]).
#[test]
fn list_model_versions() {
    common::run(async {
        let ctx = common::context().await;
        let project = common::require("ZENML_TEST_PROJECT");
        common::throttle().await;
        ctx.workspace
            .list_model_versions(zenml_client::workspace::ListModelVersionsOptions {
                project: Some(workspace_models::Project::new(project)),
                ..Default::default()
            })
            .await
            .expect("list_model_versions failed");
    });
}

/// Calls [`zenml_client::ZenMLWorkspaceClient::get_model`] ([`get_model_api_v1_models_model_id_get`]).
#[test]
fn get_model() {
    common::run(async {
        let ctx = common::context().await;
        let model_id = common::require("ZENML_TEST_MODEL_ID");
        common::throttle().await;
        ctx.workspace
            .get_model(&model_id, Default::default())
            .await
            .expect("get_model failed");
    });
}

/// Calls [`zenml_client::ZenMLWorkspaceClient::list_models`] ([`list_models_api_v1_models_get`]).
#[test]
fn list_models() {
    common::run(async {
        let ctx = common::context().await;
        let project = common::require("ZENML_TEST_PROJECT");
        common::throttle().await;
        ctx.workspace
            .list_models(zenml_client::workspace::ListModelsOptions {
                project: Some(workspace_models::Project::new(project)),
                ..Default::default()
            })
            .await
            .expect("list_models failed");
    });
}

/// Calls [`zenml_client::ZenMLWorkspaceClient::get_pipeline`] ([`get_pipeline_api_v1_pipelines_pipeline_id_get`]).
#[test]
fn get_pipeline() {
    common::run(async {
        let ctx = common::context().await;
        let pipeline_id = common::require("ZENML_TEST_PIPELINE_ID");
        common::throttle().await;
        ctx.workspace
            .get_pipeline(&pipeline_id, Default::default())
            .await
            .expect("get_pipeline failed");
    });
}

/// Calls [`zenml_client::ZenMLWorkspaceClient::list_pipelines`] ([`list_pipelines_api_v1_pipelines_get`]).
#[test]
fn list_pipelines() {
    common::run(async {
        let ctx = common::context().await;
        let project = common::require("ZENML_TEST_PROJECT");
        common::throttle().await;
        ctx.workspace
            .list_pipelines(zenml_client::workspace::ListPipelinesOptions {
                project: Some(workspace_models::Project::new(project)),
                ..Default::default()
            })
            .await
            .expect("list_pipelines failed");
    });
}

/// Calls [`zenml_client::ZenMLWorkspaceClient::get_project`] ([`get_project_api_v1_projects_project_name_or_id_get`]).
#[test]
fn get_project() {
    common::run(async {
        let ctx = common::context().await;
        let project_name_or_id = common::require("ZENML_TEST_PROJECT_ID");
        common::throttle().await;
        ctx.workspace
            .get_project(&project_name_or_id, Default::default())
            .await
            .expect("get_project failed");
    });
}

/// Calls [`zenml_client::ZenMLWorkspaceClient::get_project_statistics`] ([`get_project_statistics_api_v1_projects_project_name_or_id_statistics_get`]).
#[test]
fn get_project_statistics() {
    common::run(async {
        let ctx = common::context().await;
        let project_name_or_id = common::require("ZENML_TEST_PROJECT_ID");
        common::throttle().await;
        ctx.workspace
            .get_project_statistics(&project_name_or_id)
            .await
            .expect("get_project_statistics failed");
    });
}

/// Calls [`zenml_client::ZenMLWorkspaceClient::list_projects`] ([`list_projects_api_v1_projects_get`]).
#[test]
fn list_projects() {
    common::run(async {
        let ctx = common::context().await;
        common::throttle().await;
        ctx.workspace
            .list_projects(Default::default())
            .await
            .expect("list_projects failed");
    });
}

/// Calls [`zenml_client::ZenMLWorkspaceClient::get_resource_pool_subject_policy`] ([`get_resource_pool_subject_policy_api_v1_resource_pool_subject_policies_policy_id_get`]).
#[test]
fn get_resource_pool_subject_policy() {
    common::run(async {
        let ctx = common::context().await;
        let policy_id = common::require("ZENML_TEST_POLICY_ID");
        common::throttle().await;
        ctx.workspace
            .get_resource_pool_subject_policy(&policy_id, Default::default())
            .await
            .expect("get_resource_pool_subject_policy failed");
    });
}

/// Calls [`zenml_client::ZenMLWorkspaceClient::list_resource_pool_subject_policies`] ([`list_resource_pool_subject_policies_api_v1_resource_pool_subject_policies_get`]).
#[test]
fn list_resource_pool_subject_policies() {
    common::run(async {
        let ctx = common::context().await;
        common::throttle().await;
        ctx.workspace
            .list_resource_pool_subject_policies(Default::default())
            .await
            .expect("list_resource_pool_subject_policies failed");
    });
}

/// Calls [`zenml_client::ZenMLWorkspaceClient::get_resource_pool`] ([`get_resource_pool_api_v1_resource_pools_resource_pool_id_get`]).
#[test]
fn get_resource_pool() {
    common::run(async {
        let ctx = common::context().await;
        let resource_pool_id = common::require("ZENML_TEST_RESOURCE_POOL_ID");
        common::throttle().await;
        ctx.workspace
            .get_resource_pool(&resource_pool_id, Default::default())
            .await
            .expect("get_resource_pool failed");
    });
}

/// Calls [`zenml_client::ZenMLWorkspaceClient::list_resource_pools`] ([`list_resource_pools_api_v1_resource_pools_get`]).
#[test]
fn list_resource_pools() {
    common::run(async {
        let ctx = common::context().await;
        common::throttle().await;
        ctx.workspace
            .list_resource_pools(Default::default())
            .await
            .expect("list_resource_pools failed");
    });
}

/// Calls [`zenml_client::ZenMLWorkspaceClient::get_resource_request`] ([`get_resource_request_api_v1_resource_requests_resource_request_id_get`]).
#[test]
fn get_resource_request() {
    common::run(async {
        let ctx = common::context().await;
        let resource_request_id = common::require("ZENML_TEST_RESOURCE_REQUEST_ID");
        common::throttle().await;
        ctx.workspace
            .get_resource_request(&resource_request_id, Default::default())
            .await
            .expect("get_resource_request failed");
    });
}

/// Calls [`zenml_client::ZenMLWorkspaceClient::list_resource_requests`] ([`list_resource_requests_api_v1_resource_requests_get`]).
#[test]
fn list_resource_requests() {
    common::run(async {
        let ctx = common::context().await;
        common::throttle().await;
        ctx.workspace
            .list_resource_requests(Default::default())
            .await
            .expect("list_resource_requests failed");
    });
}

/// Calls [`zenml_client::ZenMLWorkspaceClient::get_run_wait_condition`] ([`get_run_wait_condition_api_v1_run_wait_conditions_run_wait_condition_id_get`]).
#[test]
fn get_run_wait_condition() {
    common::run(async {
        let ctx = common::context().await;
        let run_wait_condition_id = common::require("ZENML_TEST_RUN_WAIT_CONDITION_ID");
        common::throttle().await;
        ctx.workspace
            .get_run_wait_condition(&run_wait_condition_id, Default::default())
            .await
            .expect("get_run_wait_condition failed");
    });
}

/// Calls [`zenml_client::ZenMLWorkspaceClient::list_wait_conditions`] ([`list_wait_conditions_api_v1_run_wait_conditions_get`]).
#[test]
fn list_wait_conditions() {
    common::run(async {
        let ctx = common::context().await;
        let project = common::require("ZENML_TEST_PROJECT");
        common::throttle().await;
        ctx.workspace
            .list_wait_conditions(zenml_client::workspace::ListWaitConditionsOptions {
                project: Some(workspace_models::Project::new(project)),
                ..Default::default()
            })
            .await
            .expect("list_wait_conditions failed");
    });
}

/// Calls [`zenml_client::ZenMLWorkspaceClient::get_pipeline_configuration`] ([`get_pipeline_configuration_api_v1_runs_run_id_pipeline_configuration_get`]).
#[test]
fn get_pipeline_configuration() {
    common::run(async {
        let ctx = common::context().await;
        let run_id = common::require("ZENML_TEST_RUN_ID");
        common::throttle().await;
        ctx.workspace
            .get_pipeline_configuration(&run_id)
            .await
            .expect("get_pipeline_configuration failed");
    });
}

/// Calls [`zenml_client::ZenMLWorkspaceClient::get_run`] ([`get_run_api_v1_runs_run_id_get`]).
#[test]
fn get_run() {
    common::run(async {
        let ctx = common::context().await;
        let run_id = common::require("ZENML_TEST_RUN_ID");
        common::throttle().await;
        ctx.workspace
            .get_run(&run_id, Default::default())
            .await
            .expect("get_run failed");
    });
}

/// Calls [`zenml_client::ZenMLWorkspaceClient::get_run_dag`] ([`get_run_dag_api_v1_runs_run_id_dag_get`]).
#[test]
fn get_run_dag() {
    common::run(async {
        let ctx = common::context().await;
        let run_id = common::require("ZENML_TEST_RUN_ID");
        common::throttle().await;
        ctx.workspace
            .get_run_dag(&run_id, Default::default())
            .await
            .expect("get_run_dag failed");
    });
}

/// Calls [`zenml_client::ZenMLWorkspaceClient::get_run_status`] ([`get_run_status_api_v1_runs_run_id_status_get`]).
#[test]
fn get_run_status() {
    common::run(async {
        let ctx = common::context().await;
        let run_id = common::require("ZENML_TEST_RUN_ID");
        common::throttle().await;
        ctx.workspace
            .get_run_status(&run_id)
            .await
            .expect("get_run_status failed");
    });
}

/// Calls [`zenml_client::ZenMLWorkspaceClient::get_run_steps`] ([`get_run_steps_api_v1_runs_run_id_steps_get`]).
#[test]
fn get_run_steps() {
    common::run(async {
        let ctx = common::context().await;
        let run_id = common::require("ZENML_TEST_RUN_ID");
        let project = common::require("ZENML_TEST_PROJECT");
        let pipeline_run_id = common::require("ZENML_TEST_PIPELINE_RUN_ID");
        let snapshot_id = common::require("ZENML_TEST_SNAPSHOT_ID");
        let original_step_run_id = common::require("ZENML_TEST_ORIGINAL_STEP_RUN_ID");
        let model_version_id = common::require("ZENML_TEST_MODEL_VERSION_ID");
        common::throttle().await;
        ctx.workspace
            .get_run_steps(
                &run_id,
                zenml_client::workspace::GetRunStepsOptions {
                    project: Some(project),
                    pipeline_run_id: Some(pipeline_run_id),
                    snapshot_id: Some(snapshot_id),
                    original_step_run_id: Some(original_step_run_id),
                    model_version_id: Some(model_version_id),
                    ..Default::default()
                },
            )
            .await
            .expect("get_run_steps failed");
    });
}

/// Calls [`zenml_client::ZenMLWorkspaceClient::list_runs`] ([`list_runs_api_v1_runs_get`]).
#[test]
fn list_runs() {
    common::run(async {
        let ctx = common::context().await;
        let project = common::require("ZENML_TEST_PROJECT");
        common::throttle().await;
        ctx.workspace
            .list_runs(zenml_client::workspace::ListRunsOptions {
                project: Some(workspace_models::Project::new(project)),
                ..Default::default()
            })
            .await
            .expect("list_runs failed");
    });
}

/// Calls [`zenml_client::ZenMLWorkspaceClient::run_logs`] ([`run_logs_api_v1_runs_run_id_logs_get`]).
#[test]
fn run_logs() {
    common::run(async {
        let ctx = common::context().await;
        let run_id = common::require("ZENML_TEST_RUN_ID");
        common::throttle().await;
        ctx.workspace
            .run_logs(
                &run_id,
                zenml_client::workspace::RunLogsOptions {
                    source: Some("runner".to_string()),
                    ..Default::default()
                },
            )
            .await
            .expect("run_logs failed");
    });
}

/// Calls [`zenml_client::ZenMLWorkspaceClient::stream_run_events`] ([`stream_run_events_api_v1_runs_pipeline_run_id_events_stream_get`]).
#[test]
fn stream_run_events() {
    common::run(async {
        let ctx = common::context().await;
        let pipeline_run_id = common::require("ZENML_TEST_PIPELINE_RUN_ID");
        let last_event_id = common::require("ZENML_TEST_LAST_EVENT_ID");
        common::throttle().await;
        ctx.workspace
            .stream_run_events(
                &pipeline_run_id,
                zenml_client::workspace::StreamRunEventsOptions {
                    last_event_id: Some(last_event_id),
                    ..Default::default()
                },
            )
            .await
            .expect("stream_run_events failed");
    });
}

/// Calls [`zenml_client::ZenMLWorkspaceClient::get_schedule`] ([`get_schedule_api_v1_schedules_schedule_id_get`]).
#[test]
fn get_schedule() {
    common::run(async {
        let ctx = common::context().await;
        let schedule_id = common::require("ZENML_TEST_SCHEDULE_ID");
        common::throttle().await;
        ctx.workspace
            .get_schedule(&schedule_id, Default::default())
            .await
            .expect("get_schedule failed");
    });
}

/// Calls [`zenml_client::ZenMLWorkspaceClient::list_schedules`] ([`list_schedules_api_v1_schedules_get`]).
#[test]
fn list_schedules() {
    common::run(async {
        let ctx = common::context().await;
        let project = common::require("ZENML_TEST_PROJECT");
        common::throttle().await;
        ctx.workspace
            .list_schedules(zenml_client::workspace::ListSchedulesOptions {
                project: Some(workspace_models::Project::new(project)),
                ..Default::default()
            })
            .await
            .expect("list_schedules failed");
    });
}

/// Calls [`zenml_client::ZenMLWorkspaceClient::get_secret`] ([`get_secret_api_v1_secrets_secret_id_get`]).
#[test]
fn get_secret() {
    common::run(async {
        let ctx = common::context().await;
        let secret_id = common::require("ZENML_TEST_SECRET_ID");
        common::throttle().await;
        ctx.workspace
            .get_secret(&secret_id, Default::default())
            .await
            .expect("get_secret failed");
    });
}

/// Calls [`zenml_client::ZenMLWorkspaceClient::list_secrets`] ([`list_secrets_api_v1_secrets_get`]).
#[test]
fn list_secrets() {
    common::run(async {
        let ctx = common::context().await;
        common::throttle().await;
        ctx.workspace
            .list_secrets(Default::default())
            .await
            .expect("list_secrets failed");
    });
}

/// Calls [`zenml_client::ZenMLWorkspaceClient::get_onboarding_state`] ([`get_onboarding_state_api_v1_onboarding_state_get`]).
#[test]
fn get_onboarding_state() {
    common::run(async {
        let ctx = common::context().await;
        common::throttle().await;
        ctx.workspace
            .get_onboarding_state()
            .await
            .expect("get_onboarding_state failed");
    });
}

/// Calls [`zenml_client::ZenMLWorkspaceClient::get_server_statistics`] ([`get_server_statistics_api_v1_statistics_get`]).
#[test]
fn get_server_statistics() {
    common::run(async {
        let ctx = common::context().await;
        common::throttle().await;
        ctx.workspace
            .get_server_statistics()
            .await
            .expect("get_server_statistics failed");
    });
}

/// Calls [`zenml_client::ZenMLWorkspaceClient::server_info`] ([`server_info_api_v1_info_get`]).
#[test]
fn server_info() {
    common::run(async {
        let ctx = common::context().await;
        common::throttle().await;
        ctx.workspace
            .server_info()
            .await
            .expect("server_info failed");
    });
}

/// Calls [`zenml_client::ZenMLWorkspaceClient::server_load_info`] ([`server_load_info_api_v1_load_info_get`]).
#[test]
fn server_load_info() {
    common::run(async {
        let ctx = common::context().await;
        common::throttle().await;
        ctx.workspace
            .server_load_info()
            .await
            .expect("server_load_info failed");
    });
}

/// Calls [`zenml_client::ZenMLWorkspaceClient::version`] ([`version_api_v1_version_get`]).
#[test]
fn version() {
    common::run(async {
        let ctx = common::context().await;
        common::throttle().await;
        ctx.workspace.version().await.expect("version failed");
    });
}

/// Calls [`zenml_client::ZenMLWorkspaceClient::get_service_connector`] ([`get_service_connector_api_v1_service_connectors_connector_id_get`]).
#[test]
fn get_service_connector() {
    common::run(async {
        let ctx = common::context().await;
        let connector_id = common::require("ZENML_TEST_CONNECTOR_ID");
        common::throttle().await;
        ctx.workspace
            .get_service_connector(&connector_id, Default::default())
            .await
            .expect("get_service_connector failed");
    });
}

/// Calls [`zenml_client::ZenMLWorkspaceClient::get_service_connector_client`] ([`get_service_connector_client_api_v1_service_connectors_connector_id_client_get`]).
#[test]
fn get_service_connector_client() {
    common::run(async {
        let ctx = common::context().await;
        let connector_id = common::require("ZENML_TEST_CONNECTOR_ID");
        let resource_type = common::require("ZENML_TEST_RESOURCE_TYPE");
        let resource_id = common::require("ZENML_TEST_RESOURCE_ID");
        common::throttle().await;
        ctx.workspace
            .get_service_connector_client(
                &connector_id,
                zenml_client::workspace::GetServiceConnectorClientOptions {
                    resource_type: Some(resource_type),
                    resource_id: Some(resource_id),
                    ..Default::default()
                },
            )
            .await
            .expect("get_service_connector_client failed");
    });
}

/// Calls [`zenml_client::ZenMLWorkspaceClient::get_service_connector_type`] ([`get_service_connector_type_api_v1_service_connector_types_connector_type_get`]).
#[test]
fn get_service_connector_type() {
    common::run(async {
        let ctx = common::context().await;
        let connector_type = common::require("ZENML_TEST_CONNECTOR_TYPE");
        common::throttle().await;
        ctx.workspace
            .get_service_connector_type(&connector_type)
            .await
            .expect("get_service_connector_type failed");
    });
}

/// Calls [`zenml_client::ZenMLWorkspaceClient::list_service_connector_resources`] ([`list_service_connector_resources_api_v1_service_connectors_resources_get`]).
#[test]
fn list_service_connector_resources() {
    common::run(async {
        let ctx = common::context().await;
        common::throttle().await;
        ctx.workspace
            .list_service_connector_resources(Default::default())
            .await
            .expect("list_service_connector_resources failed");
    });
}

/// Calls [`zenml_client::ZenMLWorkspaceClient::list_service_connector_types`] ([`list_service_connector_types_api_v1_service_connector_types_get`]).
#[test]
fn list_service_connector_types() {
    common::run(async {
        let ctx = common::context().await;
        common::throttle().await;
        ctx.workspace
            .list_service_connector_types(Default::default())
            .await
            .expect("list_service_connector_types failed");
    });
}

/// Calls [`zenml_client::ZenMLWorkspaceClient::list_service_connectors`] ([`list_service_connectors_api_v1_service_connectors_get`]).
#[test]
fn list_service_connectors() {
    common::run(async {
        let ctx = common::context().await;
        common::throttle().await;
        ctx.workspace
            .list_service_connectors(Default::default())
            .await
            .expect("list_service_connectors failed");
    });
}

/// Calls [`zenml_client::ZenMLWorkspaceClient::get_service`] ([`get_service_api_v1_services_service_id_get`]).
#[test]
fn get_service() {
    common::run(async {
        let ctx = common::context().await;
        let service_id = common::require("ZENML_TEST_SERVICE_ID");
        common::throttle().await;
        ctx.workspace
            .get_service(&service_id, Default::default())
            .await
            .expect("get_service failed");
    });
}

/// Calls [`zenml_client::ZenMLWorkspaceClient::list_services`] ([`list_services_api_v1_services_get`]).
#[test]
fn list_services() {
    common::run(async {
        let ctx = common::context().await;
        let project = common::require("ZENML_TEST_PROJECT");
        common::throttle().await;
        ctx.workspace
            .list_services(zenml_client::workspace::ListServicesOptions {
                project: Some(workspace_models::Project::new(project)),
                ..Default::default()
            })
            .await
            .expect("list_services failed");
    });
}

/// Calls [`zenml_client::ZenMLWorkspaceClient::download_snapshot_code`] ([`download_snapshot_code_api_v1_pipeline_snapshots_snapshot_id_code_get`]).
#[test]
fn download_snapshot_code() {
    common::run(async {
        let ctx = common::context().await;
        let snapshot_id = common::require("ZENML_TEST_SNAPSHOT_ID");
        let token = common::require("ZENML_TEST_TOKEN");
        common::throttle().await;
        ctx.workspace
            .download_snapshot_code(&snapshot_id, &token)
            .await
            .expect("download_snapshot_code failed");
    });
}

/// Calls [`zenml_client::ZenMLWorkspaceClient::get_pipeline_snapshot`] ([`get_pipeline_snapshot_api_v1_pipeline_snapshots_snapshot_id_get`]).
#[test]
fn get_pipeline_snapshot() {
    common::run(async {
        let ctx = common::context().await;
        let snapshot_id = common::require("ZENML_TEST_SNAPSHOT_ID");
        common::throttle().await;
        ctx.workspace
            .get_pipeline_snapshot(&snapshot_id, Default::default())
            .await
            .expect("get_pipeline_snapshot failed");
    });
}

/// Calls [`zenml_client::ZenMLWorkspaceClient::get_snapshot_code_download_token`] ([`get_snapshot_code_download_token_api_v1_pipeline_snapshots_snapshot_id_download_token_get`]).
#[test]
fn get_snapshot_code_download_token() {
    common::run(async {
        let ctx = common::context().await;
        let snapshot_id = common::require("ZENML_TEST_SNAPSHOT_ID");
        common::throttle().await;
        ctx.workspace
            .get_snapshot_code_download_token(&snapshot_id)
            .await
            .expect("get_snapshot_code_download_token failed");
    });
}

/// Calls [`zenml_client::ZenMLWorkspaceClient::list_pipeline_snapshots`] ([`list_pipeline_snapshots_api_v1_pipeline_snapshots_get`]).
#[test]
fn list_pipeline_snapshots() {
    common::run(async {
        let ctx = common::context().await;
        let project = common::require("ZENML_TEST_PROJECT");
        common::throttle().await;
        ctx.workspace
            .list_pipeline_snapshots(zenml_client::workspace::ListPipelineSnapshotsOptions {
                project: Some(workspace_models::Project::new(project)),
                ..Default::default()
            })
            .await
            .expect("list_pipeline_snapshots failed");
    });
}

/// Calls [`zenml_client::ZenMLWorkspaceClient::get_stack_component`] ([`get_stack_component_api_v1_components_component_id_get`]).
#[test]
fn get_stack_component() {
    common::run(async {
        let ctx = common::context().await;
        let component_id = common::require("ZENML_TEST_COMPONENT_ID");
        common::throttle().await;
        ctx.workspace
            .get_stack_component(&component_id, Default::default())
            .await
            .expect("get_stack_component failed");
    });
}

/// Calls [`zenml_client::ZenMLWorkspaceClient::get_stack_component_types`] ([`get_stack_component_types_api_v1_component_types_get`]).
#[test]
fn get_stack_component_types() {
    common::run(async {
        let ctx = common::context().await;
        common::throttle().await;
        ctx.workspace
            .get_stack_component_types()
            .await
            .expect("get_stack_component_types failed");
    });
}

/// Calls [`zenml_client::ZenMLWorkspaceClient::list_stack_components`] ([`list_stack_components_api_v1_components_get`]).
#[test]
fn list_stack_components() {
    common::run(async {
        let ctx = common::context().await;
        common::throttle().await;
        ctx.workspace
            .list_stack_components(Default::default())
            .await
            .expect("list_stack_components failed");
    });
}

/// Calls [`zenml_client::ZenMLWorkspaceClient::get_stack`] ([`get_stack_api_v1_stacks_stack_id_get`]).
#[test]
fn get_stack() {
    common::run(async {
        let ctx = common::context().await;
        let stack_id = common::require("ZENML_TEST_STACK_ID");
        common::throttle().await;
        ctx.workspace
            .get_stack(&stack_id, Default::default())
            .await
            .expect("get_stack failed");
    });
}

/// Calls [`zenml_client::ZenMLWorkspaceClient::list_stacks`] ([`list_stacks_api_v1_stacks_get`]).
#[test]
fn list_stacks() {
    common::run(async {
        let ctx = common::context().await;
        common::throttle().await;
        ctx.workspace
            .list_stacks(Default::default())
            .await
            .expect("list_stacks failed");
    });
}

/// Calls [`zenml_client::ZenMLWorkspaceClient::get_step`] ([`get_step_api_v1_steps_step_id_get`]).
#[test]
fn get_step() {
    common::run(async {
        let ctx = common::context().await;
        let step_id = common::require("ZENML_TEST_STEP_ID");
        common::throttle().await;
        ctx.workspace
            .get_step(&step_id, Default::default())
            .await
            .expect("get_step failed");
    });
}

/// Calls [`zenml_client::ZenMLWorkspaceClient::get_step_configuration`] ([`get_step_configuration_api_v1_steps_step_id_step_configuration_get`]).
#[test]
fn get_step_configuration() {
    common::run(async {
        let ctx = common::context().await;
        let step_id = common::require("ZENML_TEST_STEP_ID");
        common::throttle().await;
        ctx.workspace
            .get_step_configuration(&step_id)
            .await
            .expect("get_step_configuration failed");
    });
}

/// Calls [`zenml_client::ZenMLWorkspaceClient::get_step_logs`] ([`get_step_logs_api_v1_steps_step_id_logs_get`]).
#[test]
fn get_step_logs() {
    common::run(async {
        let ctx = common::context().await;
        let step_id = common::require("ZENML_TEST_STEP_ID");
        let logs_id = common::require("ZENML_TEST_LOGS_ID");
        common::throttle().await;
        ctx.workspace
            .get_step_logs(
                &step_id,
                zenml_client::workspace::GetStepLogsOptions {
                    logs_id: Some(logs_id),
                    ..Default::default()
                },
            )
            .await
            .expect("get_step_logs failed");
    });
}

/// Calls [`zenml_client::ZenMLWorkspaceClient::get_step_status`] ([`get_step_status_api_v1_steps_step_id_status_get`]).
#[test]
fn get_step_status() {
    common::run(async {
        let ctx = common::context().await;
        let step_id = common::require("ZENML_TEST_STEP_ID");
        common::throttle().await;
        ctx.workspace
            .get_step_status(&step_id)
            .await
            .expect("get_step_status failed");
    });
}

/// Calls [`zenml_client::ZenMLWorkspaceClient::list_run_steps`] ([`list_run_steps_api_v1_steps_get`]).
#[test]
fn list_run_steps() {
    common::run(async {
        let ctx = common::context().await;
        let project = common::require("ZENML_TEST_PROJECT");
        common::throttle().await;
        ctx.workspace
            .list_run_steps(zenml_client::workspace::ListRunStepsOptions {
                project: Some(workspace_models::Project::new(project)),
                ..Default::default()
            })
            .await
            .expect("list_run_steps failed");
    });
}

/// Calls [`zenml_client::ZenMLWorkspaceClient::get_tag`] ([`get_tag_api_v1_tags_tag_id_get`]).
#[test]
fn get_tag() {
    common::run(async {
        let ctx = common::context().await;
        let tag_id = common::require("ZENML_TEST_TAG_ID");
        common::throttle().await;
        ctx.workspace
            .get_tag(&tag_id, Default::default())
            .await
            .expect("get_tag failed");
    });
}

/// Calls [`zenml_client::ZenMLWorkspaceClient::list_tags`] ([`list_tags_api_v1_tags_get`]).
#[test]
fn list_tags() {
    common::run(async {
        let ctx = common::context().await;
        common::throttle().await;
        ctx.workspace
            .list_tags(Default::default())
            .await
            .expect("list_tags failed");
    });
}

/// Calls [`zenml_client::ZenMLWorkspaceClient::get_trigger`] ([`get_trigger_api_v1_triggers_trigger_id_get`]).
#[test]
fn get_trigger() {
    common::run(async {
        let ctx = common::context().await;
        let trigger_id = common::require("ZENML_TEST_TRIGGER_ID");
        common::throttle().await;
        ctx.workspace
            .get_trigger(&trigger_id, Default::default())
            .await
            .expect("get_trigger failed");
    });
}

/// Calls [`zenml_client::ZenMLWorkspaceClient::list_triggers`] ([`list_triggers_api_v1_triggers_get`]).
#[test]
fn list_triggers() {
    common::run(async {
        let ctx = common::context().await;
        let project = common::require("ZENML_TEST_PROJECT");
        common::throttle().await;
        ctx.workspace
            .list_triggers(zenml_client::workspace::ListTriggersOptions {
                project: Some(workspace_models::Project::new(project)),
                ..Default::default()
            })
            .await
            .expect("list_triggers failed");
    });
}

/// Calls [`zenml_client::ZenMLWorkspaceClient::get_current_user`] ([`get_current_user_api_v1_current_user_get`]).
#[test]
fn get_current_user() {
    common::run(async {
        let ctx = common::context().await;
        common::throttle().await;
        ctx.workspace
            .get_current_user()
            .await
            .expect("get_current_user failed");
    });
}

/// Calls [`zenml_client::ZenMLWorkspaceClient::get_user`] ([`get_user_api_v1_users_user_name_or_id_get`]).
#[test]
fn get_user() {
    common::run(async {
        let ctx = common::context().await;
        let user_name_or_id = common::require("ZENML_TEST_USER_ID");
        common::throttle().await;
        ctx.workspace
            .get_user(&user_name_or_id, Default::default())
            .await
            .expect("get_user failed");
    });
}

/// Calls [`zenml_client::ZenMLWorkspaceClient::list_users`] ([`list_users_api_v1_users_get`]).
#[test]
fn list_users() {
    common::run(async {
        let ctx = common::context().await;
        common::throttle().await;
        ctx.workspace
            .list_users(Default::default())
            .await
            .expect("list_users failed");
    });
}
