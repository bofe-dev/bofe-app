use leptos::prelude::*;

use crate::graphql::fragments::{FileNodeIdFragment, FileNodePreviewFragment};

#[derive(Clone, Copy)]
pub struct FileManagerContext {
    pub editing_file_node: RwSignal<Option<FileNodePreviewFragment>>,
    pub moving_file_node: RwSignal<Option<FileNodePreviewFragment>>,
    pub destination_folder: RwSignal<Option<FileNodePreviewFragment>>,
    pub destination_is_valid: RwSignal<bool>,
    refresh_file_nodes_count: RwSignal<usize>,
    pub trashing_file_node: RwSignal<Option<FileNodePreviewFragment>>,
    trashed_file_node: RwSignal<Option<FileNodePreviewFragment>>,
    updated_file_node: RwSignal<Option<FileNodeIdFragment>>,
}

impl FileManagerContext {
    pub fn new() -> Self {
        Self {
            editing_file_node: RwSignal::new(None),
            moving_file_node: RwSignal::new(None),
            destination_folder: RwSignal::new(None),
            destination_is_valid: RwSignal::new(false),
            refresh_file_nodes_count: RwSignal::new(0),
            trashing_file_node: RwSignal::new(None),
            trashed_file_node: RwSignal::new(None),
            updated_file_node: RwSignal::new(None),
        }
    }

    pub fn disable_actions(&self) -> bool {
        self.moving_file_node.read().is_some()
    }

    pub fn refresh_file_nodes(&self) {
        self.refresh_file_nodes_count.update(|value| {
            *value += 1;
        });
    }

    pub fn set_on_refresh_file_nodes<F>(&self, action_fn: F)
    where
        F: Fn() + 'static,
    {
        let count = self.refresh_file_nodes_count;

        Effect::watch(move || *count.read(), move |_, _, _| action_fn(), false);
    }

    pub fn set_trashed_file_node(&self, file_node: FileNodePreviewFragment) {
        self.trashed_file_node.set(Some(file_node));
    }

    pub fn set_on_trashed_file_node<F>(&self, action_fn: F)
    where
        F: Fn(&FileNodePreviewFragment) + 'static,
    {
        let file_node = self.trashed_file_node;

        Effect::watch(
            move || file_node.get(),
            move |file_node, _, _| {
                if let Some(file_node) = file_node {
                    action_fn(file_node)
                }
            },
            false,
        );
    }

    pub fn set_updated_file_node(&self, file_node: FileNodeIdFragment) {
        self.updated_file_node.set(Some(file_node));
    }

    pub fn set_on_updated_file_node<F>(&self, action_fn: F)
    where
        F: Fn(&FileNodeIdFragment) + 'static,
    {
        let file_node = self.updated_file_node;

        Effect::watch(
            move || file_node.get(),
            move |file_node, _, _| {
                if let Some(file_node) = file_node {
                    action_fn(file_node)
                }
            },
            false,
        );
    }
}

pub fn use_file_manager_context() -> FileManagerContext {
    use_context::<FileManagerContext>().expect("FileManagerContext not provided")
}
