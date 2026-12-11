mod country_code;

use cynic::Enum;
use leptos::attr::IntoAttributeValue;

use super::schema;

pub use country_code::CountryCode;

#[derive(Enum, strum::Display, strum::EnumIter, Clone, Copy, PartialEq)]
pub enum BlobFileType {
    #[strum(serialize = "application/pdf")]
    ApplicationPdf,
    #[strum(serialize = "image/apng")]
    ImageApng,
    #[strum(serialize = "image/avif")]
    ImageAvif,
    #[strum(serialize = "image/bmp")]
    ImageBmp,
    #[strum(serialize = "image/gif")]
    ImageGif,
    #[strum(serialize = "image/vnd.microsoft.icon")]
    ImageIco,
    #[strum(serialize = "image/jpeg")]
    ImageJpeg,
    #[strum(serialize = "image/png")]
    ImagePng,
    #[strum(serialize = "image/svg+xml")]
    ImageSvgXml,
    #[strum(serialize = "image/webp")]
    ImageWebp,
    #[strum(serialize = "text/plain")]
    TextPlain,
    #[strum(serialize = "video/mp4")]
    VideoMp4,
    #[strum(serialize = "video/ogg")]
    VideoOgg,
    #[strum(serialize = "video/webm")]
    VideoWebm,
}

#[derive(Enum, strum::Display, Clone, Copy, Eq, Hash, PartialEq)]
#[strum(serialize_all = "SCREAMING_SNAKE_CASE")]
pub enum FileNodeVisibility {
    Private,
    Users,
    Public,
}

#[derive(Enum, strum::Display, Clone, Copy, Eq, PartialEq)]
#[strum(serialize_all = "SCREAMING_SNAKE_CASE")]
pub enum PolarCheckoutSessionStatus {
    Open,
    Expired,
    Confirmed,
    Succeeded,
    Failed,
}

impl FileNodeVisibility {
    pub fn is_allowed_for_child(&self, visibility: Self) -> bool {
        match self {
            Self::Private => visibility == Self::Private,
            Self::Users => [Self::Private, Self::Users].contains(&visibility),
            Self::Public => true,
        }
    }
}

#[derive(Enum, strum::Display, strum::EnumIter, Clone, Eq, Hash, PartialEq)]
#[strum(serialize_all = "UPPERCASE")]
pub enum LanguageCode {
    En,
    Es,
}

impl IntoAttributeValue for LanguageCode {
    type Output = String;

    fn into_attribute_value(self) -> Self::Output {
        self.to_string()
    }
}

impl LanguageCode {
    pub fn name(&self) -> Option<String> {
        match self {
            Self::En => Some("English".to_owned()),
            Self::Es => Some("Español".to_owned()),
        }
    }
}
