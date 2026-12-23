mod file_manager_context;
mod form_context;
mod graphql;
mod loader_context;
mod toast_context;
mod user_context;

use leptos_use_color_mode::{UseColorModeOptions, UseColorModeReturn, use_color_mode_with_options};

pub use file_manager_context::{FileManagerContext, use_file_manager_context};
pub use form_context::{FormContext, FormContextField, use_form_context};
pub use graphql::{use_graphql_action, use_graphql_local_resource, use_graphql_resource};
pub use loader_context::*;
pub use toast_context::{ToastContext, use_toast_context};
pub use user_context::{provide_user_context, use_user_context};

use crate::constants::KEY_THEME;

pub fn use_color_mode() -> UseColorModeReturn {
    use_color_mode_with_options(
        UseColorModeOptions::default()
            .attribute("data-theme")
            .storage_key(KEY_THEME),
    )
}
