# Read-only smoke tests

Generated — do not edit by hand. Regenerate with:

```bash
cargo run --manifest-path generator/Cargo.toml --bin generate_tests
```

One test per GET route, run against a live ZenML Pro instance:

```bash
cargo test
```

A test fails with a message naming the variable if something it needs
is not set. Login happens once per run; API calls are spaced out
(default 100ms) to respect server rate limits.

## Required for every test

| Variable | Purpose |
| --- | --- |
| `ZENML_TEST_API_KEY` | ZenML Pro API key used for the admin login |
| `ZENML_TEST_WORKSPACE_URL` | Workspace server URL for the workspace login |

## Optional

| Variable | Purpose |
| --- | --- |
| `ZENML_TEST_ADMIN_URL` | Admin API base-path override (default `https://cloudapi.zenml.io`) |
| `ZENML_TEST_SPACING_MS` | Milliseconds between API calls (default `100`) |

## Per-resource IDs

Each is required only by the tests listed next to it — set the ones
whose routes you want covered.

| Variable | Required by |
| --- | --- |
| `ZENML_TEST_ACTION` | admin_read::public_has_permission, admin_read::allowed_resource_ids, admin_read::has_permission |
| `ZENML_TEST_API_KEY_ID` | workspace_read::get_api_key, admin_read::get_service_account_api_key, admin_read::get_user_api_key |
| `ZENML_TEST_ARTIFACT_ID` | workspace_read::get_artifact |
| `ZENML_TEST_ARTIFACT_VERSION_ID` | workspace_read::download_artifact_data, workspace_read::get_artifact_download_token, workspace_read::get_artifact_version, workspace_read::get_artifact_visualization |
| `ZENML_TEST_BUILD_ID` | workspace_read::get_build |
| `ZENML_TEST_CODESPACE_ID` | admin_read::get_codespace_codespaces_codespace_id_get, admin_read::get_codespace_status_codespaces_codespace_id_status_get |
| `ZENML_TEST_CODE_REPOSITORY_ID` | workspace_read::get_code_repository |
| `ZENML_TEST_COMPONENT_ID` | workspace_read::get_stack_component |
| `ZENML_TEST_CONNECTOR_ID` | workspace_read::get_service_connector, workspace_read::get_service_connector_client |
| `ZENML_TEST_CONNECTOR_TYPE` | workspace_read::get_service_connector_type |
| `ZENML_TEST_DEPLOYMENT_ID` | workspace_read::api_token, workspace_read::get_deployment |
| `ZENML_TEST_DEVICE_ID` | workspace_read::get_authorization_device, admin_read::get_authorization_device_devices_device_id_or_user_code_get |
| `ZENML_TEST_FEATURE` | admin_read::get_entitlement_organizations_organization_id_entitlement_feature_get |
| `ZENML_TEST_FLAVOR_ID` | workspace_read::get_flavor |
| `ZENML_TEST_HOOK_INVOCATION_ID` | workspace_read::get_hook_invocation |
| `ZENML_TEST_INVITATION_ID` | admin_read::get_invitation |
| `ZENML_TEST_LAST_EVENT_ID` | workspace_read::stream_run_events |
| `ZENML_TEST_LOGS_ID` | workspace_read::get_logs, workspace_read::get_step_logs |
| `ZENML_TEST_MODEL_ID` | workspace_read::get_model |
| `ZENML_TEST_MODEL_VERSION_ID` | workspace_read::get_model_version, workspace_read::get_run_steps |
| `ZENML_TEST_ORGANIZATION_ID` | admin_read::get_organization, admin_read::get_organization_workspace, admin_read::get_service_account_api_key, admin_read::get_service_account, admin_read::is_org_on_trial, admin_read::list_organization_invitations, admin_read::list_organization_members, admin_read::list_organization_roles, admin_read::list_organization_teams, admin_read::list_organization_workspaces, admin_read::list_service_account_api_keys, admin_read::list_service_accounts, admin_read::get_entitlement_organizations_organization_id_entitlement_feature_get |
| `ZENML_TEST_ORGANIZATION_NAME` | admin_read::validate_organization_name |
| `ZENML_TEST_ORIGINAL_STEP_RUN_ID` | workspace_read::get_run_steps |
| `ZENML_TEST_PIPELINE_ID` | workspace_read::get_pipeline |
| `ZENML_TEST_PIPELINE_RUN_ID` | workspace_read::api_token, workspace_read::get_run_steps, workspace_read::stream_run_events |
| `ZENML_TEST_POLICY_ID` | workspace_read::get_resource_pool_subject_policy |
| `ZENML_TEST_PROJECT` | workspace_read::list_artifact_versions, workspace_read::list_artifacts, workspace_read::list_builds, workspace_read::list_code_repositories, workspace_read::list_deployments, workspace_read::list_hook_invocations, workspace_read::list_model_versions, workspace_read::list_models, workspace_read::list_pipelines, workspace_read::list_wait_conditions, workspace_read::get_run_steps, workspace_read::list_runs, workspace_read::list_schedules, workspace_read::list_services, workspace_read::list_pipeline_snapshots, workspace_read::list_run_steps, workspace_read::list_triggers |
| `ZENML_TEST_PROJECT_ID` | workspace_read::get_project, workspace_read::get_project_statistics, admin_read::list_project_members |
| `ZENML_TEST_RESOURCE` | admin_read::public_has_permission, admin_read::allowed_resource_ids, admin_read::list_resource_members |
| `ZENML_TEST_RESOURCE_ID` | workspace_read::get_service_connector_client |
| `ZENML_TEST_RESOURCE_POOL_ID` | workspace_read::get_resource_pool |
| `ZENML_TEST_RESOURCE_REQUEST_ID` | workspace_read::get_resource_request |
| `ZENML_TEST_RESOURCE_TYPE` | workspace_read::get_service_connector_client |
| `ZENML_TEST_ROLE_ID` | admin_read::get_role, admin_read::list_role_assignments, admin_read::list_role_permissions |
| `ZENML_TEST_RUN_ID` | workspace_read::get_pipeline_configuration, workspace_read::get_run, workspace_read::get_run_dag, workspace_read::get_run_status, workspace_read::get_run_steps, workspace_read::run_logs |
| `ZENML_TEST_RUN_WAIT_CONDITION_ID` | workspace_read::get_run_wait_condition |
| `ZENML_TEST_SCHEDULE_ID` | workspace_read::api_token, workspace_read::get_schedule |
| `ZENML_TEST_SECRET_ID` | workspace_read::get_secret |
| `ZENML_TEST_SERVER_ID` | admin_read::authorize_server_user_users_authorize_server_get |
| `ZENML_TEST_SERVICE_ACCOUNT_ID` | workspace_read::get_api_key, workspace_read::get_service_account, workspace_read::list_api_keys, admin_read::get_service_account_api_key, admin_read::get_service_account, admin_read::list_service_account_api_keys |
| `ZENML_TEST_SERVICE_ID` | workspace_read::get_service |
| `ZENML_TEST_SNAPSHOT_ID` | workspace_read::get_run_steps, workspace_read::download_snapshot_code, workspace_read::get_pipeline_snapshot, workspace_read::get_snapshot_code_download_token |
| `ZENML_TEST_STACK_ID` | workspace_read::get_stack |
| `ZENML_TEST_STEP_ID` | workspace_read::get_step, workspace_read::get_step_configuration, workspace_read::get_step_logs, workspace_read::get_step_status |
| `ZENML_TEST_TAG_ID` | workspace_read::get_tag |
| `ZENML_TEST_TEAM_ID` | admin_read::get_team, admin_read::list_team_members |
| `ZENML_TEST_TOKEN` | workspace_read::download_artifact_data, workspace_read::download_snapshot_code |
| `ZENML_TEST_TRIGGER_ID` | workspace_read::get_trigger |
| `ZENML_TEST_USER_ID` | workspace_read::get_user, admin_read::allowed_resource_ids, admin_read::has_permission, admin_read::get_user |
| `ZENML_TEST_VISUALIZATION_ID` | workspace_read::get_curated_visualization |
| `ZENML_TEST_WORKSPACE_ID` | admin_read::get_workspace, admin_read::list_project_members, admin_read::list_workspace_members |
| `ZENML_TEST_WORKSPACE_NAME` | admin_read::get_organization_workspace, admin_read::validate_workspace_name |
