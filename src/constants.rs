use std::sync::LazyLock;

use reqwest::header::{HeaderName, HeaderValue};

pub const HEADER_NAME_X_APP_TOKEN: HeaderName = HeaderName::from_static("x-app-token");
pub const HEADER_VALUE_APPLICATION_JSON: HeaderValue = HeaderValue::from_static("application/json");

pub static COUNTRY_NAMES: LazyLock<Vec<(&str, &str)>> = LazyLock::new(|| {
    rust_iso3166::ALL
        .iter()
        .map(|country| (country.alpha2, country.name))
        .collect()
});
