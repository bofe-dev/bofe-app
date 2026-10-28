use std::collections::HashMap;

use cynic::GraphQlError;
use leptos::prelude::*;

use crate::graphql::GraphQLErrorExtensions;

#[derive(Clone)]
pub struct FormContextField {
    error: Option<String>,
    pub required: bool,
}

#[derive(Clone, Copy)]
pub struct FormContext {
    error: RwSignal<Option<String>>,
    fields: RwSignal<HashMap<String, FormContextField>>,
    is_pending: RwSignal<bool>,
}

impl FormContext {
    pub fn new() -> Self {
        Self {
            error: RwSignal::new(None),
            fields: RwSignal::new(HashMap::new()),
            is_pending: RwSignal::new(false),
        }
    }

    pub fn clear_errors(&self) {
        self.error.set(None);
        self.fields.update(|fields| {
            for (_, field) in fields.iter_mut() {
                field.error = None;
            }
        })
    }

    pub fn error(&self) -> Option<String> {
        self.error.get()
    }

    pub fn field(&self, id: &str) -> Option<FormContextField> {
        self.fields().get(id).cloned()
    }

    pub fn field_error(&self, id: &str) -> Option<String> {
        self.field(id).and_then(|field| field.error.clone())
    }

    pub fn fields(&self) -> HashMap<String, FormContextField> {
        self.fields.get()
    }

    pub fn has_errors(&self) -> bool {
        self.fields.read().iter().any(|(_, field)| field.error.is_some()) || self.error.read().is_some()
    }

    pub fn has_field_error(&self, id: &str) -> bool {
        self.field_error(id).is_some()
    }

    pub fn is_pending(&self) -> bool {
        self.is_pending.get()
    }

    pub fn register_field(&self, id: &str, required: bool) {
        self.fields
            .write()
            .insert(id.to_owned(), FormContextField { error: None, required });
    }

    pub fn register_graphql_errors(&self, errors: Vec<GraphQlError<GraphQLErrorExtensions>>) {
        use serde_json::Value;

        if errors.is_empty() {
            return;
        }

        let error = &errors[0];

        self.set_error(&error.message);

        if let Some(extensions) = &error.extensions
            && let Some(Value::Object(ref params)) = extensions.params
        {
            for (id, error) in params {
                if let Value::Object(value) = error
                    && let Some(Value::String(message)) = value.get("message")
                {
                    self.set_field_error(id, message);
                }
            }
        }
    }

    pub fn set_error(&self, message: &str) {
        self.error.set(Some(message.to_owned()))
    }

    pub fn set_field_error(&self, id: &str, message: &str) {
        self.fields.write().entry(id.to_owned()).and_modify(|field| {
            field.error = Some(message.to_owned());
        });
    }

    pub fn set_pending(&self, value: bool) {
        self.is_pending.set(value);
    }
}

pub fn use_form_context() -> FormContext {
    use_context::<FormContext>().expect("FormContext not provided")
}
