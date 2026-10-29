use cynic::QueryFragment;

use super::fragments::{SessionFragment, UserIdFragment};
use super::schema;
use super::variables::{CreateSessionMutationVariablesFields, CreateUserMutationVariablesFields};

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
