use cynic::QueryFragment;

use super::fragments::UserFragment;
use super::schema;

#[derive(QueryFragment, Clone)]
#[cynic(graphql_type = "QueryRoot")]
pub struct CurrentUserQuery {
    pub current_user: Option<UserFragment>,
}
