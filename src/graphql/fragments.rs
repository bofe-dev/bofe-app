use chrono::{DateTime, Utc};
use cynic::QueryFragment;
use serde::Serialize;

use super::schema;

#[derive(QueryFragment, Clone, Serialize)]
#[cynic(graphql_type = "SessionObject")]
#[serde(rename_all = "camelCase")]
pub struct SessionFragment {
    pub id: cynic::Id,
    pub token: String,
    pub expires_at: DateTime<Utc>,
}

#[derive(QueryFragment, Clone, Serialize)]
#[cynic(graphql_type = "UserObject")]
pub struct UserFragment {
    #[allow(dead_code)]
    pub id: cynic::Id,
    pub username: String,
    pub initials: String,
}

#[derive(QueryFragment)]
#[cynic(graphql_type = "UserObject")]
pub struct UserIdFragment {
    #[allow(dead_code)]
    pub id: cynic::Id,
}
