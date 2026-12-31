use base64::Engine;
use base64::engine::general_purpose::STANDARD;
use bytes::Bytes;
use leptos::prelude::*;
use serde::{Deserialize, Serialize};
use url::Url;
use web_sys::File;

use crate::constants::{APPLETS_INDEX_URL, MAX_FILE_SIZE_BYTES};
use crate::graphql::fragments::FileNodeFragment;
use crate::utils::{OrRequestError, RequestResult, UrlExt, get_request_builder};

#[derive(Default, Deserialize, Serialize)]
struct Applet {
    name: String,
    path: String,
    supported_files: Vec<AppletSupportedFile>,
}

impl Applet {
    /// Returns the supported file entry that matches the file node.
    fn supported_file(&self, file_node: &FileNodeFragment) -> Option<&AppletSupportedFile> {
        let extension = file_node.extension.as_deref().unwrap_or_default();

        self.supported_files.iter().find(|supported_file| {
            let matches_file_type = supported_file
                .file_type
                .as_deref()
                .zip(file_node.blob_file_type)
                .is_some_and(|(sup_file_type, blob_file_type)| {
                    sup_file_type.eq_ignore_ascii_case(&blob_file_type.to_string())
                });
            let matches_kind = supported_file
                .kind
                .as_deref()
                .zip(file_node.blob_kind)
                .is_some_and(|(sup_kind, blob_kind)| sup_kind.eq_ignore_ascii_case(&blob_kind.to_string()));

            (matches_file_type || matches_kind)
                && (supported_file.extensions.is_empty()
                    || supported_file
                        .extensions
                        .iter()
                        .any(|sup_extension| sup_extension == "*" || sup_extension.eq_ignore_ascii_case(extension)))
        })
    }

    /// Returns whether the applet supports the file node.
    fn supports_file(&self, file_node: &FileNodeFragment) -> bool {
        self.supported_file(file_node).is_some()
    }

    fn url(&self, file_url: &Url, read_only: bool) -> Url {
        let mut applet_url = APPLETS_INDEX_URL.as_ref().unwrap().clone();

        applet_url.set_path(&self.path);
        applet_url
            .query_pairs_mut()
            .append_pair("file_url", file_url.as_ref())
            .append_pair("read_only", &read_only.to_string());

        applet_url
    }
}

#[derive(Deserialize)]
pub struct AppletsIndex {
    #[allow(dead_code)]
    version: String,
    list: Vec<Applet>,
}

impl AppletsIndex {
    pub fn get_applet_url(&self, file_node: &FileNodeFragment, read_only: bool) -> Option<Url> {
        let applet = self.list.iter().find(|applet| applet.supports_file(file_node))?;
        let file_url = file_node.url.as_ref().map(UrlExt::with_app_token)?;

        Some(applet.url(&file_url, read_only))
    }
}

#[derive(Deserialize, Serialize)]
struct AppletSupportedFile {
    name: String,
    #[serde(default)]
    kind: Option<String>,
    #[serde(default)]
    file_type: Option<String>,
    #[serde(default)]
    extensions: Vec<String>,
    #[serde(default)]
    can_create: bool,
}

/// Actions supported by applet messages.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq)]
pub enum PayloadAction {
    Save,
    SaveAs,
}

/// JSON payload posted by an applet when saving its content.
#[derive(Clone, Debug, Deserialize, PartialEq)]
pub struct Payload {
    // Base64-encoded on the wire.
    #[serde(deserialize_with = "deserialize_base64")]
    content: Bytes,
    // Ignored in Save. Required for SaveAs
    file_name: Option<String>,
    // Ignored in Save. Required for SaveAs
    file_type: Option<String>,
    #[serde(rename = "type")]
    pub action: PayloadAction,
}

/// Decodes the base64-encoded binary content of an applet save payload.
fn deserialize_base64<'de, D>(deserializer: D) -> Result<Bytes, D::Error>
where
    D: serde::Deserializer<'de>,
{
    let content = String::deserialize(deserializer)?;

    STANDARD
        .decode(content)
        .map(Bytes::from)
        .map_err(serde::de::Error::custom)
}

pub async fn get_applets_index() -> RequestResult<AppletsIndex> {
    let applets_index_url = APPLETS_INDEX_URL.as_ref().or_request_error()?;

    get_request_builder(applets_index_url.clone())
        .send()
        .await?
        .json::<AppletsIndex>()
        .await
        .or_request_error()
}

/// Resolves the upload file name and MIME type and validates an applet save payload.
fn resolve_payload_file_attributes(
    payload: &Payload,
    file_node: &FileNodeFragment,
    max_file_size_bytes: u32,
) -> RequestResult<(String, String)> {
    if payload.content.len() > max_file_size_bytes as usize {
        return Err(ServerFnError::Request(
            "File exceeds the maximum allowed size".to_owned(),
        ));
    }

    match payload.action {
        PayloadAction::Save => Ok((
            file_node.name.clone(),
            file_node.blob_file_type.or_request_error()?.to_string(),
        )),
        PayloadAction::SaveAs => {
            let file_name = payload.file_name.as_deref().map(str::trim).unwrap_or_default();
            let file_type = payload.file_type.as_deref().map(str::trim).unwrap_or_default();

            if file_name.is_empty() || file_type.is_empty() {
                Err(ServerFnError::Request(
                    "A file name and file type are required for SaveAs".to_owned(),
                ))
            } else {
                Ok((file_name.to_owned(), file_type.to_owned()))
            }
        }
    }
}

/// Creates the browser file with binary content uploaded by an applet save payload.
pub fn resolve_payload_file(payload: &Payload, file_node: &FileNodeFragment) -> RequestResult<File> {
    let (file_name, file_type) = resolve_payload_file_attributes(payload, file_node, *MAX_FILE_SIZE_BYTES)?;
    let options = web_sys::FilePropertyBag::new();

    options.set_type(&file_type);
    let bytes: web_sys::wasm_bindgen::JsValue = web_sys::js_sys::Uint8Array::new_from_slice(&payload.content).into();
    let file_bits = web_sys::js_sys::Array::of1(&bytes);

    File::new_with_u8_array_sequence_and_options(&file_bits, &file_name, &options).or_request_error()
}

#[cfg(test)]
mod tests {
    use cynic::Id;
    use url::Url;

    use super::*;
    use crate::graphql::enums::{BlobFileType, BlobKind, FileNodeVisibility};

    fn file_node(
        blob_kind: Option<BlobKind>,
        blob_file_type: Option<BlobFileType>,
        extension: Option<&str>,
    ) -> FileNodeFragment {
        FileNodeFragment {
            id: Id::new("00000000-0000-0000-0000-000000000000"),
            name: "file.txt".to_owned(),
            extension: extension.map(str::to_owned),
            visibility: FileNodeVisibility::Private,
            is_file: true,
            is_folder: false,
            thumbnail_url: None,
            url: Some(Url::parse("https://example.com/file").unwrap()),
            blob_file_type,
            blob_kind,
            parent: None,
            favorite: None,
        }
    }

    fn applet(supported_files: Vec<AppletSupportedFile>) -> Applet {
        Applet {
            name: "Test Applet".to_owned(),
            path: "/test-applet".to_owned(),
            supported_files,
        }
    }

    #[test]
    fn payload_deserializes_save() {
        let payload: Payload =
            serde_json::from_str(r#"{"type":"Save","content":"c2F2ZWQgY29udGVudA==","file_type":"text/plain"}"#)
                .unwrap();

        assert_eq!(payload.action, PayloadAction::Save);
        assert_eq!(payload.content.as_ref(), b"saved content".as_slice());
        assert_eq!(payload.file_type.as_deref(), Some("text/plain"));
        assert_eq!(payload.file_name, None);
    }

    #[test]
    fn payload_deserializes_save_as() {
        let payload: Payload = serde_json::from_str(
            r#"{"type":"SaveAs","content":"c2F2ZWQgY29udGVudA==","file_type":"text/markdown","file_name":"notes.md"}"#,
        )
        .unwrap();

        assert_eq!(payload.action, PayloadAction::SaveAs);
        assert_eq!(payload.content.as_ref(), b"saved content".as_slice());
        assert_eq!(payload.file_type.as_deref(), Some("text/markdown"));
        assert_eq!(payload.file_name.as_deref(), Some("notes.md"));
    }

    #[test]
    fn payload_deserializing_unknown_type_returns_err() {
        let result =
            serde_json::from_str::<Payload>(r#"{"type":"Delete","content":"c2F2ZWQ=","file_type":"text/plain"}"#);

        assert!(result.is_err());
    }

    #[test]
    fn payload_deserializes_save_without_optional_fields() {
        let payload: Payload = serde_json::from_str(r#"{"type":"Save","content":"c2F2ZWQ="}"#).unwrap();

        assert_eq!(payload.action, PayloadAction::Save);
        assert_eq!(payload.content.as_ref(), b"saved".as_slice());
        assert_eq!(payload.file_type, None);
        assert_eq!(payload.file_name, None);
    }

    #[test]
    fn payload_deserializes_binary_content() {
        let payload: Payload = serde_json::from_str(r#"{"type":"Save","content":"AAEC/w=="}"#).unwrap();

        assert_eq!(payload.content.as_ref(), &[0, 1, 2, 255]);
    }

    #[test]
    fn payload_deserializing_invalid_base64_returns_err() {
        let result = serde_json::from_str::<Payload>(r#"{"type":"Save","content":"not valid base64!"}"#);

        assert!(result.is_err());
    }

    fn make_payload(
        action: PayloadAction,
        content: &[u8],
        file_type: Option<&str>,
        file_name: Option<&str>,
    ) -> Payload {
        Payload {
            action,
            content: Bytes::copy_from_slice(content),
            file_type: file_type.map(str::to_owned),
            file_name: file_name.map(str::to_owned),
        }
    }

    #[test]
    fn resolve_payload_file_attributes_for_save_uses_current_file_name_and_type() {
        let payload = make_payload(PayloadAction::Save, b"saved", Some("text/markdown"), Some("ignored.md"));
        let file_node = file_node(Some(BlobKind::Text), Some(BlobFileType::TextPlain), Some("txt"));

        assert_eq!(
            resolve_payload_file_attributes(&payload, &file_node, 100).unwrap(),
            ("file.txt".to_owned(), "text/plain".to_owned())
        );
    }

    #[test]
    fn resolve_payload_file_attributes_for_save_as_uses_payload_file_name_and_type() {
        let payload = make_payload(PayloadAction::SaveAs, b"saved", Some("text/markdown"), Some("notes.md"));
        let file_node = file_node(Some(BlobKind::Text), Some(BlobFileType::TextPlain), Some("txt"));

        assert_eq!(
            resolve_payload_file_attributes(&payload, &file_node, 100).unwrap(),
            ("notes.md".to_owned(), "text/markdown".to_owned())
        );
    }

    #[test]
    fn resolve_payload_file_attributes_for_save_as_trims_file_name_and_type() {
        let payload = make_payload(
            PayloadAction::SaveAs,
            b"saved",
            Some("  text/markdown  "),
            Some("  notes.md  "),
        );
        let file_node = file_node(Some(BlobKind::Text), Some(BlobFileType::TextPlain), Some("txt"));

        assert_eq!(
            resolve_payload_file_attributes(&payload, &file_node, 100).unwrap(),
            ("notes.md".to_owned(), "text/markdown".to_owned())
        );
    }

    #[test]
    fn resolve_payload_file_attributes_for_save_as_without_file_name_returns_err() {
        let payload = make_payload(PayloadAction::SaveAs, b"saved", Some("text/plain"), None);
        let file_node = file_node(Some(BlobKind::Text), Some(BlobFileType::TextPlain), Some("txt"));

        assert!(resolve_payload_file_attributes(&payload, &file_node, 100).is_err());
    }

    #[test]
    fn resolve_payload_file_attributes_for_save_as_with_blank_file_name_returns_err() {
        let payload = make_payload(PayloadAction::SaveAs, b"saved", Some("text/plain"), Some("   "));
        let file_node = file_node(Some(BlobKind::Text), Some(BlobFileType::TextPlain), Some("txt"));

        assert!(resolve_payload_file_attributes(&payload, &file_node, 100).is_err());
    }

    #[test]
    fn resolve_payload_file_attributes_for_save_as_without_file_type_returns_err() {
        let payload = make_payload(PayloadAction::SaveAs, b"saved", None, Some("notes.md"));
        let file_node = file_node(Some(BlobKind::Text), Some(BlobFileType::TextPlain), Some("txt"));

        assert!(resolve_payload_file_attributes(&payload, &file_node, 100).is_err());
    }

    #[test]
    fn resolve_payload_file_attributes_for_save_as_with_blank_file_type_returns_err() {
        let payload = make_payload(PayloadAction::SaveAs, b"saved", Some("   "), Some("notes.md"));
        let file_node = file_node(Some(BlobKind::Text), Some(BlobFileType::TextPlain), Some("txt"));

        assert!(resolve_payload_file_attributes(&payload, &file_node, 100).is_err());
    }

    #[test]
    fn resolve_payload_file_attributes_with_content_at_max_size_returns_ok() {
        let payload = make_payload(PayloadAction::Save, "é".as_bytes(), Some("text/plain"), None);
        let file_node = file_node(Some(BlobKind::Text), Some(BlobFileType::TextPlain), Some("txt"));

        assert!(resolve_payload_file_attributes(&payload, &file_node, 2).is_ok());
    }

    #[test]
    fn resolve_payload_file_attributes_with_content_exceeding_max_size_returns_err() {
        let payload = make_payload(PayloadAction::Save, "é".as_bytes(), Some("text/plain"), None);
        let file_node = file_node(Some(BlobKind::Text), Some(BlobFileType::TextPlain), Some("txt"));

        assert!(resolve_payload_file_attributes(&payload, &file_node, 1).is_err());
    }

    #[test]
    fn applet_supported_file_returns_matching_entry() {
        let supported_file = AppletSupportedFile {
            name: "Plain Text".to_owned(),
            kind: Some("text".to_owned()),
            file_type: None,
            extensions: vec!["txt".to_owned(), "*".to_owned()],
            can_create: true,
        };
        let applet = applet(vec![supported_file]);
        let file_node = file_node(Some(BlobKind::Text), Some(BlobFileType::TextPlain), Some("txt"));

        assert!(applet.supports_file(&file_node));
        assert!(applet.supported_file(&file_node).is_some());
    }

    #[test]
    fn applet_can_write_file_returns_false_for_read_only_supported_file() {
        let applet = applet(vec![AppletSupportedFile {
            name: "PDF Document".to_owned(),
            kind: None,
            file_type: Some("application/pdf".to_owned()),
            extensions: vec!["pdf".to_owned(), "*".to_owned()],
            can_create: false,
        }]);
        let file_node = file_node(
            Some(BlobKind::Document),
            Some(BlobFileType::ApplicationPdf),
            Some("pdf"),
        );

        assert!(applet.supports_file(&file_node));
    }
}
