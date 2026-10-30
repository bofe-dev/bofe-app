mod country_code;

use cynic::Enum;

use super::schema;

pub use country_code::CountryCode;

#[derive(Enum, strum::Display, strum::EnumIter, Clone, Copy, PartialEq)]
pub enum BlobFileType {
    #[strum(serialize = "application/pdf")]
    ApplicationPdf,
    #[strum(serialize = "image/gif")]
    ImageGif,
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

impl FileNodeVisibility {
    pub fn is_allowed_for_child(&self, visibility: Self) -> bool {
        match self {
            Self::Private => visibility == Self::Private,
            Self::Users => [Self::Private, Self::Users].contains(&visibility),
            Self::Public => true,
        }
    }
}

#[derive(Enum, Clone)]
pub enum LanguageCode {
    En,
    Es,
}
