mod country_code;

use cynic::Enum;

use super::schema;

pub use country_code::CountryCode;

#[derive(Clone, Enum)]
pub enum LanguageCode {
    En,
    Es,
}
