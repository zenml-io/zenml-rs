//! Generated read-only smoke tests for the admin API.
//!
//! Regenerate with: cargo run --manifest-path generator/Cargo.toml --bin generate_tests
//! Do not edit by hand.

use crate::common;

/// Calls [`zenml_client::ZenMLAdminClient::api_token_auth_api_token_get`] ([`api_token_auth_api_token_get`]).
#[test]
fn api_token_auth_api_token_get() {
    common::run(async {
        let ctx = common::context().await;
        common::throttle().await;
        ctx.admin
            .api_token_auth_api_token_get()
            .await
            .expect("api_token_auth_api_token_get failed");
    });
}

/// Calls [`zenml_client::ZenMLAdminClient::connections_auth_connections_get`] ([`connections_auth_connections_get`]).
#[test]
fn connections_auth_connections_get() {
    common::run(async {
        let ctx = common::context().await;
        common::throttle().await;
        ctx.admin
            .connections_auth_connections_get()
            .await
            .expect("connections_auth_connections_get failed");
    });
}

/// Calls [`zenml_client::ZenMLAdminClient::get_authorization_device_devices_device_id_or_user_code_get`] ([`get_authorization_device_devices_device_id_or_user_code_get`]).
#[test]
fn get_authorization_device_devices_device_id_or_user_code_get() {
    common::run(async {
        let ctx = common::context().await;
        let device_id_or_user_code = common::require("ZENML_TEST_DEVICE_ID");
        common::throttle().await;
        ctx.admin
            .get_authorization_device_devices_device_id_or_user_code_get(&device_id_or_user_code)
            .await
            .expect("get_authorization_device_devices_device_id_or_user_code_get failed");
    });
}

/// Calls [`zenml_client::ZenMLAdminClient::list_authorized_devices_devices_get`] ([`list_authorized_devices_devices_get`]).
#[test]
fn list_authorized_devices_devices_get() {
    common::run(async {
        let ctx = common::context().await;
        common::throttle().await;
        ctx.admin
            .list_authorized_devices_devices_get(Default::default())
            .await
            .expect("list_authorized_devices_devices_get failed");
    });
}

/// Calls [`zenml_client::ZenMLAdminClient::oauth_openid_authorize_auth_authorize_get`] ([`oauth_openid_authorize_auth_authorize_get`]).
#[test]
fn oauth_openid_authorize_auth_authorize_get() {
    common::run(async {
        let ctx = common::context().await;
        common::throttle().await;
        ctx.admin
            .oauth_openid_authorize_auth_authorize_get(Default::default())
            .await
            .expect("oauth_openid_authorize_auth_authorize_get failed");
    });
}

/// Calls [`zenml_client::ZenMLAdminClient::get_codespace_codespaces_codespace_id_get`] ([`get_codespace_codespaces_codespace_id_get`]).
#[test]
fn get_codespace_codespaces_codespace_id_get() {
    common::run(async {
        let ctx = common::context().await;
        let codespace_id = common::require("ZENML_TEST_CODESPACE_ID");
        common::throttle().await;
        ctx.admin
            .get_codespace_codespaces_codespace_id_get(&codespace_id)
            .await
            .expect("get_codespace_codespaces_codespace_id_get failed");
    });
}

/// Calls [`zenml_client::ZenMLAdminClient::get_codespace_status_codespaces_codespace_id_status_get`] ([`get_codespace_status_codespaces_codespace_id_status_get`]).
#[test]
fn get_codespace_status_codespaces_codespace_id_status_get() {
    common::run(async {
        let ctx = common::context().await;
        let codespace_id = common::require("ZENML_TEST_CODESPACE_ID");
        common::throttle().await;
        ctx.admin
            .get_codespace_status_codespaces_codespace_id_status_get(&codespace_id)
            .await
            .expect("get_codespace_status_codespaces_codespace_id_status_get failed");
    });
}

/// Calls [`zenml_client::ZenMLAdminClient::list_codespaces_codespaces_get`] ([`list_codespaces_codespaces_get`]).
#[test]
fn list_codespaces_codespaces_get() {
    common::run(async {
        let ctx = common::context().await;
        common::throttle().await;
        ctx.admin
            .list_codespaces_codespaces_get(Default::default())
            .await
            .expect("list_codespaces_codespaces_get failed");
    });
}

/// Calls [`zenml_client::ZenMLAdminClient::health_health_get`] ([`health_health_get`]).
#[test]
fn health_health_get() {
    common::run(async {
        let ctx = common::context().await;
        common::throttle().await;
        ctx.admin
            .health_health_get()
            .await
            .expect("health_health_get failed");
    });
}

/// Calls [`zenml_client::ZenMLAdminClient::get_invitation`] ([`get_invitation_endpoint_invitations_invitation_id_get`]).
#[test]
fn get_invitation() {
    common::run(async {
        let ctx = common::context().await;
        let invitation_id = common::require("ZENML_TEST_INVITATION_ID");
        common::throttle().await;
        ctx.admin
            .get_invitation(&invitation_id)
            .await
            .expect("get_invitation failed");
    });
}

/// Calls [`zenml_client::ZenMLAdminClient::list_pending_invitations`] ([`list_pending_invitations_endpoint_invitations_get`]).
#[test]
fn list_pending_invitations() {
    common::run(async {
        let ctx = common::context().await;
        common::throttle().await;
        ctx.admin
            .list_pending_invitations(Default::default())
            .await
            .expect("list_pending_invitations failed");
    });
}

/// Calls [`zenml_client::ZenMLAdminClient::get_organization`] ([`get_organization_endpoint_organizations_organization_id_or_name_get`]).
#[test]
fn get_organization() {
    common::run(async {
        let ctx = common::context().await;
        let organization_id_or_name = common::require("ZENML_TEST_ORGANIZATION_ID");
        common::throttle().await;
        ctx.admin
            .get_organization(&organization_id_or_name, Default::default())
            .await
            .expect("get_organization failed");
    });
}

/// Calls [`zenml_client::ZenMLAdminClient::get_organization_workspace`] ([`get_organization_workspace_endpoint_organizations_organization_id_workspaces_workspace_name_get`]).
#[test]
fn get_organization_workspace() {
    common::run(async {
        let ctx = common::context().await;
        let organization_id = common::require("ZENML_TEST_ORGANIZATION_ID");
        let workspace_name = common::require("ZENML_TEST_WORKSPACE_NAME");
        common::throttle().await;
        ctx.admin
            .get_organization_workspace(&organization_id, &workspace_name)
            .await
            .expect("get_organization_workspace failed");
    });
}

/// Calls [`zenml_client::ZenMLAdminClient::get_service_account_api_key`] ([`get_service_account_api_key_endpoint_organizations_organization_id_service_accounts_service_account_id_or_username_api_keys_api_key_name_or_id_get`]).
#[test]
fn get_service_account_api_key() {
    common::run(async {
        let ctx = common::context().await;
        let organization_id = common::require("ZENML_TEST_ORGANIZATION_ID");
        let service_account_id_or_username = common::require("ZENML_TEST_SERVICE_ACCOUNT_ID");
        let api_key_name_or_id = common::require("ZENML_TEST_API_KEY_ID");
        common::throttle().await;
        ctx.admin
            .get_service_account_api_key(
                &organization_id,
                &service_account_id_or_username,
                &api_key_name_or_id,
            )
            .await
            .expect("get_service_account_api_key failed");
    });
}

/// Calls [`zenml_client::ZenMLAdminClient::get_service_account`] ([`get_service_account_endpoint_organizations_organization_id_service_accounts_service_account_id_or_username_get`]).
#[test]
fn get_service_account() {
    common::run(async {
        let ctx = common::context().await;
        let organization_id = common::require("ZENML_TEST_ORGANIZATION_ID");
        let service_account_id_or_username = common::require("ZENML_TEST_SERVICE_ACCOUNT_ID");
        common::throttle().await;
        ctx.admin
            .get_service_account(&organization_id, &service_account_id_or_username)
            .await
            .expect("get_service_account failed");
    });
}

/// Calls [`zenml_client::ZenMLAdminClient::is_org_on_trial`] ([`is_org_on_trial_endpoint_organizations_organization_id_trial_get`]).
#[test]
fn is_org_on_trial() {
    common::run(async {
        let ctx = common::context().await;
        let organization_id = common::require("ZENML_TEST_ORGANIZATION_ID");
        common::throttle().await;
        ctx.admin
            .is_org_on_trial(&organization_id)
            .await
            .expect("is_org_on_trial failed");
    });
}

/// Calls [`zenml_client::ZenMLAdminClient::list_organization_invitations`] ([`list_organization_invitations_endpoint_organizations_organization_id_invitations_get`]).
#[test]
fn list_organization_invitations() {
    common::run(async {
        let ctx = common::context().await;
        let organization_id = common::require("ZENML_TEST_ORGANIZATION_ID");
        common::throttle().await;
        ctx.admin
            .list_organization_invitations(&organization_id, Default::default())
            .await
            .expect("list_organization_invitations failed");
    });
}

/// Calls [`zenml_client::ZenMLAdminClient::list_organization_members`] ([`list_organization_members_endpoint_organizations_organization_id_members_get`]).
#[test]
fn list_organization_members() {
    common::run(async {
        let ctx = common::context().await;
        let organization_id = common::require("ZENML_TEST_ORGANIZATION_ID");
        common::throttle().await;
        ctx.admin
            .list_organization_members(&organization_id, Default::default())
            .await
            .expect("list_organization_members failed");
    });
}

/// Calls [`zenml_client::ZenMLAdminClient::list_organization_roles`] ([`list_organization_roles_endpoint_organizations_organization_id_roles_get`]).
#[test]
fn list_organization_roles() {
    common::run(async {
        let ctx = common::context().await;
        let organization_id = common::require("ZENML_TEST_ORGANIZATION_ID");
        common::throttle().await;
        ctx.admin
            .list_organization_roles(&organization_id, Default::default())
            .await
            .expect("list_organization_roles failed");
    });
}

/// Calls [`zenml_client::ZenMLAdminClient::list_organization_teams`] ([`list_organization_teams_endpoint_organizations_organization_id_teams_get`]).
#[test]
fn list_organization_teams() {
    common::run(async {
        let ctx = common::context().await;
        let organization_id = common::require("ZENML_TEST_ORGANIZATION_ID");
        common::throttle().await;
        ctx.admin
            .list_organization_teams(&organization_id, Default::default())
            .await
            .expect("list_organization_teams failed");
    });
}

/// Calls [`zenml_client::ZenMLAdminClient::list_organization_workspaces`] ([`list_organization_workspaces_endpoint_organizations_organization_id_workspaces_get`]).
#[test]
fn list_organization_workspaces() {
    common::run(async {
        let ctx = common::context().await;
        let organization_id = common::require("ZENML_TEST_ORGANIZATION_ID");
        common::throttle().await;
        ctx.admin
            .list_organization_workspaces(&organization_id, Default::default())
            .await
            .expect("list_organization_workspaces failed");
    });
}

/// Calls [`zenml_client::ZenMLAdminClient::list_organizations`] ([`list_organizations_endpoint_organizations_get`]).
#[test]
fn list_organizations() {
    common::run(async {
        let ctx = common::context().await;
        common::throttle().await;
        ctx.admin
            .list_organizations(Default::default())
            .await
            .expect("list_organizations failed");
    });
}

/// Calls [`zenml_client::ZenMLAdminClient::list_service_account_api_keys`] ([`list_service_account_api_keys_endpoint_organizations_organization_id_service_accounts_service_account_id_or_username_api_keys_get`]).
#[test]
fn list_service_account_api_keys() {
    common::run(async {
        let ctx = common::context().await;
        let organization_id = common::require("ZENML_TEST_ORGANIZATION_ID");
        let service_account_id_or_username = common::require("ZENML_TEST_SERVICE_ACCOUNT_ID");
        common::throttle().await;
        ctx.admin
            .list_service_account_api_keys(
                &organization_id,
                &service_account_id_or_username,
                Default::default(),
            )
            .await
            .expect("list_service_account_api_keys failed");
    });
}

/// Calls [`zenml_client::ZenMLAdminClient::list_service_accounts`] ([`list_service_accounts_endpoint_organizations_organization_id_service_accounts_get`]).
#[test]
fn list_service_accounts() {
    common::run(async {
        let ctx = common::context().await;
        let organization_id = common::require("ZENML_TEST_ORGANIZATION_ID");
        common::throttle().await;
        ctx.admin
            .list_service_accounts(&organization_id, Default::default())
            .await
            .expect("list_service_accounts failed");
    });
}

/// Calls [`zenml_client::ZenMLAdminClient::validate_organization_name`] ([`validate_organization_name_endpoint_organizations_validation_name_organization_name_get`]).
#[test]
fn validate_organization_name() {
    common::run(async {
        let ctx = common::context().await;
        let organization_name = common::require("ZENML_TEST_ORGANIZATION_NAME");
        common::throttle().await;
        ctx.admin
            .validate_organization_name(&organization_name)
            .await
            .expect("validate_organization_name failed");
    });
}

/// Calls [`zenml_client::ZenMLAdminClient::public_has_permission`] ([`public_has_permission_endpoint_permissions_get`]).
#[test]
fn public_has_permission() {
    common::run(async {
        let ctx = common::context().await;
        let resource = common::require("ZENML_TEST_RESOURCE");
        let action = common::require("ZENML_TEST_ACTION");
        common::throttle().await;
        ctx.admin
            .public_has_permission(&resource, &action)
            .await
            .expect("public_has_permission failed");
    });
}

/// Calls [`zenml_client::ZenMLAdminClient::get_entitlement_organizations_organization_id_entitlement_feature_get`] ([`get_entitlement_organizations_organization_id_entitlement_feature_get`]).
#[test]
fn get_entitlement_organizations_organization_id_entitlement_feature_get() {
    common::run(async {
        let ctx = common::context().await;
        let organization_id = common::require("ZENML_TEST_ORGANIZATION_ID");
        let feature = common::require("ZENML_TEST_FEATURE");
        common::throttle().await;
        ctx.admin
            .get_entitlement_organizations_organization_id_entitlement_feature_get(
                &organization_id,
                &feature,
                Default::default(),
            )
            .await
            .expect("get_entitlement_organizations_organization_id_entitlement_feature_get failed");
    });
}

/// Calls [`zenml_client::ZenMLAdminClient::allowed_resource_ids`] ([`allowed_resource_ids_endpoint_rbac_allowed_resource_ids_get`]).
#[test]
fn allowed_resource_ids() {
    common::run(async {
        let ctx = common::context().await;
        let user_id = common::require("ZENML_TEST_USER_ID");
        let resource = common::require("ZENML_TEST_RESOURCE");
        let action = common::require("ZENML_TEST_ACTION");
        common::throttle().await;
        ctx.admin
            .allowed_resource_ids(&user_id, &resource, &action)
            .await
            .expect("allowed_resource_ids failed");
    });
}

/// Calls [`zenml_client::ZenMLAdminClient::has_permission`] ([`has_permission_endpoint_rbac_check_permissions_get`]).
#[test]
fn has_permission() {
    common::run(async {
        let ctx = common::context().await;
        let user_id = common::require("ZENML_TEST_USER_ID");
        let action = common::require("ZENML_TEST_ACTION");
        common::throttle().await;
        ctx.admin
            .has_permission(&user_id, &action, Default::default())
            .await
            .expect("has_permission failed");
    });
}

/// Calls [`zenml_client::ZenMLAdminClient::list_resource_members`] ([`list_resource_members_endpoint_rbac_resource_members_get`]).
#[test]
fn list_resource_members() {
    common::run(async {
        let ctx = common::context().await;
        let resource = common::require("ZENML_TEST_RESOURCE");
        common::throttle().await;
        ctx.admin
            .list_resource_members(&resource)
            .await
            .expect("list_resource_members failed");
    });
}

/// Calls [`zenml_client::ZenMLAdminClient::get_role`] ([`get_role_endpoint_roles_role_id_get`]).
#[test]
fn get_role() {
    common::run(async {
        let ctx = common::context().await;
        let role_id = common::require("ZENML_TEST_ROLE_ID");
        common::throttle().await;
        ctx.admin.get_role(&role_id).await.expect("get_role failed");
    });
}

/// Calls [`zenml_client::ZenMLAdminClient::list_role_assignments`] ([`list_role_assignments_endpoint_roles_role_id_assignments_get`]).
#[test]
fn list_role_assignments() {
    common::run(async {
        let ctx = common::context().await;
        let role_id = common::require("ZENML_TEST_ROLE_ID");
        common::throttle().await;
        ctx.admin
            .list_role_assignments(&role_id, Default::default())
            .await
            .expect("list_role_assignments failed");
    });
}

/// Calls [`zenml_client::ZenMLAdminClient::list_role_permissions`] ([`list_role_permissions_endpoint_roles_role_id_permissions_get`]).
#[test]
fn list_role_permissions() {
    common::run(async {
        let ctx = common::context().await;
        let role_id = common::require("ZENML_TEST_ROLE_ID");
        common::throttle().await;
        ctx.admin
            .list_role_permissions(&role_id)
            .await
            .expect("list_role_permissions failed");
    });
}

/// Calls [`zenml_client::ZenMLAdminClient::server_info_server_info_get`] ([`server_info_server_info_get`]).
#[test]
fn server_info_server_info_get() {
    common::run(async {
        let ctx = common::context().await;
        common::throttle().await;
        ctx.admin
            .server_info_server_info_get()
            .await
            .expect("server_info_server_info_get failed");
    });
}

/// Calls [`zenml_client::ZenMLAdminClient::get_team`] ([`get_team_endpoint_teams_team_id_get`]).
#[test]
fn get_team() {
    common::run(async {
        let ctx = common::context().await;
        let team_id = common::require("ZENML_TEST_TEAM_ID");
        common::throttle().await;
        ctx.admin.get_team(&team_id).await.expect("get_team failed");
    });
}

/// Calls [`zenml_client::ZenMLAdminClient::list_team_members`] ([`list_team_members_endpoint_teams_team_id_members_get`]).
#[test]
fn list_team_members() {
    common::run(async {
        let ctx = common::context().await;
        let team_id = common::require("ZENML_TEST_TEAM_ID");
        common::throttle().await;
        ctx.admin
            .list_team_members(&team_id)
            .await
            .expect("list_team_members failed");
    });
}

/// Calls [`zenml_client::ZenMLAdminClient::authorize_server_user_users_authorize_server_get`] ([`authorize_server_user_users_authorize_server_get`]).
#[test]
fn authorize_server_user_users_authorize_server_get() {
    common::run(async {
        let ctx = common::context().await;
        let server_id = common::require("ZENML_TEST_SERVER_ID");
        common::throttle().await;
        ctx.admin
            .authorize_server_user_users_authorize_server_get(&server_id)
            .await
            .expect("authorize_server_user_users_authorize_server_get failed");
    });
}

/// Calls [`zenml_client::ZenMLAdminClient::get_current_user`] ([`get_current_user_endpoint_users_me_get`]).
#[test]
fn get_current_user() {
    common::run(async {
        let ctx = common::context().await;
        common::throttle().await;
        ctx.admin
            .get_current_user()
            .await
            .expect("get_current_user failed");
    });
}

/// Calls [`zenml_client::ZenMLAdminClient::get_user_api_key`] ([`get_user_api_key_endpoint_users_me_api_keys_api_key_name_or_id_get`]).
#[test]
fn get_user_api_key() {
    common::run(async {
        let ctx = common::context().await;
        let api_key_name_or_id = common::require("ZENML_TEST_API_KEY_ID");
        common::throttle().await;
        ctx.admin
            .get_user_api_key(&api_key_name_or_id)
            .await
            .expect("get_user_api_key failed");
    });
}

/// Calls [`zenml_client::ZenMLAdminClient::get_user`] ([`get_user_endpoint_users_user_id_or_username_get`]).
#[test]
fn get_user() {
    common::run(async {
        let ctx = common::context().await;
        let user_id_or_username = common::require("ZENML_TEST_USER_ID");
        common::throttle().await;
        ctx.admin
            .get_user(&user_id_or_username)
            .await
            .expect("get_user failed");
    });
}

/// Calls [`zenml_client::ZenMLAdminClient::list_user_api_keys`] ([`list_user_api_keys_endpoint_users_me_api_keys_get`]).
#[test]
fn list_user_api_keys() {
    common::run(async {
        let ctx = common::context().await;
        common::throttle().await;
        ctx.admin
            .list_user_api_keys(Default::default())
            .await
            .expect("list_user_api_keys failed");
    });
}

/// Calls [`zenml_client::ZenMLAdminClient::list_users`] ([`list_users_endpoint_users_get`]).
#[test]
fn list_users() {
    common::run(async {
        let ctx = common::context().await;
        common::throttle().await;
        ctx.admin
            .list_users(Default::default())
            .await
            .expect("list_users failed");
    });
}

/// Calls [`zenml_client::ZenMLAdminClient::get_workspace`] ([`get_workspace_endpoint_workspaces_workspace_id_or_name_get`]).
#[test]
fn get_workspace() {
    common::run(async {
        let ctx = common::context().await;
        let workspace_id_or_name = common::require("ZENML_TEST_WORKSPACE_ID");
        common::throttle().await;
        ctx.admin
            .get_workspace(&workspace_id_or_name)
            .await
            .expect("get_workspace failed");
    });
}

/// Calls [`zenml_client::ZenMLAdminClient::list_project_members`] ([`list_project_members_endpoint_workspaces_workspace_id_or_name_projects_project_id_members_get`]).
#[test]
fn list_project_members() {
    common::run(async {
        let ctx = common::context().await;
        let workspace_id_or_name = common::require("ZENML_TEST_WORKSPACE_ID");
        let project_id = common::require("ZENML_TEST_PROJECT_ID");
        common::throttle().await;
        ctx.admin
            .list_project_members(&workspace_id_or_name, &project_id, Default::default())
            .await
            .expect("list_project_members failed");
    });
}

/// Calls [`zenml_client::ZenMLAdminClient::list_workspace_members`] ([`list_workspace_members_endpoint_workspaces_workspace_id_or_name_members_get`]).
#[test]
fn list_workspace_members() {
    common::run(async {
        let ctx = common::context().await;
        let workspace_id_or_name = common::require("ZENML_TEST_WORKSPACE_ID");
        common::throttle().await;
        ctx.admin
            .list_workspace_members(&workspace_id_or_name, Default::default())
            .await
            .expect("list_workspace_members failed");
    });
}

/// Calls [`zenml_client::ZenMLAdminClient::list_workspaces`] ([`list_workspaces_endpoint_workspaces_get`]).
#[test]
fn list_workspaces() {
    common::run(async {
        let ctx = common::context().await;
        common::throttle().await;
        ctx.admin
            .list_workspaces(Default::default())
            .await
            .expect("list_workspaces failed");
    });
}

/// Calls [`zenml_client::ZenMLAdminClient::validate_workspace_name`] ([`validate_workspace_name_endpoint_workspaces_validation_workspace_name_workspace_name_get`]).
#[test]
fn validate_workspace_name() {
    common::run(async {
        let ctx = common::context().await;
        let workspace_name = common::require("ZENML_TEST_WORKSPACE_NAME");
        common::throttle().await;
        ctx.admin
            .validate_workspace_name(&workspace_name)
            .await
            .expect("validate_workspace_name failed");
    });
}
