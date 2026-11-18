use cynic::QueryFragment;

use crate::graphql::fragments::FileNodePreviewFragment;

use super::fragments::*;
use super::schema;
use super::variables::{FileNodeVariablesFields, FileNodesVariablesFields, PolarCheckoutSessionVariablesFields};

#[derive(QueryFragment, Clone)]
#[cynic(graphql_type = "QueryRoot")]
pub struct CurrentUserEmailQuery {
    pub current_user: Option<UserEmailFragment>,
}

#[derive(QueryFragment, Clone)]
#[cynic(graphql_type = "QueryRoot")]
pub struct CurrentUserQuery {
    pub current_user: Option<UserFragment>,
}

#[derive(QueryFragment, Clone)]
#[cynic(graphql_type = "QueryRoot")]
pub struct CurrentUserProfileQuery {
    pub current_user: Option<UserProfileFragment>,
}

#[derive(QueryFragment)]
#[cynic(graphql_type = "QueryRoot", variables = "FileNodeVariables")]
pub struct FileNodeQuery {
    #[arguments(id: $id)]
    pub file_node: Option<FileNodeFragment>,
}

#[derive(QueryFragment)]
#[cynic(graphql_type = "QueryRoot", variables = "FileNodesVariables")]
pub struct FileNodesQuery {
    #[arguments(parentId: $parent_id)]
    pub file_nodes: Vec<FileNodePreviewFragment>,
}

#[derive(QueryFragment, Clone)]
#[cynic(graphql_type = "QueryRoot", variables = "PolarCheckoutSessionVariables")]
pub struct PolarCheckoutSessionQuery {
    #[arguments(id: $id)]
    pub polar_checkout_session: PolarCheckoutSessionFragment,
}

#[derive(QueryFragment)]
#[cynic(graphql_type = "QueryRoot")]
pub struct TrashedFileNodesQuery {
    pub trashed_file_nodes: Vec<FileNodePreviewFragment>,
}
