use cynic::QueryFragment;
use leptos::prelude::*;
use serde::Serialize;

use crate::graphql::fragments::FileNodesIterExt;

use super::fragments::FileNodePreviewFragment;
use super::schema;

#[derive(QueryFragment, Clone, Serialize)]
pub struct FileNodeObjectConnection {
    pub nodes: Vec<FileNodePreviewFragment>,
    pub page_info: PageInfo,
}

impl FileNodeObjectConnection {
    pub fn extend_unique(&mut self, next_conn: &FileNodeObjectConnection) {
        self.nodes.extend_unique(&next_conn.nodes);

        self.page_info = next_conn.page_info.clone();
    }
}

pub trait FileNodeObjectConnectionExt {
    fn extend_unique(&self, next_conn: &FileNodeObjectConnection);
}

impl FileNodeObjectConnectionExt for RwSignal<Option<FileNodeObjectConnection>> {
    fn extend_unique(&self, next_conn: &FileNodeObjectConnection) {
        if next_conn.nodes.is_empty() && self.read_untracked().is_some() {
            return;
        }

        self.update(|value| {
            if let Some(val) = value {
                val.extend_unique(next_conn);
            } else {
                *value = Some(next_conn.clone());
            }
        });
    }
}

#[derive(QueryFragment, Clone, Serialize)]
pub struct PageInfo {
    pub end_cursor: Option<String>,
    pub has_next_page: bool,
}
