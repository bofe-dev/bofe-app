use cynic::Enum;

use super::schema;

#[derive(Enum, strum::Display, strum::EnumIter, Clone, Copy, PartialEq)]
pub enum BlobFileType {
    #[strum(serialize = "application/atom+xml")]
    ApplicationAtomXml,
    #[strum(serialize = "application/dash+xml")]
    ApplicationDashXml,
    #[strum(serialize = "application/gml+xml")]
    ApplicationGmlXml,
    #[strum(serialize = "application/mathml+xml")]
    ApplicationMathmlXml,
    #[strum(serialize = "application/pdf")]
    ApplicationPdf,
    #[strum(serialize = "application/pgp-keys")]
    ApplicationPgpKeys,
    #[strum(serialize = "application/pgp-signature")]
    ApplicationPgpSignature,
    #[strum(serialize = "application/postscript")]
    ApplicationPostscript,
    #[strum(serialize = "application/rtf")]
    ApplicationRtf,
    #[strum(serialize = "application/soap+xml")]
    ApplicationSoapXml,
    #[strum(serialize = "application/ttml+xml")]
    ApplicationTtmlXml,
    #[strum(serialize = "application/vnd.google-earth.kml+xml")]
    ApplicationVndGoogleEarthKmlXml,
    #[strum(serialize = "application/vnd.ms-wpl")]
    ApplicationVndMsWpl,
    #[strum(serialize = "application/vnd.recordare.musicxml+xml")]
    ApplicationVndRecordareMusicxmlXml,
    #[strum(serialize = "application/xliff+xml")]
    ApplicationXliffXml,
    #[strum(serialize = "application/xslt+xml")]
    ApplicationXsltXml,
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
    #[cynic(rename = "AUDIO_X_M4A")]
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
    #[strum(serialize = "model/iges")]
    ModelIges,
    #[strum(serialize = "model/step")]
    ModelStep,
    #[strum(serialize = "model/vnd.collada+xml")]
    ModelVndColladaXml,
    #[strum(serialize = "model/vrml")]
    ModelVrml,
    #[strum(serialize = "model/x3d+xml")]
    ModelX3dXml,
    #[strum(serialize = "text/calendar")]
    TextCalendar,
    #[strum(serialize = "text/html")]
    TextHtml,
    #[strum(serialize = "text/plain")]
    TextPlain,
    #[strum(serialize = "text/vcard")]
    TextVcard,
    #[strum(serialize = "text/vtt")]
    TextVtt,
    #[strum(serialize = "text/xml")]
    TextXml,
    #[strum(serialize = "video/mp4")]
    VideoMp4,
    #[strum(serialize = "video/ogg")]
    VideoOgg,
    #[strum(serialize = "video/quicktime")]
    VideoQuicktime,
    #[strum(serialize = "video/webm")]
    VideoWebm,
    #[cynic(rename = "VIDEO_X_M4V")]
    #[strum(serialize = "video/x-m4v")]
    VideoXM4v,
}

#[derive(Enum, strum::Display, Clone, Copy, PartialEq)]
#[strum(serialize_all = "lowercase")]
pub enum BlobKind {
    Audio,
    Document,
    Image,
    Text,
    Video,
}
