use cynic::QueryFragment;

use super::fragments::UserIdFragment;
use super::schema;
use super::variables::CreateUserMutationVariablesFields;

#[derive(QueryFragment)]
#[cynic(graphql_type = "MutationRoot", variables = "CreateUserMutationVariables")]
pub struct CreateUserMutation {
    #[allow(dead_code)]
    #[arguments(params: $params)]
    pub create_user: UserIdFragment,
}
