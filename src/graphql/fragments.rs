use cynic::QueryFragment;

use super::schema;

#[derive(QueryFragment)]
#[cynic(graphql_type = "UserObject")]
pub struct UserIdFragment {
    #[allow(dead_code)]
    pub id: cynic::Id,
}
