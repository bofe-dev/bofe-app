use gloo_storage::{LocalStorage, Result, SessionStorage, Storage};

use crate::constants::{KEY_REDIRECT_TO, KEY_SESSION};
use crate::graphql::fragments::SessionFragment;

pub fn clear_redirect_to() {
    let _ = SessionStorage::set(KEY_REDIRECT_TO, None::<()>);
}

pub fn get_redirect_to() -> String {
    SessionStorage::get(KEY_REDIRECT_TO).unwrap_or("/".to_owned())
}

pub fn set_redirect_to(url: &str) {
    let _ = SessionStorage::set(KEY_REDIRECT_TO, url);
}

pub fn clear_session() {
    let _ = LocalStorage::set(KEY_SESSION, None::<()>);
}

#[cfg(not(feature = "ssr"))]
pub fn get_session() -> Result<SessionFragment> {
    LocalStorage::get(KEY_SESSION)
}

#[cfg(feature = "ssr")]
pub fn get_session() -> Result<SessionFragment> {
    Err(gloo_storage::errors::StorageError::KeyNotFound(
        "Cannot get session in SSR".to_owned(),
    ))
}

pub fn set_session(value: &SessionFragment) {
    let _ = LocalStorage::set(KEY_SESSION, value);
}
