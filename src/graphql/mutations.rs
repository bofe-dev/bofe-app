use cynic::QueryFragment;

use super::fragments::{FileNodeIdFragment, SessionFragment, UserIdFragment};
use super::schema;
use super::variables::*;

#[derive(QueryFragment)]
#[cynic(graphql_type = "MutationRoot", variables = "CreateFolderMutationVariables")]
pub struct CreateFolderMutation {
    #[allow(dead_code)]
    #[arguments(params: $params)]
    pub create_folder: FileNodeIdFragment,
}

#[derive(QueryFragment)]
#[cynic(graphql_type = "MutationRoot", variables = "CreateSessionMutationVariables")]
pub struct CreateSessionMutation {
    #[arguments(params: $params)]
    pub create_session: SessionFragment,
}

#[derive(QueryFragment)]
#[cynic(graphql_type = "MutationRoot", variables = "CreateUserMutationVariables")]
pub struct CreateUserMutation {
    #[allow(dead_code)]
    #[arguments(params: $params)]
    pub create_user: UserIdFragment,
}

#[derive(QueryFragment)]
#[cynic(graphql_type = "MutationRoot")]
pub struct DeleteSessionMutation {
    #[allow(dead_code)]
    pub delete_session: bool,
}

#[derive(QueryFragment)]
#[cynic(graphql_type = "MutationRoot", variables = "UploadFileMutationVariables")]
pub struct UploadFileMutation {
    #[allow(dead_code)]
    #[arguments(parentId: $parent_id, file: $file)]
    pub upload_file: FileNodeIdFragment,
}
