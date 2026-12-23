use std::collections::HashMap;
use std::sync::LazyLock;

use reqwest::header::{HeaderName, HeaderValue};
use url::Url;

use crate::graphql::enums::{BlobFileType, FileNodeVisibility};

pub static APP_BASE_URL: LazyLock<Url> = LazyLock::new(|| {
    Url::parse(option_env!("APP_BASE_URL").unwrap_or_else(|| "http://127.0.0.1:8080/"))
        .expect("Could not parse APP_URL")
});
pub static APPLETS_INDEX_URL: LazyLock<Option<Url>> = LazyLock::new(|| {
    option_env!("APPLETS_INDEX_URL").map(|value| Url::parse(value).expect("Could not parse APPLETS_INDEX_URLS"))
});
pub static CONFIRMATION_CODE_LENGTH: LazyLock<u8> =
    LazyLock::new(|| option_env!("CONFIRMATION_CODE_LENGTH").map_or(6, |value| value.parse().unwrap_or(6)));
pub static MAX_FILE_SIZE_BYTES: LazyLock<u32> =
    LazyLock::new(|| option_env!("MAX_FILE_SIZE_BYTES").map_or(104857600, |value| value.parse().unwrap_or(104857600)));

pub const HEADER_NAME_X_APP_TOKEN: HeaderName = HeaderName::from_static("x-app-token");
pub const HEADER_VALUE_APPLICATION_JSON: HeaderValue = HeaderValue::from_static("application/json");

pub const KEY_REDIRECT_TO: &str = "_bofe_redirect_to";
pub const KEY_SESSION: &str = "_bofe_session";

pub const KEY_THEME: &str = "_bofe_theme";

pub const RASTER_IMAGE_TYPES: &[BlobFileType; 8] = &[
    BlobFileType::ImageApng,
    BlobFileType::ImageAvif,
    BlobFileType::ImageBmp,
    BlobFileType::ImageGif,
    BlobFileType::ImageIco,
    BlobFileType::ImageJpeg,
    BlobFileType::ImagePng,
    BlobFileType::ImageWebp,
];

pub static VISIBILITY_LABELS: LazyLock<HashMap<FileNodeVisibility, &str>> = LazyLock::new(|| {
    HashMap::from([
        (FileNodeVisibility::Public, "Public"),
        (FileNodeVisibility::Users, "Only users"),
        (FileNodeVisibility::Private, "Private"),
    ])
});

pub const COPYRIGHT: &str = "© 2026 Bofe Group";

pub const PRIVACY_URL: &str = "https://about.bofe.app/privacy";
pub const TERMS_URL: &str = "https://about.bofe.app/terms";
