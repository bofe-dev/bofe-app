use cynic::Enum;

use super::schema;

#[derive(Enum, strum::Display, strum::EnumIter, Clone, Copy, PartialEq)]
pub enum BlobFileType {
    #[strum(serialize = "application/pdf")]
    ApplicationPdf,
    #[strum(serialize = "audio/aac")]
    AudioAac,
    #[strum(serialize = "audio/flac")]
    AudioFlac,
    #[strum(serialize = "audio/mp4")]
    AudioMp4,
    #[strum(serialize = "audio/mpeg")]
    AudioMpeg,
    #[strum(serialize = "audio/ogg")]
    AudioOgg,
    #[strum(serialize = "audio/opus")]
    AudioOpus,
    #[strum(serialize = "audio/vnd.wave")]
    AudioVndWave,
    #[strum(serialize = "audio/x-m4a")]
    AudioXM4a,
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
    #[strum(serialize = "image/jxl")]
    ImageJxl,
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
    #[strum(serialize = "video/quicktime")]
    VideoQuicktime,
    #[strum(serialize = "video/webm")]
    VideoWebm,
    #[strum(serialize = "video/x-m4v")]
    VideoXM4v,
}

#[derive(Enum, Clone, Copy, PartialEq)]
pub enum BlobKind {
    Audio,
    Document,
    Image,
    Text,
    Video,
}
