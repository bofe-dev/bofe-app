use leptos::prelude::*;

use crate::graphql::fragments::FileNodePreviewFragment;

#[derive(Clone)]
pub struct FileManagerContext {
    pub created_file_nodes: RwSignal<Vec<FileNodePreviewFragment>>,
    pub editing_file_node: RwSignal<Option<FileNodePreviewFragment>>,
    pub edited_file_node: RwSignal<Option<FileNodePreviewFragment>>,
    pub moving_file_node: RwSignal<Option<FileNodePreviewFragment>>,
    pub moved_file_node: RwSignal<Option<FileNodePreviewFragment>>,
    pub destination_folder: RwSignal<Option<FileNodePreviewFragment>>,
    pub destination_is_valid: RwSignal<bool>,
    pub trashing_file_node: RwSignal<Option<FileNodePreviewFragment>>,
    pub trashed_file_node: RwSignal<Option<FileNodePreviewFragment>>,
}

impl FileManagerContext {
    pub fn new() -> Self {
        Self {
            created_file_nodes: RwSignal::new(vec![]),
            editing_file_node: RwSignal::new(None),
            edited_file_node: RwSignal::new(None),
            moving_file_node: RwSignal::new(None),
            moved_file_node: RwSignal::new(None),
            destination_folder: RwSignal::new(None),
            destination_is_valid: RwSignal::new(false),
            trashing_file_node: RwSignal::new(None),
            trashed_file_node: RwSignal::new(None),
        }
    }

    pub fn disable_actions(&self) -> bool {
        self.moving_file_node.read().is_some()
    }

    pub fn has_changed(&self) -> bool {
        !self.created_file_nodes.read().is_empty()
            || self.edited_file_node.read().is_some()
            || self.moved_file_node.read().is_some()
            || self.trashed_file_node.read().is_some()
    }
}

pub fn use_file_manager_context() -> FileManagerContext {
    use_context::<FileManagerContext>().expect("FileManagerContext not provided")
}
