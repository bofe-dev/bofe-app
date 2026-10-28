use chrono::NaiveDate;
use cynic::{InputObject, QueryVariables};
use serde::Deserialize;

use super::enums::{CountryCode, LanguageCode};
use super::schema;

#[derive(QueryVariables)]
pub struct CreateUserMutationVariables {
    pub params: UserParams,
}

#[derive(InputObject, Clone, Deserialize)]
pub struct UserParams {
    pub username: String,
    pub email: String,
    pub password: String,
    pub full_name: String,
    pub birthdate: NaiveDate,
    pub language_code: LanguageCode,
    pub country_code: CountryCode,
}
