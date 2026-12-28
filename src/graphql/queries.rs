use cynic::QueryFragment;

use super::fragments::*;
use super::objects::FileNodeObjectConnection;
use super::schema;
use super::variables::*;

#[derive(QueryFragment, Clone)]
#[cynic(graphql_type = "QueryRoot")]
pub struct CurrentUserEmailQuery {
    pub current_user: Option<UserEmailFragment>,
}

#[derive(QueryFragment, Clone)]
#[cynic(graphql_type = "QueryRoot")]
pub struct CurrentUserQuery {
    pub current_user: Option<CurrentUserFragment>,
}

#[derive(QueryFragment, Clone)]
#[cynic(graphql_type = "QueryRoot")]
pub struct CurrentUserProfileQuery {
    pub current_user: Option<UserProfileFragment>,
}

#[derive(QueryFragment)]
#[cynic(graphql_type = "QueryRoot")]
pub struct FavoritesQuery {
    pub favorites: Vec<FavoriteFragment>,
}

#[derive(QueryFragment)]
#[cynic(graphql_type = "QueryRoot", variables = "FileNodeVariables")]
pub struct FileNodeQuery {
    #[arguments(id: $id)]
    pub file_node: Option<FileNodeFragment>,
}

#[derive(QueryFragment)]
#[cynic(graphql_type = "QueryRoot", variables = "FileNodeVariables")]
pub struct FileNodeUrlQuery {
    #[arguments(id: $id)]
    pub file_node: Option<FileNodeUrlFragment>,
}

#[derive(QueryFragment)]
#[cynic(graphql_type = "QueryRoot", variables = "FileNodesConnectionVariables")]
pub struct FileNodesConnectionQuery {
    #[arguments(first: 12, after: $after, parentId: $parent_id)]
    pub file_nodes_connection: FileNodeObjectConnection,
}

#[derive(QueryFragment)]
#[cynic(graphql_type = "QueryRoot", variables = "SearchFileNodesVariables")]
pub struct SearchFileNodesQuery {
    #[arguments(query: $query)]
    pub search_file_nodes: Vec<FileNodePreviewFragment>,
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

#[derive(QueryFragment, Clone)]
#[cynic(graphql_type = "QueryRoot", variables = "UserVariables")]
pub struct UserByUsernameQuery {
    #[arguments(username: $username)]
    pub user_by_username: UserFragment,
}

#[derive(QueryFragment)]
#[cynic(graphql_type = "QueryRoot", variables = "UserByUsernameFileNodesVariables")]
pub struct UserByUsernameFileNodesQuery {
    #[arguments(username: $username)]
    pub user_by_username: UserFileNodesFragment,
}

#[derive(QueryFragment, Clone)]
#[cynic(graphql_type = "QueryRoot", variables = "UserByUsernameFileNodeVariables")]
pub struct UserByUsernameFileNodeQuery {
    #[arguments(username: $username)]
    pub user_by_username: UserFileNodeFragment,
}

#[derive(QueryFragment)]
#[cynic(graphql_type = "QueryRoot", variables = "UserByUsernameFileNodeVariables")]
pub struct UserByUsernameFileNodeUrlQuery {
    #[arguments(username: $username)]
    pub user_by_username: UserFileNodeUrlFragment,
}
