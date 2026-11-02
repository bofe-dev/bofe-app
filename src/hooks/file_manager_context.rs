use leptos::prelude::*;

use crate::graphql::fragments::FileNodePreviewFragment;

#[derive(Clone)]
pub struct FileManagerContext {
    pub editing_file_node: RwSignal<Option<FileNodePreviewFragment>>,
    pub edited_file_node: RwSignal<Option<FileNodePreviewFragment>>,
    pub trashing_file_node: RwSignal<Option<FileNodePreviewFragment>>,
    pub trashed_file_node: RwSignal<Option<FileNodePreviewFragment>>,
}

impl FileManagerContext {
    pub fn new() -> Self {
        Self {
            editing_file_node: RwSignal::new(None),
            edited_file_node: RwSignal::new(None),
            trashing_file_node: RwSignal::new(None),
            trashed_file_node: RwSignal::new(None),
        }
    }
}

pub fn use_file_manager_context() -> FileManagerContext {
    use_context::<FileManagerContext>().expect("FileManagerContext not provided")
}
