use codee::string::JsonSerdeCodec;
use codee::{Decoder, Encoder};
use gloo_storage::errors::StorageError;
use gloo_storage::{LocalStorage, Result, SessionStorage, Storage};
use serde::de::DeserializeOwned;

use crate::constants::{KEY_REDIRECT_TO, KEY_SESSION};
use crate::graphql::fragments::SessionFragment;

#[cfg(not(feature = "ssr"))]
fn get_storage_item<S, T, C>(key: &str) -> Result<T>
where
    S: Storage,
    T: DeserializeOwned,
    C: Decoder<T, Encoded = str>,
{
    let encoded = S::raw()
        .get_item(key)
        .ok()
        .flatten()
        .ok_or_else(|| StorageError::KeyNotFound(key.to_owned()))?;

    match C::decode(&encoded) {
        Ok(value) => Ok(value),
        // Fall back to the previous gloo-storage format when the codec cannot decode it.
        Err(_) => S::get::<T>(key),
    }
}

#[cfg(feature = "ssr")]
#[allow(clippy::extra_unused_type_parameters)]
fn get_storage_item<S, T, C>(key: &str) -> Result<T>
where
    S: Storage,
    T: DeserializeOwned,
    C: Decoder<T, Encoded = str>,
{
    Err(StorageError::KeyNotFound(format!("Cannot get `{key}` in SSR")))
}

fn set_storage_item<S, T, C>(key: &str, value: &T) -> Result<()>
where
    S: Storage,
    C: Encoder<T, Encoded = String, Error = serde_json::Error>,
{
    let encoded = C::encode(value).map_err(StorageError::from)?;

    S::raw()
        .set_item(key, &encoded)
        .map_err(|error| StorageError::JsError(error.try_into().expect("Storage error is not a JavaScript error")))
}

fn remove_storage_item<S: Storage>(key: &str) {
    let _ = S::raw().remove_item(key);
}

fn get_local_storage_item<T, C>(key: &str) -> Result<T>
where
    T: DeserializeOwned,
    C: Decoder<T, Encoded = str>,
{
    get_storage_item::<LocalStorage, T, C>(key)
}

fn set_local_storage_item<T, C>(key: &str, value: &T) -> Result<()>
where
    C: Encoder<T, Encoded = String, Error = serde_json::Error>,
{
    set_storage_item::<LocalStorage, T, C>(key, value)
}

fn remove_local_storage_item(key: &str) {
    remove_storage_item::<LocalStorage>(key);
}

fn get_session_storage_item<T, C>(key: &str) -> Result<T>
where
    T: DeserializeOwned,
    C: Decoder<T, Encoded = str>,
{
    get_storage_item::<SessionStorage, T, C>(key)
}

fn set_session_storage_item<T, C>(key: &str, value: &T) -> Result<()>
where
    C: Encoder<T, Encoded = String, Error = serde_json::Error>,
{
    set_storage_item::<SessionStorage, T, C>(key, value)
}

fn remove_session_storage_item(key: &str) {
    remove_storage_item::<SessionStorage>(key);
}

pub fn clear_redirect_to() {
    remove_session_storage_item(KEY_REDIRECT_TO);
}

pub fn get_redirect_to() -> String {
    get_session_storage_item::<String, JsonSerdeCodec>(KEY_REDIRECT_TO).unwrap_or_else(|_| "/".to_owned())
}

pub fn set_redirect_to(url: &str) {
    let _ = set_session_storage_item::<&str, JsonSerdeCodec>(KEY_REDIRECT_TO, &url);
}

pub fn clear_session() {
    remove_local_storage_item(KEY_SESSION);
}

pub fn get_session() -> Result<SessionFragment> {
    get_local_storage_item::<SessionFragment, JsonSerdeCodec>(KEY_SESSION)
}

pub fn set_session(value: &SessionFragment) {
    let _ = set_local_storage_item::<SessionFragment, JsonSerdeCodec>(KEY_SESSION, value);
}
