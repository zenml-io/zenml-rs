use crate::workspace_models;
#[derive(Default)]
pub struct ListSecretsRequest {
    pub hydrate: Option<bool>,
    pub sort_by: Option<String>,
    pub logical_operator: Option<workspace_models::LogicalOperators>,
    pub page: Option<i32>,
    pub size: Option<i32>,
    pub id: Option<workspace_models::Id>,
    pub created: Option<workspace_models::Created>,
    pub updated: Option<workspace_models::Updated>,
    pub scope_user: Option<String>,
    pub user: Option<workspace_models::User>,
    pub name: Option<String>,
    pub private: Option<bool>,
}

impl ListSecretsRequest {
    pub fn for_name(name: String) -> Self {
        Self {
            name: Some(name),
            ..Default::default()
        }
    }
}
