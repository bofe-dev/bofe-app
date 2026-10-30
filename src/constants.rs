use std::collections::HashMap;
use std::sync::LazyLock;

use reqwest::header::{HeaderName, HeaderValue};
use strum::IntoEnumIterator;

use crate::graphql::enums::{BlobFileType, FileNodeVisibility};

pub const HEADER_NAME_X_APP_TOKEN: HeaderName = HeaderName::from_static("x-app-token");
pub const HEADER_VALUE_APPLICATION_JSON: HeaderValue = HeaderValue::from_static("application/json");

pub const KEY_REDIRECT_TO: &str = "_bofe_redirect_to";
pub const KEY_SESSION: &str = "_bofe_session";

pub static ACCEPTED_FILE_TYPES: LazyLock<String> = LazyLock::new(|| {
    BlobFileType::iter()
        .map(|t| t.to_string())
        .collect::<Vec<_>>()
        .join(",")
});

pub static COUNTRY_NAMES: LazyLock<Vec<(&str, &str)>> = LazyLock::new(|| {
    rust_iso3166::ALL
        .iter()
        .map(|country| (country.alpha2, country.name))
        .collect()
});

pub static VISIBILITY_LABELS: LazyLock<HashMap<FileNodeVisibility, &str>> = LazyLock::new(|| {
    HashMap::from([
        (FileNodeVisibility::Public, "Public"),
        (FileNodeVisibility::Users, "Only users"),
        (FileNodeVisibility::Private, "Private"),
    ])
});
