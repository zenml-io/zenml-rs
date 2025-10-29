use crate::workspace_models;
use crate::workspace_models::{Created, Id, LogicalOperators, Project, Updated, User};
#[derive(Default)]
pub struct ListModelsRequest {
    pub hydrate: Option<bool>,
    pub sort_by: Option<String>,
    pub logical_operator: Option<workspace_models::LogicalOperators>,
    pub page: Option<i32>,
    pub size: Option<i32>,
    pub id: Option<workspace_models::Id>,
    pub created: Option<workspace_models::Created>,
    pub updated: Option<workspace_models::Updated>,
    pub tag: Option<String>,
    pub tags: Option<Vec<String>>,
    pub scope_user: Option<String>,
    pub user: Option<workspace_models::User>,
    pub project: Option<workspace_models::Project>,
    pub name: Option<String>,
}

impl ListModelsRequest {
    pub fn for_project(project: workspace_models::Project) -> Self {
        Self {
            project: Some(project),
            ..Default::default()
        }
    }

    pub fn for_name(name: String) -> Self {
        Self {
            name: Some(name),
            ..Default::default()
        }
    }
}
