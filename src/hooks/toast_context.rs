use leptos::prelude::*;

use crate::enums::AlertType;

#[derive(Clone)]
pub struct ToastContext(pub RwSignal<Vec<(usize, AlertType, String)>>);

impl ToastContext {
    fn push(&mut self, toast_type: AlertType, content: String) {
        let id = self
            .0
            .read_untracked()
            .iter()
            .max_by_key(|toast| toast.0)
            .map(|toast| toast.0 + 1)
            .unwrap_or_default();

        self.0.write().push((id, toast_type, content));
    }

    pub fn error(&mut self, content: impl Into<String>) {
        self.push(AlertType::Error, content.into());
    }

    pub fn info(&mut self, content: impl Into<String>) {
        self.push(AlertType::Info, content.into());
    }

    pub fn success(&mut self, content: impl Into<String>) {
        self.push(AlertType::Success, content.into());
    }

    pub fn warning(&mut self, content: impl Into<String>) {
        self.push(AlertType::Warning, content.into());
    }
}

pub fn use_toast_context() -> ToastContext {
    use_context::<ToastContext>().expect("Toast context not provided")
}
